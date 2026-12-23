use std::{
    path::PathBuf,
    sync::{
        Arc,
        Mutex,
        MutexGuard,
    },
    time::{
        SystemTime,
        UNIX_EPOCH,
    },
};

use anyhow::{Context, Result, ensure};
use zeroize::Zeroizing;

use crate::{
    core::dto::{
        CreateVaultRequestDto,
        UnlockVaultRequestDto,
        VaultRuntimeStatusDto,
    },
    security::{
        crypto,
        key_derivation::{
            self,
            DERIVED_KEY_LENGTH,
            SALT_LENGTH,
        },
        secure_memory::SecretString,
    },
};

use super::{
    models::{
        VaultMetadata,
        VaultStorageState,
    },
    repository::VaultRepository,
};

const VAULT_FORMAT_VERSION: i64 = 1;

/// Данные, которые используются для проверки мастер-пароля.
/// Они не содержат пользовательских данных.
const KEY_CHECK_MARKER: &[u8] =
    b"Vaultix master-key verification v1";

const WRAPPED_MASTER_KEY_AAD: &[u8] =
    b"vaultix:wrapped-master-key:v1";

const KEY_CHECK_AAD: &[u8] =
    b"vaultix:key-check:v1";

/// Параметры KDF фиксированы версией формата Vault.
/// Мы не принимаем произвольные параметры Argon2 из SQLite.
const KDF_PARAMETERS: &[u8] =
    b"argon2id-v19;m=47104;t=1;p=1;out=32";

/// Ключ сессии хранится только в памяти процесса.
struct VaultSession {
    master_key: Option<Zeroizing<[u8; DERIVED_KEY_LENGTH]>>,
}

impl Default for VaultSession {
    fn default() -> Self {
        Self {
            master_key: None,
        }
    }
}

/// Менеджер может клонироваться для Tauri State.
/// Все клоны используют одну сессию и один Master Key.
#[derive(Clone)]
pub struct VaultManager {
    repository: VaultRepository,
    session: Arc<Mutex<VaultSession>>,
}

impl VaultManager {
    /// Инициализируем SQLite и создаём заблокированную сессию.
    pub fn initialize(app_data_dir: PathBuf) -> Result<Self> {
        let repository = VaultRepository::initialize(app_data_dir)?;

        Ok(Self {
            repository,
            session: Arc::new(Mutex::new(VaultSession::default())),
        })
    }

    /// Безопасно получаем блокировку состояния сессии.
    fn lock_session(&self) -> Result<MutexGuard<'_, VaultSession>> {
        self.session
            .lock()
            .map_err(|_| {
                anyhow::anyhow!(
                    "Состояние безопасности Vaultix повреждено"
                )
            })
    }

    /// Создаём новый Vault и сразу открываем его в текущей сессии.
    pub fn create_vault(
        &self,
        request: CreateVaultRequestDto,
    ) -> Result<VaultRuntimeStatusDto> {
        let CreateVaultRequestDto {
            master_password,
            confirm_master_password,
        } = request;

        let password = master_password.expose_secret();
        let confirmation = confirm_master_password.expose_secret();

        key_derivation::validate_new_password(password)?;

        ensure!(
            password == confirmation,
            "Подтверждение мастер-пароля не совпадает"
        );

        ensure!(
            self.lock_session()?.master_key.is_none(),
            "Текущее хранилище уже разблокировано"
        );

        let current_state = self.repository.read_state()?;

        ensure!(
            !current_state.vault_exists,
            "Хранилище уже существует"
        );

        // Генерируем уникальную соль для Argon2id.
        let mut salt = [0_u8; SALT_LENGTH];

        getrandom::fill(&mut salt).map_err(|error| {
            anyhow::anyhow!(
                "Не удалось получить криптографическую случайность для соли: {error}"
            )
        })?;

        // Получаем ключ шифрования из мастер-пароля.
        let derived_key = key_derivation::derive_key(
            password,
            &salt,
        )?;

        // Создаём независимый случайный Master Key.
        // Он будет использоваться для защиты содержимого Vault.
        let mut master_key =
            Zeroizing::new([0_u8; DERIVED_KEY_LENGTH]);

        getrandom::fill(&mut master_key[..]).map_err(|error| {
            anyhow::anyhow!(
                "Не удалось создать Master Key: {error}"
            )
        })?;

        // Оборачиваем Master Key ключом, полученным через Argon2id.
        let wrapped_master_key = crypto::encrypt(
            &*derived_key,
            &master_key[..],
            WRAPPED_MASTER_KEY_AAD,
        )?;

        // Создаём отдельный криптографический маркер.
        // При разблокировке он докажет, что Master Key правильный.
        let key_check = crypto::encrypt(
            &*master_key,
            KEY_CHECK_MARKER,
            KEY_CHECK_AAD,
        )?;

        let timestamp = current_unix_timestamp()?;

        let metadata = VaultMetadata {
            format_version: VAULT_FORMAT_VERSION,
            kdf_salt: salt.to_vec(),
            kdf_parameters: KDF_PARAMETERS.to_vec(),
            wrapped_master_key,
            key_check,
            created_at: timestamp,
            updated_at: timestamp,
        };

        // Заголовок фиксируется транзакцией.
        // При ошибке вставки Vault не считается созданным.
        self.repository.insert_metadata(&metadata)?;

        // Переносим Master Key в сессию.
        // derived_key и входные SecretString будут очищены при Drop.
        self.lock_session()?.master_key = Some(master_key);

        self.read_runtime_status()
    }

    /// Разблокируем существующий Vault мастер-паролем.
    pub fn unlock_vault(
        &self,
        request: UnlockVaultRequestDto,
    ) -> Result<VaultRuntimeStatusDto> {
        let UnlockVaultRequestDto {
            master_password,
        } = request;

        let password = master_password.expose_secret();

        ensure!(
            !password.is_empty(),
            "Введите мастер-пароль"
        );

        ensure!(
            password.len() <= 1024,
            "Мастер-пароль слишком длинный"
        );

        ensure!(
            self.lock_session()?.master_key.is_none(),
            "Хранилище уже разблокировано"
        );

        let metadata = self
            .repository
            .read_metadata()?
            .context("Хранилище ещё не создано")?;

        validate_metadata(&metadata)?;

        // Параметры Argon2id проверены до выполнения дорогого KDF.
        let derived_key = key_derivation::derive_key(
            password,
            &metadata.kdf_salt,
        )?;

        // Если пароль неверный, аутентификация конверта не пройдёт.
        // Пользователь получает единое сообщение без раскрытия деталей.
        let unwrapped_master_key = crypto::decrypt(
            &*derived_key,
            &metadata.wrapped_master_key,
            WRAPPED_MASTER_KEY_AAD,
        )
        .map_err(|_| {
            anyhow::anyhow!(
                "Неверный мастер-пароль или повреждённое хранилище"
            )
        })?;

        ensure!(
            unwrapped_master_key.len() == DERIVED_KEY_LENGTH,
            "Неверный мастер-пароль или повреждённое хранилище"
        );

        let mut master_key =
            Zeroizing::new([0_u8; DERIVED_KEY_LENGTH]);

        master_key.copy_from_slice(
            unwrapped_master_key.as_slice(),
        );

        // Дополнительно проверяем Master Key независимым маркером.
        let key_check = crypto::decrypt(
            &*master_key,
            &metadata.key_check,
            KEY_CHECK_AAD,
        )
        .map_err(|_| {
            anyhow::anyhow!(
                "Неверный мастер-пароль или повреждённое хранилище"
            )
        })?;

        ensure!(
            key_check.as_slice() == KEY_CHECK_MARKER,
            "Неверный мастер-пароль или повреждённое хранилище"
        );

        // Только после успешной проверки открываем сессию.
        self.lock_session()?.master_key = Some(master_key);

        self.read_runtime_status()
    }

    /// Закрываем текущую сессию и уничтожаем Master Key в памяти.
    pub fn lock_vault(&self) -> Result<VaultRuntimeStatusDto> {
        self.lock_session()?.master_key = None;

        self.read_runtime_status()
    }

    /// Возвращаем состояние SQLite и состояние криптографической сессии.
    pub fn read_runtime_status(&self) -> Result<VaultRuntimeStatusDto> {
        let storage_state = self.repository.read_state()?;

        let unlocked = self
            .lock_session()?
            .master_key
            .is_some();

        Ok(build_status(
            storage_state,
            unlocked,
        ))
    }
}

/// Проверяем формат метаданных до выделения памяти под Argon2id.
fn validate_metadata(metadata: &VaultMetadata) -> Result<()> {
    ensure!(
        metadata.format_version == VAULT_FORMAT_VERSION,
        "Версия формата Vault не поддерживается"
    );

    ensure!(
        metadata.kdf_parameters.as_slice() == KDF_PARAMETERS,
        "Параметры Argon2id в Vault не поддерживаются"
    );

    ensure!(
        metadata.kdf_salt.len() == SALT_LENGTH,
        "Некорректная длина соли Vault"
    );

    ensure!(
        metadata.wrapped_master_key.len()
            == crypto::NONCE_LENGTH
                + DERIVED_KEY_LENGTH
                + crypto::AUTH_TAG_LENGTH,
        "Некорректная длина зашифрованного Master Key"
    );

    ensure!(
        metadata.key_check.len()
            == crypto::NONCE_LENGTH
                + KEY_CHECK_MARKER.len()
                + crypto::AUTH_TAG_LENGTH,
        "Некорректная длина контрольного маркера Vault"
    );

    ensure!(
        metadata.created_at > 0
            && metadata.updated_at >= metadata.created_at,
        "Некорректные временные метки Vault"
    );

    Ok(())
}

/// Unix timestamp используется только для метаданных.
fn current_unix_timestamp() -> Result<i64> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("Системное время меньше Unix Epoch")?;

    i64::try_from(duration.as_secs())
        .context("Системное время выходит за поддерживаемый диапазон")
}

/// Собираем статус отдельно, чтобы его можно было проверять тестами.
fn build_status(
    storage_state: VaultStorageState,
    unlocked: bool,
) -> VaultRuntimeStatusDto {
    VaultRuntimeStatusDto {
        exists: storage_state.vault_exists,
        unlocked,
        storage_ready: storage_state.database_ready,
    }
}

#[cfg(test)]
mod tests {
    use std::{
        path::PathBuf,
        sync::atomic::{
            AtomicU64,
            Ordering,
        },
    };

    use anyhow::Result;

    use crate::{
        core::dto::{
            CreateVaultRequestDto,
            UnlockVaultRequestDto,
        },
        security::secure_memory::SecretString,
    };

    use super::VaultManager;

    struct TestDirectory {
        path: PathBuf,
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            // Удаляем тестовую БД после завершения теста.
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn create_test_directory() -> Result<TestDirectory> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);

        let id = COUNTER.fetch_add(1, Ordering::Relaxed);

        let path = std::env::temp_dir().join(format!(
            "vaultix-vault-test-{}-{id}",
            std::process::id()
        ));

        std::fs::create_dir_all(&path)?;

        Ok(TestDirectory { path })
    }

    fn create_request() -> CreateVaultRequestDto {
        let password = "Correct horse battery staple 42!".to_owned();

        CreateVaultRequestDto {
            master_password: SecretString::new(password.clone()),
            confirm_master_password: SecretString::new(password),
        }
    }

    #[test]
    fn vault_can_be_created_unlocked_locked_and_reopened() -> Result<()> {
        let directory = create_test_directory()?;

        let manager = VaultManager::initialize(
            directory.path.clone(),
        )?;

        // Создаём Vault и сразу получаем открытую сессию.
        let created = manager.create_vault(create_request())?;

        assert!(created.exists);
        assert!(created.unlocked);
        assert!(created.storage_ready);

        // После блокировки Master Key больше не доступен сессии.
        let locked = manager.lock_vault()?;

        assert!(locked.exists);
        assert!(!locked.unlocked);

        // Проверяем, что неверный пароль не открывает Vault.
        let wrong_password_manager = VaultManager::initialize(
            directory.path.clone(),
        )?;

        let wrong_password = UnlockVaultRequestDto {
            master_password: SecretString::new(
                "incorrect password 123".to_owned(),
            ),
        };

        assert!(
            wrong_password_manager
                .unlock_vault(wrong_password)
                .is_err()
        );

        assert!(
            !wrong_password_manager
                .read_runtime_status()?
                .unlocked
        );

        // Проверяем восстановление доступа после повторной инициализации Manager.
        let reopened_manager = VaultManager::initialize(
            directory.path.clone(),
        )?;

        let correct_password = UnlockVaultRequestDto {
            master_password: SecretString::new(
                "Correct horse battery staple 42!".to_owned(),
            ),
        };

        let unlocked = reopened_manager.unlock_vault(
            correct_password,
        )?;

        assert!(unlocked.exists);
        assert!(unlocked.unlocked);

        let locked_again = reopened_manager.lock_vault()?;

        assert!(!locked_again.unlocked);

        Ok(())
    }

    #[test]
    fn vault_creation_rejects_mismatched_passwords() -> Result<()> {
        let directory = create_test_directory()?;

        let manager = VaultManager::initialize(
            directory.path,
        )?;

        let request = CreateVaultRequestDto {
            master_password: SecretString::new(
                "Correct horse battery staple".to_owned(),
            ),
            confirm_master_password: SecretString::new(
                "Different password".to_owned(),
            ),
        };

        assert!(manager.create_vault(request).is_err());

        assert!(!manager.read_runtime_status()?.exists);

        Ok(())
    }
}