use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use zeroize::Zeroizing;

use crate::{
    core::dto::{
        AddBrowserAutofillSiteRequestDto, BrowserAutofillSiteDto, BrowserAutofillSiteIdRequestDto,
        CategoryDto, CreateCategoryRequestDto, CreateCredentialRequestDto,
        CreateTagCatalogRequestDto, CreateVaultBackupRequestDto, CreateVaultRequestDto,
        CredentialIdRequestDto, CredentialPayloadDto, CredentialRecordDto, CredentialTagDto,
        DeleteCategoryRequestDto, DeleteTagRequestDto, RenameCategoryRequestDto,
        RenameTagRequestDto, SaveSecuritySettingsRequestDto, SearchCredentialsRequestDto,
        SecuritySettingsDto, TagCatalogDto, TagCatalogIdRequestDto, UnlockVaultRequestDto,
        UpdateCredentialRequestDto, UpdateTagCatalogRequestDto, VaultRuntimeStatusDto,
    },
    security::{
        crypto,
        envelope::{self, RECORD_PAYLOAD_VERSION},
        key_derivation::{self, DERIVED_KEY_LENGTH, SALT_LENGTH},
        secure_memory::SecretString,
    },
    storage::backup as backup_storage,
};

use super::{
    models::{
        EncryptedBrowserSite, EncryptedCategory, EncryptedCredential, EncryptedTag,
        SecuritySettings, VaultMetadata,
        VaultStorageState,
    },
    repository::VaultRepository,
};

const VAULT_FORMAT_VERSION: i64 = 1;
const CATEGORY_PAYLOAD_VERSION: i64 = 1;
const TAG_PAYLOAD_VERSION: i64 = 1;

/// Ограничиваем число записей, которые показываем браузеру в одном запросе.
const MAX_BROWSER_AUTOFILL_CANDIDATES: usize = 50;
const MAX_BROWSER_AUTOFILL_SITES: usize = 100;

/// Данные, которые используются для проверки мастер-пароля.
/// Они не содержат пользовательских данных.
const KEY_CHECK_MARKER: &[u8] = b"Vaultix master-key verification v1";

const WRAPPED_MASTER_KEY_AAD: &[u8] = b"vaultix:wrapped-master-key:v1";

const KEY_CHECK_AAD: &[u8] = b"vaultix:key-check:v1";

/// Параметры KDF фиксированы версией формата Vault.
/// Мы не принимаем произвольные параметры Argon2 из SQLite.
const KDF_PARAMETERS: &[u8] = b"argon2id-v19;m=47104;t=1;p=1;out=32";

/// Ключ сессии хранится только в памяти процесса.
struct VaultSession {
    master_key: Option<Zeroizing<[u8; DERIVED_KEY_LENGTH]>>,
    last_activity: Option<Instant>,
}

impl Default for VaultSession {
    fn default() -> Self {
        Self {
            master_key: None,
            last_activity: None,
        }
    }
}

/// Менеджер может клонироваться для Tauri State.
/// Все клоны используют одну сессию и один Master Key.
#[derive(Clone)]
pub struct VaultManager {
    repository: VaultRepository,
    session: Arc<Mutex<VaultSession>>,
    // Read-lock удерживается на весь CRUD-вызов; write-lock блокирует новые операции и ждёт старые.
    operation_gate: Arc<RwLock<()>>,
    // Настройки безопасности хранятся в SQLite и кешируются в безопасном Backend.
    security_settings: Arc<Mutex<SecuritySettings>>,
}

impl VaultManager {
    /// Инициализируем SQLite и создаём заблокированную сессию.
    pub fn initialize(app_data_dir: PathBuf) -> Result<Self> {
        let repository = VaultRepository::initialize(app_data_dir)?;
        let security_settings = repository.read_security_settings()?;

        Ok(Self {
            repository,
            session: Arc::new(Mutex::new(VaultSession::default())),
            operation_gate: Arc::new(RwLock::new(())),
            security_settings: Arc::new(Mutex::new(security_settings)),
        })
    }

    /// Разрешаем параллельные операции с записью, не позволяя заблокировать Vault посреди IPC.
    fn lock_operation(&self) -> Result<RwLockReadGuard<'_, ()>> {
        self.operation_gate
            .read()
            .map_err(|_| anyhow::anyhow!("Состояние операций Vaultix повреждено"))
    }

    /// Переход сессии эксклюзивен: сначала завершаются все операции с ключом.
    fn lock_session_transition(&self) -> Result<RwLockWriteGuard<'_, ()>> {
        self.operation_gate
            .write()
            .map_err(|_| anyhow::anyhow!("Состояние операций Vaultix повреждено"))
    }

    /// Безопасно получаем блокировку состояния сессии.
    fn lock_session(&self) -> Result<MutexGuard<'_, VaultSession>> {
        self.session
            .lock()
            .map_err(|_| anyhow::anyhow!("Состояние безопасности Vaultix повреждено"))
    }

    /// Создаём новый Vault и сразу открываем его в текущей сессии.
    pub fn create_vault(&self, request: CreateVaultRequestDto) -> Result<VaultRuntimeStatusDto> {
        let _transition = self.lock_session_transition()?;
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

        ensure!(!current_state.vault_exists, "Хранилище уже существует");

        // Генерируем уникальную соль для Argon2id.
        let mut salt = [0_u8; SALT_LENGTH];

        getrandom::fill(&mut salt).map_err(|error| {
            anyhow::anyhow!("Не удалось получить криптографическую случайность для соли: {error}")
        })?;

        // Получаем ключ шифрования из мастер-пароля.
        let derived_key = key_derivation::derive_key(password, &salt)?;

        // Создаём независимый случайный Master Key.
        // Он будет использоваться для защиты содержимого Vault.
        let mut master_key = Zeroizing::new([0_u8; DERIVED_KEY_LENGTH]);

        getrandom::fill(&mut master_key[..])
            .map_err(|error| anyhow::anyhow!("Не удалось создать Master Key: {error}"))?;

        // Оборачиваем Master Key ключом, полученным через Argon2id.
        let wrapped_master_key =
            crypto::encrypt(&*derived_key, &master_key[..], WRAPPED_MASTER_KEY_AAD)?;

        // Создаём отдельный криптографический маркер.
        // При разблокировке он докажет, что Master Key правильный.
        let key_check = crypto::encrypt(&*master_key, KEY_CHECK_MARKER, KEY_CHECK_AAD)?;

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
        {
            let mut session = self.lock_session()?;
            session.master_key = Some(master_key);
            session.last_activity = Some(Instant::now());
        }

        self.read_runtime_status()
    }

    /// Разблокируем существующий Vault мастер-паролем.
    pub fn unlock_vault(&self, request: UnlockVaultRequestDto) -> Result<VaultRuntimeStatusDto> {
        let _transition = self.lock_session_transition()?;
        let UnlockVaultRequestDto { master_password } = request;

        let password = master_password.expose_secret();

        ensure!(!password.is_empty(), "Введите мастер-пароль");

        ensure!(password.len() <= 1024, "Мастер-пароль слишком длинный");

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
        let derived_key = key_derivation::derive_key(password, &metadata.kdf_salt)?;

        // Если пароль неверный, аутентификация конверта не пройдёт.
        // Пользователь получает единое сообщение без раскрытия деталей.
        let unwrapped_master_key = crypto::decrypt(
            &*derived_key,
            &metadata.wrapped_master_key,
            WRAPPED_MASTER_KEY_AAD,
        )
        .map_err(|_| anyhow::anyhow!("Неверный мастер-пароль или повреждённое хранилище"))?;

        ensure!(
            unwrapped_master_key.len() == DERIVED_KEY_LENGTH,
            "Неверный мастер-пароль или повреждённое хранилище"
        );

        let mut master_key = Zeroizing::new([0_u8; DERIVED_KEY_LENGTH]);

        master_key.copy_from_slice(unwrapped_master_key.as_slice());

        // Дополнительно проверяем Master Key независимым маркером.
        let key_check = crypto::decrypt(&*master_key, &metadata.key_check, KEY_CHECK_AAD)
            .map_err(|_| anyhow::anyhow!("Неверный мастер-пароль или повреждённое хранилище"))?;

        ensure!(
            key_check.as_slice() == KEY_CHECK_MARKER,
            "Неверный мастер-пароль или повреждённое хранилище"
        );

        // Только после успешной проверки открываем сессию.
        {
            let mut session = self.lock_session()?;
            session.master_key = Some(master_key);
            session.last_activity = Some(Instant::now());
        }

        self.read_runtime_status()
    }

    /// Закрываем текущую сессию и уничтожаем Master Key в памяти.
    pub fn lock_vault(&self) -> Result<VaultRuntimeStatusDto> {
        let _transition = self.lock_session_transition()?;
        {
            let mut session = self.lock_session()?;
            session.master_key = None;
            session.last_activity = None;
        }

        self.read_runtime_status()
    }

    /// Создаём зашифрованную копию SQLite только из активной сессии.
    /// Snapshot не записывается во временный plaintext-файл.
    pub fn create_backup(&self, request: CreateVaultBackupRequestDto) -> Result<Vec<u8>> {
        let _operation = self.lock_operation()?;
        let _master_key = self.active_master_key()?;
        let snapshot = self.repository.snapshot_database()?;

        backup_storage::encrypt_backup(request.backup_password.expose_secret(), snapshot.as_slice())
    }

    /// Восстанавливаем проверенный .vxb и блокируем сессию после замены активной БД.
    pub fn restore_backup(
        &self,
        backup_password: SecretString,
        backup_data: Zeroizing<Vec<u8>>,
    ) -> Result<VaultRuntimeStatusDto> {
        let _transition = self
            .lock_session_transition()
            .context("Не удалось заблокировать сессию перед Restore")?;
        let snapshot =
            backup_storage::decrypt_backup(backup_password.expose_secret(), backup_data.as_slice())
                .context("Не удалось расшифровать файл резервной копии")?;

        // До замены базы проверяем схему и криптографический заголовок Vault.
        let metadata = self
            .repository
            .inspect_snapshot(snapshot.as_slice())
            .context("Не удалось проверить заголовок и настройки резервной копии")?;
        validate_metadata(&metadata)
            .context("Криптографический заголовок резервной копии некорректен")?;
        self.repository
            .replace_database_from_snapshot(snapshot.as_slice())
            .context("Не удалось заменить SQLite базу восстановленным snapshot")?;

        // Старая сессия не должна продолжить работу с новым содержимым БД.
        {
            let mut session = self
                .lock_session()
                .context("Не удалось очистить ключ старой сессии после Restore")?;
            session.master_key = None;
            session.last_activity = None;
        }

        let restored_settings = self
            .repository
            .read_security_settings()
            .context("Не удалось повторно прочитать настройки после Restore")?;
        let mut current_settings = self
            .security_settings
            .lock()
            .map_err(|_| anyhow::anyhow!("Состояние настроек безопасности повреждено"))?;
        *current_settings = restored_settings;

        self.read_runtime_status()
            .context("Не удалось получить статус восстановленного Vault")
    }

    /// Возвращаем Master Key только если срок сессии ещё не истёк.
    fn active_master_key(&self) -> Result<Zeroizing<[u8; DERIVED_KEY_LENGTH]>> {
        let settings = self.current_security_settings()?;
        let idle_limit = Duration::from_secs(u64::from(settings.auto_lock_minutes) * 60);
        let mut session = self.lock_session()?;

        let is_expired = session.master_key.is_some()
            && session
                .last_activity
                .map_or(true, |last_activity| last_activity.elapsed() >= idle_limit);

        if is_expired {
            session.master_key = None;
            session.last_activity = None;
            anyhow::bail!("Сессия Vaultix истекла из-за бездействия");
        }

        let master_key = session
            .master_key
            .as_ref()
            .context("Хранилище заблокировано")?;
        let master_key_copy = **master_key;

        // Любая успешная операция с секретами обновляет серверное время активности.
        session.last_activity = Some(Instant::now());

        Ok(Zeroizing::new(master_key_copy))
    }

    /// Читаем настройки под короткой блокировкой, копируя только публичные параметры.
    fn current_security_settings(&self) -> Result<SecuritySettings> {
        self.security_settings
            .lock()
            .map(|settings| *settings)
            .map_err(|_| anyhow::anyhow!("Состояние настроек безопасности повреждено"))
    }

    /// Возвращаем публичную модель настроек для UI.
    pub fn get_security_settings(&self) -> Result<SecuritySettingsDto> {
        let settings = self.current_security_settings()?;
        Ok(SecuritySettingsDto {
            auto_lock_minutes: settings.auto_lock_minutes,
            lock_on_minimize: settings.lock_on_minimize,
            clipboard_clear_seconds: settings.clipboard_clear_seconds,
        })
    }

    /// Сохраняем настройки блокировки и очистки буфера в SQLite.
    pub fn save_security_settings(
        &self,
        request: SaveSecuritySettingsRequestDto,
    ) -> Result<SecuritySettingsDto> {
        let _transition = self.lock_session_transition()?;

        let settings = SecuritySettings {
            auto_lock_minutes: request.auto_lock_minutes,
            lock_on_minimize: request.lock_on_minimize,
            clipboard_clear_seconds: request.clipboard_clear_seconds,
        };

        anyhow::ensure!(
            (1..=120).contains(&settings.auto_lock_minutes),
            "Автоблокировка должна быть от 1 до 120 минут"
        );
        anyhow::ensure!(
            (5..=600).contains(&settings.clipboard_clear_seconds),
            "Очистка буфера должна быть от 5 до 600 секунд"
        );

        self.repository.save_security_settings(&settings)?;

        let mut current = self
            .security_settings
            .lock()
            .map_err(|_| anyhow::anyhow!("Состояние настроек безопасности повреждено"))?;
        *current = settings;

        Ok(SecuritySettingsDto {
            auto_lock_minutes: settings.auto_lock_minutes,
            lock_on_minimize: settings.lock_on_minimize,
            clipboard_clear_seconds: settings.clipboard_clear_seconds,
        })
    }

    /// Регистрируем реальную активность UI, не позволяя ей воскресить уже истёкшую сессию.
    pub fn register_user_activity(&self) -> Result<VaultRuntimeStatusDto> {
        let _operation = self.lock_operation()?;
        let settings = self.current_security_settings()?;
        let idle_limit = Duration::from_secs(u64::from(settings.auto_lock_minutes) * 60);
        let mut session = self.lock_session()?;

        if session.master_key.is_some()
            && session
                .last_activity
                .map_or(true, |last_activity| last_activity.elapsed() >= idle_limit)
        {
            session.master_key = None;
            session.last_activity = None;
        } else if session.master_key.is_some() {
            session.last_activity = Some(Instant::now());
        }

        drop(session);
        self.read_runtime_status()
    }

    /// Фоновая проверка работает независимо от JS-таймеров WebView.
    /// Фоновая проверка независимо от WebView очищает clipboard при истечении сессии.
    pub fn start_idle_monitor<F>(&self, on_locked: F) -> Result<()>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let manager = self.clone();

        thread::Builder::new()
            .name("vaultix-idle-lock".to_owned())
            .spawn(move || {
                loop {
                    thread::sleep(Duration::from_millis(500));

                    match manager.lock_if_idle() {
                        Ok(true) => on_locked(),
                        Ok(false) => {}
                        Err(_) => break,
                    }
                }
            })
            .context("Не удалось запустить монитор автоматической блокировки")?;

        Ok(())
    }

    /// Возвращает true только когда Backend действительно заблокировал истёкшую сессию.
    pub fn lock_if_idle(&self) -> Result<bool> {
        let _transition = self.lock_session_transition()?;
        let settings = self.current_security_settings()?;
        let idle_limit = Duration::from_secs(u64::from(settings.auto_lock_minutes) * 60);
        let mut session = self.lock_session()?;

        let expired = session.master_key.is_some()
            && session
                .last_activity
                .map_or(true, |last_activity| last_activity.elapsed() >= idle_limit);

        if expired {
            session.master_key = None;
            session.last_activity = None;
        }

        Ok(expired)
    }

    /// Проверяем активную сессию перед любой операцией, которая выдаёт секрет из буфера.
    pub fn ensure_unlocked(&self) -> Result<()> {
        let _master_key = self.active_master_key()?;
        Ok(())
    }

    /// Загружаем пользовательские категории из SQLite и расшифровываем их только в открытой сессии.
    pub fn list_categories(&self) -> Result<Vec<CategoryDto>> {
        let _operation = self.lock_operation()?;
        let master_key = self.active_master_key()?;
        self.repository
            .list_categories()?
            .into_iter()
            .map(|category| decrypt_category(&master_key, category))
            .collect()
    }

    /// Создаём уникальную категорию и сохраняем её имя под Master Key.
    pub fn create_category(&self, request: CreateCategoryRequestDto) -> Result<CategoryDto> {
        // Эксклюзивный gate сериализует создание категорий и не допускает дубли при гонке IPC.
        let _transition = self.lock_session_transition()?;
        let name = request.name.trim().to_owned();
        validate_category_name(&name)?;
        let master_key = self.active_master_key()?;

        for existing in self.repository.list_categories()? {
            let existing = decrypt_category(&master_key, existing)?;
            ensure!(
                existing.name.to_lowercase() != name.to_lowercase(),
                "Категория с таким названием уже существует"
            );
        }

        for built_in in ["Работа", "Личные", "Игры", "Социальные"] {
            ensure!(
                built_in.to_lowercase() != name.to_lowercase(),
                "Категория с таким названием уже существует"
            );
        }

        let id = generate_record_id()?;
        let timestamp = current_unix_timestamp()?;
        let aad = category_aad(&id);
        let encrypted_payload = crypto::encrypt(&master_key, name.as_bytes(), &aad)?;
        let category = EncryptedCategory {
            id: id.clone(),
            encrypted_payload,
            payload_version: CATEGORY_PAYLOAD_VERSION,
            created_at: timestamp,
            updated_at: timestamp,
        };

        self.repository.insert_category(&category)?;

        Ok(CategoryDto {
            id,
            name,
            created_at: timestamp,
            updated_at: timestamp,
        })
    }

    /// Переименовываем категорию и одновременно переносим все связанные записи.
    /// Перешифрование записей и изменение категории фиксируются одной SQLite-транзакцией.
    pub fn rename_category(&self, request: RenameCategoryRequestDto) -> Result<CategoryDto> {
        let _transition = self.lock_session_transition()?;
        validate_record_id(&request.id)?;
        let name = request.name.trim().to_owned();
        validate_category_name(&name)?;
        let master_key = self.active_master_key()?;
        let encrypted_categories = self.repository.list_categories()?;
        let mut selected = None;

        for encrypted in encrypted_categories {
            let category = decrypt_category(&master_key, encrypted.clone())?;
            if encrypted.id == request.id {
                selected = Some(encrypted);
            } else {
                ensure!(
                    category.name.to_lowercase() != name.to_lowercase(),
                    "Категория с таким названием уже существует"
                );
            }
        }

        let existing = selected.context("Пользовательская категория не найдена")?;
        ensure!(
            !["Работа", "Личные", "Игры", "Социальные"]
                .iter()
                .any(|built_in| built_in.eq_ignore_ascii_case(&name)),
            "Категория с таким названием уже существует"
        );

        let timestamp = current_unix_timestamp()?.max(existing.updated_at);
        let aad = category_aad(&existing.id);
        let encrypted_payload = crypto::encrypt(&master_key, name.as_bytes(), &aad)?;
        let replacement = EncryptedCategory {
            id: existing.id.clone(),
            encrypted_payload,
            payload_version: CATEGORY_PAYLOAD_VERSION,
            created_at: existing.created_at,
            updated_at: timestamp,
        };
        let entries = rewrite_category_entries(
            &master_key,
            self.repository.list_entries()?,
            &decrypt_category(&master_key, existing.clone())?.name,
            &name,
        )?;
        self.repository
            .apply_category_change(&entries, Some(&replacement), None)?;

        Ok(CategoryDto {
            id: existing.id,
            name,
            created_at: existing.created_at,
            updated_at: timestamp,
        })
    }

    /// Удаляем категорию только после атомарного переноса всех её записей.
    pub fn delete_category(&self, request: DeleteCategoryRequestDto) -> Result<()> {
        let _transition = self.lock_session_transition()?;
        validate_record_id(&request.id)?;
        let destination = request.reassign_to.trim().to_owned();
        validate_category_name(&destination)?;
        let master_key = self.active_master_key()?;
        let categories = self.repository.list_categories()?;
        let mut source_name = None;
        // to_lowercase корректно сопоставляет кириллицу; eq_ignore_ascii_case
        // обрабатывает только ASCII и ошибочно отклоняет, например, «личные».
        let normalized_destination = destination.to_lowercase();
        let mut destination_name = ["Работа", "Личные", "Игры", "Социальные"]
            .iter()
            .find(|name| name.to_lowercase() == normalized_destination)
            .map(|name| (*name).to_owned());

        for encrypted in categories {
            let category = decrypt_category(&master_key, encrypted.clone())?;
            if encrypted.id == request.id {
                source_name = Some(category.name);
            } else if category.name.eq_ignore_ascii_case(&destination) {
                destination_name = Some(category.name);
            }
        }

        let source_name = source_name.context("Пользовательская категория не найдена")?;
        let destination_name =
            destination_name.context("Целевая категория не существует. Сначала создайте её.")?;
        ensure!(
            !source_name.eq_ignore_ascii_case(&destination_name),
            "Нельзя перенести записи в удаляемую категорию"
        );

        let entries = rewrite_category_entries(
            &master_key,
            self.repository.list_entries()?,
            &source_name,
            &destination_name,
        )?;
        self.repository
            .apply_category_change(&entries, None, Some(&request.id))
    }

    /// Переименовываем тег во всех связанных записях атомарно.
    pub fn rename_tag(&self, request: RenameTagRequestDto) -> Result<usize> {
        let _transition = self.lock_session_transition()?;
        ensure!(
            !request.id.trim().is_empty()
                && request.id.len() <= 64
                && !request.id.chars().any(char::is_control),
            "Некорректный идентификатор тега"
        );
        let name = request.name.trim().to_owned();
        ensure!(!name.is_empty(), "Введите название тега");
        ensure!(
            name.chars().count() <= 32,
            "Название тега не должно превышать 32 символа"
        );
        ensure!(
            !name.chars().any(char::is_control),
            "Название тега содержит недопустимые символы"
        );
        let master_key = self.active_master_key()?;
        let mut replacements = Vec::new();
        let mut affected = 0usize;

        for encrypted in self.repository.list_entries()? {
            let mut record = decrypt_credential(&master_key, encrypted.clone())?;
            if !record.payload.tags.iter().any(|tag| tag.id == request.id) {
                continue;
            }
            ensure!(
                !record
                    .payload
                    .tags
                    .iter()
                    .any(|other| other.id != request.id && other.name.eq_ignore_ascii_case(&name)),
                "В одной записи уже существует тег с таким названием"
            );

            for tag in &mut record.payload.tags {
                if tag.id == request.id {
                    tag.name = name.clone();
                }
            }

            let plaintext = Zeroizing::new(
                serde_json::to_vec(&record.payload).context("Не удалось сериализовать запись")?,
            );
            let (wrapped_dek, encrypted_payload) = envelope::seal_record(
                &master_key,
                &encrypted.id,
                &record.payload.record_type,
                plaintext.as_slice(),
            )?;
            replacements.push(EncryptedCredential {
                id: encrypted.id,
                record_type: record.payload.record_type.clone(),
                wrapped_dek,
                encrypted_payload,
                payload_version: RECORD_PAYLOAD_VERSION,
                created_at: encrypted.created_at,
                updated_at: current_unix_timestamp()?.max(encrypted.updated_at),
            });
            affected += 1;
        }

        ensure!(affected > 0, "Тег больше не используется в записях");
        self.repository.apply_entry_changes(&replacements)?;
        Ok(affected)
    }

    /// Удаляем тег из всех связанных записей одной транзакцией.
    pub fn delete_tag(&self, request: DeleteTagRequestDto) -> Result<usize> {
        let _transition = self.lock_session_transition()?;
        ensure!(
            !request.id.trim().is_empty()
                && request.id.len() <= 64
                && !request.id.chars().any(char::is_control),
            "Некорректный идентификатор тега"
        );
        let master_key = self.active_master_key()?;
        let mut replacements = Vec::new();
        let mut affected = 0usize;

        for encrypted in self.repository.list_entries()? {
            let mut record = decrypt_credential(&master_key, encrypted.clone())?;
            let previous_len = record.payload.tags.len();
            record.payload.tags.retain(|tag| tag.id != request.id);
            if record.payload.tags.len() == previous_len {
                continue;
            }

            let plaintext = Zeroizing::new(
                serde_json::to_vec(&record.payload).context("Не удалось сериализовать запись")?,
            );
            let (wrapped_dek, encrypted_payload) = envelope::seal_record(
                &master_key,
                &encrypted.id,
                &record.payload.record_type,
                plaintext.as_slice(),
            )?;
            replacements.push(EncryptedCredential {
                id: encrypted.id,
                record_type: record.payload.record_type.clone(),
                wrapped_dek,
                encrypted_payload,
                payload_version: RECORD_PAYLOAD_VERSION,
                created_at: encrypted.created_at,
                updated_at: current_unix_timestamp()?.max(encrypted.updated_at),
            });
            affected += 1;
        }

        ensure!(affected > 0, "Тег больше не используется в записях");
        self.repository.apply_entry_changes(&replacements)?;
        Ok(affected)
    }

    /// Загружаем независимый каталог тегов только после разблокировки Vault.
    pub fn list_tag_catalog(&self) -> Result<Vec<TagCatalogDto>> {
        let _operation = self.lock_operation()?;
        let master_key = self.active_master_key()?;
        self.repository
            .list_tags()?
            .into_iter()
            .map(|tag| decrypt_tag_catalog(&master_key, tag))
            .collect()
    }

    /// Создаём тег независимо от записей; название и палитра сразу шифруются Master Key.
    pub fn create_tag_catalog(&self, request: CreateTagCatalogRequestDto) -> Result<TagCatalogDto> {
        let _transition = self.lock_session_transition()?;
        let tag = CredentialTagDto {
            id: generate_record_id()?,
            name: request.name.trim().to_owned(),
            text_color: request.text_color,
            background_color: request.background_color,
            border_color: request.border_color,
        };
        validate_catalog_tag(&tag)?;
        let master_key = self.active_master_key()?;
        for encrypted in self.repository.list_tags()? {
            let existing = decrypt_tag_payload(&master_key, encrypted)?;
            ensure!(
                existing.name.to_lowercase() != tag.name.to_lowercase(),
                "Тег с таким названием уже существует"
            );
        }
        let timestamp = current_unix_timestamp()?;
        let plaintext = Zeroizing::new(serde_json::to_vec(&tag)?);
        let encrypted_payload =
            crypto::encrypt(&master_key, plaintext.as_slice(), &tag_aad(&tag.id))?;
        self.repository.insert_tag(&EncryptedTag {
            id: tag.id.clone(),
            encrypted_payload,
            payload_version: TAG_PAYLOAD_VERSION,
            created_at: timestamp,
            updated_at: timestamp,
        })?;
        Ok(TagCatalogDto {
            id: tag.id,
            name: tag.name,
            text_color: tag.text_color,
            background_color: tag.background_color,
            border_color: tag.border_color,
            created_at: timestamp,
            updated_at: timestamp,
        })
    }

    /// Обновляем название и палитру тега, атомарно синхронизируя все связанные записи.
    pub fn update_tag_catalog(&self, request: UpdateTagCatalogRequestDto) -> Result<TagCatalogDto> {
        let _transition = self.lock_session_transition()?;
        validate_tag_id(&request.id)?;
        let replacement_payload = CredentialTagDto {
            id: request.id.clone(),
            name: request.name.trim().to_owned(),
            text_color: request.text_color,
            background_color: request.background_color,
            border_color: request.border_color,
        };
        validate_catalog_tag(&replacement_payload)?;
        let master_key = self.active_master_key()?;
        let mut selected: Option<EncryptedTag> = None;
        for encrypted in self.repository.list_tags()? {
            let existing = decrypt_tag_payload(&master_key, encrypted.clone())?;
            if encrypted.id == request.id {
                selected = Some(encrypted);
            } else {
                ensure!(
                    existing.name.to_lowercase() != replacement_payload.name.to_lowercase(),
                    "Тег с таким названием уже существует"
                );
            }
        }
        let existing = selected.context("Тег не найден в глобальном каталоге")?;
        let timestamp = current_unix_timestamp()?.max(existing.updated_at);
        let plaintext = Zeroizing::new(serde_json::to_vec(&replacement_payload)?);
        let encrypted_payload =
            crypto::encrypt(&master_key, plaintext.as_slice(), &tag_aad(&request.id))?;
        let encrypted_tag = EncryptedTag {
            id: request.id.clone(),
            encrypted_payload,
            payload_version: TAG_PAYLOAD_VERSION,
            created_at: existing.created_at,
            updated_at: timestamp,
        };
        let mut replacements = Vec::new();
        for encrypted in self.repository.list_entries()? {
            let mut record = decrypt_credential(&master_key, encrypted.clone())?;
            let mut changed = false;
            for tag in &mut record.payload.tags {
                if tag.id == request.id {
                    tag.name = replacement_payload.name.clone();
                    tag.text_color = replacement_payload.text_color.clone();
                    tag.background_color = replacement_payload.background_color.clone();
                    tag.border_color = replacement_payload.border_color.clone();
                    changed = true;
                }
            }
            if changed {
                let plaintext = Zeroizing::new(serde_json::to_vec(&record.payload)?);
                let (wrapped_dek, encrypted_payload) = envelope::seal_record(
                    &master_key,
                    &encrypted.id,
                    &record.payload.record_type,
                    plaintext.as_slice(),
                )?;
                replacements.push(EncryptedCredential {
                    id: encrypted.id,
                    record_type: record.payload.record_type.clone(),
                    wrapped_dek,
                    encrypted_payload,
                    payload_version: RECORD_PAYLOAD_VERSION,
                    created_at: encrypted.created_at,
                    updated_at: current_unix_timestamp()?.max(encrypted.updated_at),
                });
            }
        }
        self.repository
            .apply_tag_change(&replacements, Some(&encrypted_tag), None)?;
        Ok(TagCatalogDto {
            id: request.id,
            name: replacement_payload.name,
            text_color: replacement_payload.text_color,
            background_color: replacement_payload.background_color,
            border_color: replacement_payload.border_color,
            created_at: existing.created_at,
            updated_at: timestamp,
        })
    }

    /// Удаляем тег из каталога и связанных записей одной транзакцией.
    pub fn delete_tag_catalog(&self, request: TagCatalogIdRequestDto) -> Result<usize> {
        let _transition = self.lock_session_transition()?;
        validate_tag_id(&request.id)?;
        let master_key = self.active_master_key()?;
        let exists = self
            .repository
            .list_tags()?
            .into_iter()
            .any(|tag| tag.id == request.id);
        ensure!(exists, "Тег не найден в глобальном каталоге");
        let mut replacements = Vec::new();
        let mut affected = 0usize;
        for encrypted in self.repository.list_entries()? {
            let mut record = decrypt_credential(&master_key, encrypted.clone())?;
            let previous = record.payload.tags.len();
            record.payload.tags.retain(|tag| tag.id != request.id);
            if previous == record.payload.tags.len() {
                continue;
            }
            let plaintext = Zeroizing::new(serde_json::to_vec(&record.payload)?);
            let (wrapped_dek, encrypted_payload) = envelope::seal_record(
                &master_key,
                &encrypted.id,
                &record.payload.record_type,
                plaintext.as_slice(),
            )?;
            replacements.push(EncryptedCredential {
                id: encrypted.id,
                record_type: record.payload.record_type.clone(),
                wrapped_dek,
                encrypted_payload,
                payload_version: RECORD_PAYLOAD_VERSION,
                created_at: encrypted.created_at,
                updated_at: current_unix_timestamp()?.max(encrypted.updated_at),
            });
            affected += 1;
        }
        self.repository
            .apply_tag_change(&replacements, None, Some(&request.id))?;
        Ok(affected)
    }

    /// Импортируем старые теги из payload записей, сохраняя исходные ID и палитру.
    /// Повторный запуск безопасен: уже существующие ID не перезаписываются.
    pub fn import_legacy_tag_catalog(&self) -> Result<usize> {
        let _transition = self.lock_session_transition()?;
        let master_key = self.active_master_key()?;
        let existing_ids: HashSet<String> = self
            .repository
            .list_tags()?
            .into_iter()
            .map(|tag| tag.id)
            .collect();
        // Сериализованные копии храним в Zeroizing, а исходный DTO оставляем владельцем строк
        // до Drop: это не позволяет обойти очистку CredentialPayloadDto.
        let mut legacy_tags = BTreeMap::<String, Zeroizing<Vec<u8>>>::new();

        for encrypted_entry in self.repository.list_entries()? {
            let record = decrypt_credential(&master_key, encrypted_entry)?;
            for tag in &record.payload.tags {
                if existing_ids.contains(&tag.id) {
                    continue;
                }
                validate_catalog_tag(tag)?;
                let serialized = Zeroizing::new(serde_json::to_vec(tag)?);

                if let Some(existing) = legacy_tags.get(&tag.id) {
                    ensure!(
                        existing.as_slice() == serialized.as_slice(),
                        "У старого тега с ID {} обнаружены разные названия или цвета в записях",
                        tag.id
                    );
                } else {
                    legacy_tags.insert(tag.id.clone(), serialized);
                }
            }
        }

        if legacy_tags.is_empty() {
            return Ok(0);
        }

        let timestamp = current_unix_timestamp()?;
        let mut encrypted_tags = Vec::with_capacity(legacy_tags.len());
        for (id, plaintext) in legacy_tags {
            let encrypted_payload =
                crypto::encrypt(&master_key, plaintext.as_slice(), &tag_aad(&id))?;
            encrypted_tags.push(EncryptedTag {
                id,
                encrypted_payload,
                payload_version: TAG_PAYLOAD_VERSION,
                created_at: timestamp,
                updated_at: timestamp,
            });
        }

        self.repository.insert_tags_if_missing(&encrypted_tags)
    }

    /// Создаём запись с независимым DEK. В SQLite попадают только конверты и технические поля.
    pub fn create_credential(
        &self,
        request: CreateCredentialRequestDto,
    ) -> Result<CredentialRecordDto> {
        let _operation = self.lock_operation()?;
        let payload = request.payload;
        validate_credential_payload(&payload)?;

        let master_key = self.active_master_key()?;
        let id = generate_record_id()?;
        let timestamp = current_unix_timestamp()?;
        let plaintext = Zeroizing::new(
            serde_json::to_vec(&payload).context("Не удалось сериализовать запись")?,
        );

        let (wrapped_dek, encrypted_payload) =
            envelope::seal_record(&master_key, &id, &payload.record_type, plaintext.as_slice())?;

        let entry = EncryptedCredential {
            id: id.clone(),
            record_type: payload.record_type.clone(),
            wrapped_dek,
            encrypted_payload,
            payload_version: RECORD_PAYLOAD_VERSION,
            created_at: timestamp,
            updated_at: timestamp,
        };

        self.repository.insert_entry(&entry)?;

        Ok(CredentialRecordDto {
            id,
            created_at: timestamp,
            updated_at: timestamp,
            payload,
        })
    }

    /// Расшифровываем список только при активной сессии; поиск не использует plaintext-индексы.
    pub fn list_credentials(
        &self,
        request: SearchCredentialsRequestDto,
    ) -> Result<Vec<CredentialRecordDto>> {
        let _operation = self.lock_operation()?;
        ensure!(
            request.query.len() <= 256,
            "Поисковый запрос слишком длинный"
        );

        let master_key = self.active_master_key()?;
        let query = request.query.trim().to_lowercase();
        let encrypted_entries = self.repository.list_entries()?;
        let mut records = Vec::with_capacity(encrypted_entries.len());

        for entry in encrypted_entries {
            let record = decrypt_credential(&master_key, entry)?;
            let matches = query.is_empty()
                || record.payload.title.to_lowercase().contains(&query)
                || record.payload.username.to_lowercase().contains(&query)
                || record.payload.website.to_lowercase().contains(&query)
                || record.payload.notes.to_lowercase().contains(&query)
                || record.payload.category.to_lowercase().contains(&query)
                || record.payload.record_type.to_lowercase().contains(&query);

            if matches {
                records.push(record);
            }
        }

        Ok(records)
    }

    /// Отдаём список метаданных без секретных полей для компактных представлений.
    pub fn list_credential_summaries(
        &self,
        request: SearchCredentialsRequestDto,
    ) -> Result<Vec<crate::core::dto::CredentialSummaryDto>> {
        // Полные записи расшифровываются внутри защищённой операции, затем payload очищается при Drop.
        let records = self.list_credentials(request)?;
        Ok(records
            .into_iter()
            .map(|record| crate::core::dto::CredentialSummaryDto {
                id: record.id,
                record_type: record.payload.record_type.clone(),
                title: record.payload.title.clone(),
                username: record.payload.username.clone(),
                website: record.payload.website.clone(),
                category: record.payload.category.clone(),
                icon: record.payload.icon.clone(),
                icon_color: record.payload.icon_color.clone(),
                favorite: record.payload.favorite,
                created_at: record.created_at,
                updated_at: record.updated_at,
            })
            .collect())
    }

    /// Возвращаем список разрешённых origin только из разблокированного Vault.
    pub fn list_browser_autofill_sites(&self) -> Result<Vec<BrowserAutofillSiteDto>> {
        let _operation = self.lock_operation()?;
        let master_key = self.active_master_key()?;
        self.repository
            .list_browser_sites()?
            .into_iter()
            .map(|site| decrypt_browser_site(&master_key, site))
            .collect()
    }

    /// Добавляем нормализованный origin в зашифрованный allowlist.
    pub fn add_browser_autofill_site(
        &self,
        request: AddBrowserAutofillSiteRequestDto,
    ) -> Result<BrowserAutofillSiteDto> {
        // Эксклюзивная блокировка не допускает одновременного добавления дубликатов.
        let _operation = self.lock_session_transition()?;
        let origin = crate::browser_autofill::parse_browser_origin(&request.origin)?;
        let master_key = self.active_master_key()?;
        let existing_sites = self.repository.list_browser_sites()?;
        ensure!(
            existing_sites.len() < MAX_BROWSER_AUTOFILL_SITES,
            "Достигнут лимит разрешённых сайтов Browser Autofill"
        );
        for encrypted in existing_sites {
            let existing = decrypt_browser_site(&master_key, encrypted)?;
            ensure!(
                existing.origin != origin.canonical_value(),
                "Этот сайт уже разрешён для Browser Autofill"
            );
        }
        let id = generate_record_id()?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("Системное время некорректно")?
            .as_secs() as i64;
        let plaintext = Zeroizing::new(origin.canonical_value().as_bytes().to_vec());
        let encrypted_payload = crypto::encrypt(
            &master_key,
            plaintext.as_slice(),
            &browser_site_aad(&id),
        )?;
        let encrypted = EncryptedBrowserSite {
            id: id.clone(),
            encrypted_payload,
            payload_version: 1,
            created_at: now,
            updated_at: now,
        };
        self.repository.insert_browser_site(&encrypted)?;
        Ok(BrowserAutofillSiteDto {
            id,
            origin: origin.canonical_value().to_owned(),
            created_at: now,
            updated_at: now,
        })
    }

    /// Удаляем разрешение; повторное удаление неизвестного ID возвращает ошибку.
    pub fn remove_browser_autofill_site(
        &self,
        request: BrowserAutofillSiteIdRequestDto,
    ) -> Result<()> {
        let _operation = self.lock_session_transition()?;
        validate_tag_id(&request.id)?;
        let _master_key = self.active_master_key()?;
        self.repository.delete_browser_site(&request.id)
    }

    /// Ищем только login-записи для точного origin. Пароль никогда не входит в ответ.
    ///
    /// Метод пока не экспортирован в Tauri IPC: до подключения allowlist и Native
    /// Messaging он доступен только внутреннему backend-коду и тестам.
    pub fn list_browser_autofill_candidates(
        &self,
        origin_value: &str,
    ) -> Result<Vec<crate::core::dto::CredentialSummaryDto>> {
        let _operation = self.lock_operation()?;
        let origin = crate::browser_autofill::parse_browser_origin(origin_value)?;
        let master_key = self.active_master_key()?;
        let mut allowed = false;
        for encrypted_site in self.repository.list_browser_sites()? {
            let site = decrypt_browser_site(&master_key, encrypted_site)?;
            if site.origin == origin.canonical_value() {
                allowed = true;
                break;
            }
        }
        ensure!(allowed, "Сайт не разрешён в настройках Browser Autofill");
        let encrypted_entries = self.repository.list_entries()?;
        let mut candidates = Vec::new();

        for entry in encrypted_entries {
            let record = decrypt_credential(&master_key, entry)?;

            // Autofill работает только с учётными записями, не с заметками и картами.
            if record.payload.record_type != "login"
                || !crate::browser_autofill::website_matches_origin(
                    &record.payload.website,
                    &origin,
                )
            {
                continue;
            }

            // Создаём DTO с публичными метаданными; password и notes не копируются.
            candidates.push(crate::core::dto::CredentialSummaryDto {
                id: record.id,
                record_type: record.payload.record_type.clone(),
                title: record.payload.title.clone(),
                username: record.payload.username.clone(),
                website: record.payload.website.clone(),
                category: record.payload.category.clone(),
                icon: record.payload.icon.clone(),
                icon_color: record.payload.icon_color.clone(),
                favorite: record.payload.favorite,
                created_at: record.created_at,
                updated_at: record.updated_at,
            });

            if candidates.len() >= MAX_BROWSER_AUTOFILL_CANDIDATES {
                break;
            }
        }

        Ok(candidates)
    }

    /// Получаем одну запись по случайному идентификатору.
    pub fn get_credential(&self, request: CredentialIdRequestDto) -> Result<CredentialRecordDto> {
        let _operation = self.lock_operation()?;
        validate_record_id(&request.id)?;

        let master_key = self.active_master_key()?;
        let entry = self
            .repository
            .get_entry(&request.id)?
            .context("Запись не найдена")?;

        decrypt_credential(&master_key, entry)
    }

    /// Обновление проверяет старый конверт и повторно шифрует данные новым DEK.
    pub fn update_credential(
        &self,
        request: UpdateCredentialRequestDto,
    ) -> Result<CredentialRecordDto> {
        let _operation = self.lock_operation()?;
        validate_record_id(&request.id)?;
        validate_credential_payload(&request.payload)?;

        let master_key = self.active_master_key()?;
        let existing = self
            .repository
            .get_entry(&request.id)?
            .context("Запись не найдена")?;

        // Не позволяем перезаписать повреждённую или подменённую запись без проверки.
        let verified_previous = decrypt_credential(&master_key, existing.clone())?;
        drop(verified_previous);

        let timestamp = current_unix_timestamp()?.max(existing.created_at);
        let plaintext = Zeroizing::new(
            serde_json::to_vec(&request.payload).context("Не удалось сериализовать запись")?,
        );

        let (wrapped_dek, encrypted_payload) = envelope::seal_record(
            &master_key,
            &existing.id,
            &request.payload.record_type,
            plaintext.as_slice(),
        )?;

        let replacement = EncryptedCredential {
            id: existing.id.clone(),
            record_type: request.payload.record_type.clone(),
            wrapped_dek,
            encrypted_payload,
            payload_version: RECORD_PAYLOAD_VERSION,
            created_at: existing.created_at,
            updated_at: timestamp,
        };

        self.repository.update_entry(&replacement)?;

        Ok(CredentialRecordDto {
            id: existing.id,
            created_at: existing.created_at,
            updated_at: timestamp,
            payload: request.payload,
        })
    }

    /// Удаляем запись только из открытой сессии Vault.
    pub fn delete_credential(&self, request: CredentialIdRequestDto) -> Result<()> {
        let _operation = self.lock_operation()?;
        validate_record_id(&request.id)?;
        let _master_key = self.active_master_key()?;
        self.repository.delete_entry(&request.id)
    }

    /// Возвращаем состояние SQLite и состояние криптографической сессии.
    pub fn read_runtime_status(&self) -> Result<VaultRuntimeStatusDto> {
        let storage_state = self.repository.read_state()?;

        let unlocked = self.lock_session()?.master_key.is_some();

        Ok(build_status(storage_state, unlocked))
    }
}

/// Перешифровываем затронутые записи новым DEK, не меняя их идентификаторы.
fn rewrite_category_entries(
    master_key: &[u8; DERIVED_KEY_LENGTH],
    encrypted_entries: Vec<EncryptedCredential>,
    source_name: &str,
    destination_name: &str,
) -> Result<Vec<EncryptedCredential>> {
    let mut replacements = Vec::new();

    for encrypted in encrypted_entries {
        let mut record = decrypt_credential(master_key, encrypted.clone())?;
        if !record.payload.category.eq_ignore_ascii_case(source_name) {
            continue;
        }

        record.payload.category = destination_name.to_owned();
        let plaintext = Zeroizing::new(
            serde_json::to_vec(&record.payload).context("Не удалось сериализовать запись")?,
        );
        let (wrapped_dek, encrypted_payload) = envelope::seal_record(
            master_key,
            &encrypted.id,
            &record.payload.record_type,
            plaintext.as_slice(),
        )?;
        replacements.push(EncryptedCredential {
            id: encrypted.id,
            record_type: record.payload.record_type.clone(),
            wrapped_dek,
            encrypted_payload,
            payload_version: RECORD_PAYLOAD_VERSION,
            created_at: encrypted.created_at,
            updated_at: current_unix_timestamp()?.max(encrypted.updated_at),
        });
    }

    Ok(replacements)
}

/// Проверяем допустимый тип и ограничения размера до сериализации и шифрования.
fn validate_credential_payload(payload: &CredentialPayloadDto) -> Result<()> {
    const ALLOWED_TYPES: &[&str] = &[
        "login",
        "secure_note",
        "wifi",
        "ssh_api_key",
        "bank_card",
        "identity",
        "license",
        "server",
        "passkey",
    ];

    ensure!(
        ALLOWED_TYPES.contains(&payload.record_type.as_str()),
        "Неподдерживаемый тип записи"
    );
    ensure!(
        !payload.title.trim().is_empty(),
        "Название записи обязательно"
    );
    ensure!(
        payload.title.len() <= 160,
        "Название записи слишком длинное"
    );
    ensure!(
        payload.username.len() <= 512,
        "Имя пользователя слишком длинное"
    );
    ensure!(payload.password.len() <= 4096, "Пароль слишком длинный");
    ensure!(payload.website.len() <= 2048, "Адрес сайта слишком длинный");
    ensure!(payload.notes.len() <= 32 * 1024, "Заметка слишком длинная");
    ensure!(payload.category.len() <= 80, "Категория слишком длинная");
    ensure!(
        payload.icon.chars().count() <= 16,
        "Слишком длинный значок записи"
    );
    ensure!(payload.icon_url.len() <= 2048, "URL иконки слишком длинный");
    validate_hex_color(&payload.icon_color)?;
    ensure!(
        payload.icon_url.is_empty()
            || payload.icon_url.starts_with("https://")
            || payload.icon_url.starts_with("http://"),
        "URL иконки должен использовать HTTP или HTTPS"
    );
    ensure!(
        payload.tags.len() <= 8,
        "К записи можно добавить не более 8 тегов"
    );

    for (index, tag) in payload.tags.iter().enumerate() {
        ensure!(
            !tag.id.trim().is_empty() && tag.id.len() <= 64,
            "Некорректный ID тега"
        );
        ensure!(
            !tag.name.trim().is_empty() && tag.name.chars().count() <= 32,
            "Название тега должно содержать от 1 до 32 символов"
        );
        ensure!(
            !tag.name.chars().any(char::is_control),
            "Название тега содержит недопустимые символы"
        );
        ensure!(
            !payload.tags[..index].iter().any(|previous| {
                previous.id == tag.id || previous.name.eq_ignore_ascii_case(&tag.name)
            }),
            "Теги записи не должны повторяться"
        );
        validate_hex_color(&tag.text_color)?;
        validate_hex_color(&tag.background_color)?;
        validate_hex_color(&tag.border_color)?;
    }

    validate_hex_color(&payload.title_style.color)?;
    validate_hex_color(&payload.title_style.background)?;

    Ok(())
}

/// Разрешаем только HEX #RRGGBB, чтобы не допустить внедрения CSS.
fn validate_hex_color(value: &str) -> Result<()> {
    ensure!(
        value.len() == 7
            && value.starts_with('#')
            && value[1..].bytes().all(|byte| byte.is_ascii_hexdigit()),
        "Цвет должен быть указан в формате #RRGGBB"
    );
    Ok(())
}

/// Проверяем имя категории до шифрования и записи в SQLite.
fn validate_category_name(name: &str) -> Result<()> {
    ensure!(!name.is_empty(), "Введите название категории");
    ensure!(
        name.chars().count() <= 40,
        "Название категории не должно превышать 40 символов"
    );
    ensure!(
        !name.chars().any(char::is_control),
        "Название категории содержит недопустимые символы"
    );
    Ok(())
}

/// Контекст аутентификации привязывает ciphertext категории к её случайному ID.
fn category_aad(id: &str) -> Vec<u8> {
    format!("vaultix:category:{id}:v1").into_bytes()
}

/// Проверяем версию и расшифровываем только имя категории.
fn decrypt_category(
    master_key: &[u8; DERIVED_KEY_LENGTH],
    category: EncryptedCategory,
) -> Result<CategoryDto> {
    ensure!(
        category.payload_version == CATEGORY_PAYLOAD_VERSION,
        "Версия категории не поддерживается"
    );
    let aad = category_aad(&category.id);
    let plaintext = crypto::decrypt(master_key, &category.encrypted_payload, &aad)?;
    let name = String::from_utf8(plaintext.to_vec())
        .context("Зашифрованное имя категории имеет неверную кодировку")?;
    validate_category_name(&name)?;

    Ok(CategoryDto {
        id: category.id,
        name,
        created_at: category.created_at,
        updated_at: category.updated_at,
    })
}

/// AAD криптографически связывает разрешение с его случайным ID.
fn browser_site_aad(id: &str) -> Vec<u8> {
    format!("vaultix:browser-autofill-site:{id}:v1").into_bytes()
}

/// Проверяем версию и расшифровываем origin только внутри активной сессии Vault.
fn decrypt_browser_site(
    master_key: &[u8; DERIVED_KEY_LENGTH],
    encrypted: EncryptedBrowserSite,
) -> Result<BrowserAutofillSiteDto> {
    ensure!(
        encrypted.payload_version == 1,
        "Версия разрешённого сайта не поддерживается"
    );
    let plaintext = crypto::decrypt(
        master_key,
        &encrypted.encrypted_payload,
        &browser_site_aad(&encrypted.id),
    )?;
    let origin_value = String::from_utf8(plaintext.to_vec())
        .context("Повреждён payload разрешённого сайта")?;
    let origin = crate::browser_autofill::parse_browser_origin(&origin_value)?;
    ensure!(
        origin.canonical_value() == origin_value,
        "Origin в allowlist не находится в каноническом формате"
    );
    Ok(BrowserAutofillSiteDto {
        id: encrypted.id,
        origin: origin_value,
        created_at: encrypted.created_at,
        updated_at: encrypted.updated_at,
    })
}

/// AAD отделяет ciphertext каждого глобального тега.
fn tag_aad(id: &str) -> Vec<u8> {
    format!("vaultix:tag:{id}:v1").into_bytes()
}

/// Проверяем формат, длину и палитру глобального тега.
fn validate_catalog_tag(tag: &CredentialTagDto) -> Result<()> {
    validate_tag_id(&tag.id)?;
    ensure!(
        !tag.name.trim().is_empty() && tag.name.chars().count() <= 32,
        "Название тега должно содержать от 1 до 32 символов"
    );
    ensure!(
        !tag.name.chars().any(char::is_control),
        "Название тега содержит управляющие символы"
    );
    validate_hex_color(&tag.text_color)?;
    validate_hex_color(&tag.background_color)?;
    validate_hex_color(&tag.border_color)?;
    Ok(())
}

/// Расшифровываем payload с проверкой ID и версии.
fn decrypt_tag_payload(
    master_key: &[u8; DERIVED_KEY_LENGTH],
    encrypted: EncryptedTag,
) -> Result<CredentialTagDto> {
    ensure!(
        encrypted.payload_version == TAG_PAYLOAD_VERSION,
        "Версия тега не поддерживается"
    );
    let plaintext = crypto::decrypt(
        master_key,
        &encrypted.encrypted_payload,
        &tag_aad(&encrypted.id),
    )?;
    let tag: CredentialTagDto =
        serde_json::from_slice(&plaintext).context("Повреждён payload глобального тега")?;
    ensure!(
        tag.id == encrypted.id,
        "ID глобального тега не совпадает с authenticated payload"
    );
    validate_catalog_tag(&tag)?;
    Ok(tag)
}

/// Публичный DTO создаётся только после успешной проверки ciphertext.
fn decrypt_tag_catalog(
    master_key: &[u8; DERIVED_KEY_LENGTH],
    encrypted: EncryptedTag,
) -> Result<TagCatalogDto> {
    let tag = decrypt_tag_payload(master_key, encrypted.clone())?;
    Ok(TagCatalogDto {
        id: tag.id,
        name: tag.name,
        text_color: tag.text_color,
        background_color: tag.background_color,
        border_color: tag.border_color,
        created_at: encrypted.created_at,
        updated_at: encrypted.updated_at,
    })
}

/// ID создаётся из 128 случайных бит и передаётся в SQLite как hex-строка.
fn generate_record_id() -> Result<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut bytes = [0_u8; 16];

    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow::anyhow!("Не удалось создать ID записи: {error}"))?;

    let mut id = String::with_capacity(32);
    for byte in bytes {
        id.push(char::from(HEX[(byte >> 4) as usize]));
        id.push(char::from(HEX[(byte & 0x0f) as usize]));
    }

    Ok(id)
}

/// Проверяем формат ID до обращения к БД.
fn validate_record_id(id: &str) -> Result<()> {
    ensure!(
        id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "Некорректный идентификатор записи"
    );
    Ok(())
}

/// Разрешаем compact ID backend (32 hex) и сохранённый ранее UUID (36 символов).
fn validate_tag_id(id: &str) -> Result<()> {
    let compact = id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit());
    let uuid = id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        });

    ensure!(compact || uuid, "Некорректный идентификатор тега");
    Ok(())
}

/// Расшифровываем запись с проверкой версии, AAD и совпадения типа.
fn decrypt_credential(
    master_key: &[u8; DERIVED_KEY_LENGTH],
    entry: EncryptedCredential,
) -> Result<CredentialRecordDto> {
    ensure!(
        entry.payload_version == RECORD_PAYLOAD_VERSION,
        "Версия записи не поддерживается или запись требует миграции"
    );
    ensure!(
        !entry.wrapped_dek.is_empty(),
        "Запись не содержит обёрнутый DEK"
    );

    let plaintext = envelope::open_record(
        master_key,
        &entry.id,
        &entry.record_type,
        &entry.wrapped_dek,
        &entry.encrypted_payload,
    )?;

    let payload: CredentialPayloadDto = serde_json::from_slice(&plaintext)
        .context("Расшифрованное содержимое записи имеет неверный формат")?;

    ensure!(
        payload.record_type == entry.record_type,
        "Тип записи не совпадает с аутентифицированным заголовком"
    );

    Ok(CredentialRecordDto {
        id: entry.id,
        created_at: entry.created_at,
        updated_at: entry.updated_at,
        payload,
    })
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
            == crypto::NONCE_LENGTH + DERIVED_KEY_LENGTH + crypto::AUTH_TAG_LENGTH,
        "Некорректная длина зашифрованного Master Key"
    );

    ensure!(
        metadata.key_check.len()
            == crypto::NONCE_LENGTH + KEY_CHECK_MARKER.len() + crypto::AUTH_TAG_LENGTH,
        "Некорректная длина контрольного маркера Vault"
    );

    ensure!(
        metadata.created_at > 0 && metadata.updated_at >= metadata.created_at,
        "Некорректные временные метки Vault"
    );

    Ok(())
}

/// Unix timestamp используется только для метаданных.
fn current_unix_timestamp() -> Result<i64> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("Системное время меньше Unix Epoch")?;

    i64::try_from(duration.as_secs()).context("Системное время выходит за поддерживаемый диапазон")
}

/// Собираем статус отдельно, чтобы его можно было проверять тестами.
fn build_status(storage_state: VaultStorageState, unlocked: bool) -> VaultRuntimeStatusDto {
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
        sync::atomic::{AtomicU64, Ordering},
        time::{Duration, Instant},
    };

    use anyhow::{Context, Result};

    use crate::{
        core::dto::{
            AddBrowserAutofillSiteRequestDto, BrowserAutofillSiteIdRequestDto,
            CreateCategoryRequestDto, CreateCredentialRequestDto, CreateVaultBackupRequestDto,
            CreateVaultRequestDto, CredentialIdRequestDto, CredentialPayloadDto,
            DeleteCategoryRequestDto, RenameCategoryRequestDto, SaveSecuritySettingsRequestDto,
            SearchCredentialsRequestDto, UnlockVaultRequestDto, UpdateCredentialRequestDto,
        },
        security::secure_memory::SecretString,
    };
    use zeroize::Zeroizing;

    use super::{RECORD_PAYLOAD_VERSION, VaultManager, validate_credential_payload};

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

        let path =
            std::env::temp_dir().join(format!("vaultix-vault-test-{}-{id}", std::process::id()));

        std::fs::create_dir_all(&path)?;

        Ok(TestDirectory { path })
    }

    fn create_request() -> CreateVaultRequestDto {
        create_request_with_password("Correct horse battery staple 42!")
    }

    fn create_request_with_password(password: &str) -> CreateVaultRequestDto {
        CreateVaultRequestDto {
            master_password: SecretString::new(password.to_owned()),
            confirm_master_password: SecretString::new(password.to_owned()),
        }
    }

    #[test]
    fn backup_restore_replaces_database_only_after_authentication_and_locks_vault() -> Result<()> {
        let source_directory =
            create_test_directory().context("stage 1: create source directory")?;
        let source = VaultManager::initialize(source_directory.path.clone())
            .context("stage 2: initialize source database")?;
        source
            .create_vault(create_request())
            .context("stage 3: create source vault")?;
        source
            .create_credential(CreateCredentialRequestDto {
                payload: sample_credential("Source backup entry", "source-backup-secret"),
            })
            .context("stage 4: create source credential")?;

        let backup_password = "Distinct Vaultix backup phrase 2026!";
        let backup = source
            .create_backup(CreateVaultBackupRequestDto {
                backup_password: SecretString::new(backup_password.to_owned()),
            })
            .context("stage 5: create source backup")?;

        let target_directory =
            create_test_directory().context("stage 6: create target directory")?;
        let target = VaultManager::initialize(target_directory.path.clone())
            .context("stage 7: initialize target database")?;
        target
            .create_vault(create_request_with_password(
                "Another target master phrase 2026!",
            ))
            .context("stage 8: create target vault")?;
        target
            .create_credential(CreateCredentialRequestDto {
                payload: sample_credential("Target-only entry", "target-only-secret"),
            })
            .context("stage 9: create target credential")?;

        assert!(
            target
                .restore_backup(
                    SecretString::new("Wrong backup phrase 2026!".to_owned()),
                    Zeroizing::new(backup.clone()),
                )
                .is_err(),
            "wrong backup password must not restore the database"
        );
        assert_eq!(
            target
                .list_credentials(SearchCredentialsRequestDto {
                    query: String::new()
                })
                .context("stage 10: list target credentials after rejected restore")?
                .len(),
            1
        );

        let restored_status = target
            .restore_backup(
                SecretString::new(backup_password.to_owned()),
                Zeroizing::new(backup),
            )
            .context("stage 11: restore valid backup")?;
        assert!(restored_status.exists);
        assert!(!restored_status.unlocked);

        target
            .unlock_vault(UnlockVaultRequestDto {
                master_password: SecretString::new("Correct horse battery staple 42!".to_owned()),
            })
            .context("stage 12: unlock restored vault")?;
        let entries = target
            .list_credentials(SearchCredentialsRequestDto {
                query: String::new(),
            })
            .context("stage 13: list restored credentials")?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].payload.title, "Source backup entry");
        assert_eq!(entries[0].payload.password, "source-backup-secret");

        target
            .lock_vault()
            .context("stage 14: lock restored vault")?;
        Ok(())
    }

    #[test]
    fn security_settings_are_persisted_and_validated() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;

        let saved = manager.save_security_settings(SaveSecuritySettingsRequestDto {
            auto_lock_minutes: 10,
            lock_on_minimize: false,
            clipboard_clear_seconds: 60,
        })?;

        assert_eq!(saved.auto_lock_minutes, 10);
        assert!(!saved.lock_on_minimize);
        assert_eq!(saved.clipboard_clear_seconds, 60);

        let reopened = VaultManager::initialize(directory.path.clone())?;
        let loaded = reopened.get_security_settings()?;
        assert_eq!(loaded.auto_lock_minutes, 10);
        assert!(!loaded.lock_on_minimize);
        assert_eq!(loaded.clipboard_clear_seconds, 60);

        assert!(
            reopened
                .save_security_settings(SaveSecuritySettingsRequestDto {
                    auto_lock_minutes: 0,
                    lock_on_minimize: true,
                    clipboard_clear_seconds: 30,
                })
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn auto_lock_clears_master_key_after_configured_idle_period() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.save_security_settings(SaveSecuritySettingsRequestDto {
            auto_lock_minutes: 1,
            lock_on_minimize: true,
            clipboard_clear_seconds: 30,
        })?;
        manager.create_vault(create_request())?;

        {
            let mut session = manager.lock_session()?;
            session.last_activity = Some(Instant::now() - Duration::from_secs(61));
        }

        assert!(manager.lock_if_idle()?);
        assert!(!manager.read_runtime_status()?.unlocked);
        assert!(!manager.lock_if_idle()?);

        Ok(())
    }

    #[test]
    fn activity_does_not_revive_an_expired_session() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.save_security_settings(SaveSecuritySettingsRequestDto {
            auto_lock_minutes: 1,
            lock_on_minimize: true,
            clipboard_clear_seconds: 30,
        })?;
        manager.create_vault(create_request())?;

        {
            let mut session = manager.lock_session()?;
            session.last_activity = Some(Instant::now() - Duration::from_secs(61));
        }

        let status = manager.register_user_activity()?;
        assert!(!status.unlocked);

        Ok(())
    }

    #[test]
    fn missing_activity_timestamp_fails_closed() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        {
            let mut session = manager.lock_session()?;
            session.last_activity = None;
        }

        assert!(manager.lock_if_idle()?);
        assert!(!manager.read_runtime_status()?.unlocked);

        Ok(())
    }

    #[test]
    fn custom_categories_are_encrypted_unique_and_require_an_unlocked_vault() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;

        assert!(manager.list_categories().is_err());

        manager.create_vault(create_request())?;

        let category = manager.create_category(CreateCategoryRequestDto {
            name: "Finance".to_owned(),
        })?;
        assert_eq!(category.name, "Finance");
        assert_eq!(category.id.len(), 32);

        let stored = manager
            .repository
            .list_categories()?
            .into_iter()
            .find(|stored| stored.id == category.id)
            .expect("Encrypted category must exist");
        assert_ne!(stored.encrypted_payload.as_slice(), &b"Finance"[..]);

        let categories = manager.list_categories()?;
        assert_eq!(categories.len(), 1);
        assert_eq!(categories[0].name, "Finance");

        assert!(
            manager
                .create_category(CreateCategoryRequestDto {
                    name: "finance".to_owned(),
                })
                .is_err()
        );
        assert!(
            manager
                .create_category(CreateCategoryRequestDto {
                    name: "Личные".to_owned(),
                })
                .is_err()
        );

        manager.lock_vault()?;
        assert!(manager.list_categories().is_err());

        Ok(())
    }

    #[test]
    fn category_rename_and_delete_reassign_entries_without_losing_secrets() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let category = manager.create_category(CreateCategoryRequestDto {
            name: "Finance".to_owned(),
        })?;
        // Тестовая запись должна ссылаться на пользовательскую категорию,
        // которую переименовываем ниже; иначе проверяется перенос не той категории.
        let mut payload = sample_credential("Finance login", "finance-secret");
        payload.category = "Finance".to_owned();
        let created = manager.create_credential(CreateCredentialRequestDto { payload })?;

        let renamed = manager.rename_category(RenameCategoryRequestDto {
            id: category.id.clone(),
            name: "Private Finance".to_owned(),
        })?;
        assert_eq!(renamed.name, "Private Finance");

        let after_rename = manager.get_credential(CredentialIdRequestDto {
            id: created.id.clone(),
        })?;
        assert_eq!(after_rename.payload.category, "Private Finance");
        assert_eq!(after_rename.payload.password, "finance-secret");

        assert!(
            manager
                .delete_category(DeleteCategoryRequestDto {
                    id: category.id.clone(),
                    reassign_to: "Missing category".to_owned(),
                })
                .is_err()
        );
        assert_eq!(manager.list_categories()?.len(), 1);

        manager.delete_category(DeleteCategoryRequestDto {
            id: category.id,
            reassign_to: "личные".to_owned(),
        })?;

        let after_delete = manager.get_credential(CredentialIdRequestDto { id: created.id })?;
        assert_eq!(after_delete.payload.category, "Личные");
        assert_eq!(after_delete.payload.password, "finance-secret");
        assert!(manager.list_categories()?.is_empty());

        Ok(())
    }

    fn sample_credential(title: &str, password: &str) -> CredentialPayloadDto {
        CredentialPayloadDto {
            record_type: "login".to_owned(),
            title: title.to_owned(),
            username: "user@example.test".to_owned(),
            password: password.to_owned(),
            website: "https://example.test".to_owned(),
            notes: "private recovery note".to_owned(),
            category: "Личные".to_owned(),
            icon: "🌐".to_owned(),
            icon_url: String::new(),
            icon_color: "#f4f7fb".to_owned(),
            tags: Vec::new(),
            title_style: Default::default(),
            favorite: false,
        }
    }

    #[test]
    fn credential_style_defaults_preserve_legacy_records_and_validate_icon_colors() -> Result<()> {
        // Старые зашифрованные записи не содержат glow и iconColor — новые поля получают defaults.
        let legacy_payload = serde_json::json!({
            "recordType": "login",
            "title": "Legacy credential",
            "username": "legacy-user",
            "password": "legacy-secret",
            "website": "https://example.test",
            "notes": "",
            "category": "Личные",
            "icon": "🌐",
            "iconUrl": "",
            "tags": [],
            "titleStyle": {
                "bold": false,
                "italic": false,
                "underline": false,
                "color": "#f4f7fb",
                "background": "#1b2432"
            },
            "favorite": false
        });
        let decoded: CredentialPayloadDto = serde_json::from_value(legacy_payload)?;
        assert_eq!(decoded.icon_color, "#f4f7fb");
        assert!(!decoded.title_style.glow);

        // Цвет проверяется на Backend, чтобы в зашифрованный payload не попадал CSS.
        let mut invalid = sample_credential("Invalid color", "secret");
        invalid.icon_color = "red".to_owned();
        assert!(validate_credential_payload(&invalid).is_err());

        let mut valid = sample_credential("Valid color", "secret");
        valid.icon_color = "#12aBcF".to_owned();
        assert!(validate_credential_payload(&valid).is_ok());

        Ok(())
    }

    #[test]
    fn legacy_tags_are_imported_once_with_original_ids_and_styles() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let legacy_tag = crate::core::dto::CredentialTagDto {
            id: "00000000-0000-0000-0000-000000000001".to_owned(),
            name: "Imported Finance".to_owned(),
            text_color: "#ffffff".to_owned(),
            background_color: "#263b5b".to_owned(),
            border_color: "#4c78b8".to_owned(),
        };

        let mut first_payload = sample_credential("Legacy entry one", "legacy-secret-one");
        first_payload.tags = vec![legacy_tag.clone()];
        manager.create_credential(CreateCredentialRequestDto {
            payload: first_payload,
        })?;

        let mut second_payload = sample_credential("Legacy entry two", "legacy-secret-two");
        second_payload.tags = vec![legacy_tag.clone()];
        manager.create_credential(CreateCredentialRequestDto {
            payload: second_payload,
        })?;

        // Проверяем, что старые теги действительно переживают encrypt/decrypt записи.
        let persisted_records = manager.list_credentials(SearchCredentialsRequestDto {
            query: String::new(),
        })?;
        assert_eq!(persisted_records.len(), 2);
        assert!(
            persisted_records
                .iter()
                .all(|record| record.payload.tags.len() == 1),
            "Старые теги должны сохраниться в зашифрованных payload записей"
        );

        assert_eq!(manager.import_legacy_tag_catalog()?, 1);
        assert_eq!(manager.import_legacy_tag_catalog()?, 0);

        let catalog = manager.list_tag_catalog()?;
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog[0].id, legacy_tag.id);
        assert_eq!(catalog[0].name, legacy_tag.name);
        assert_eq!(catalog[0].text_color, legacy_tag.text_color);
        assert_eq!(catalog[0].background_color, legacy_tag.background_color);
        assert_eq!(catalog[0].border_color, legacy_tag.border_color);

        let encrypted = manager.repository.list_tags()?;
        assert_eq!(encrypted.len(), 1);
        assert!(
            !String::from_utf8_lossy(&encrypted[0].encrypted_payload).contains("Imported Finance")
        );

        manager.lock_vault()?;
        assert!(manager.import_legacy_tag_catalog().is_err());

        Ok(())
    }

    #[test]
    fn legacy_tag_import_rejects_conflicting_copies_without_partial_insert() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let first_tag = crate::core::dto::CredentialTagDto {
            id: "00000000-0000-0000-0000-000000000002".to_owned(),
            name: "Finance".to_owned(),
            text_color: "#ffffff".to_owned(),
            background_color: "#263b5b".to_owned(),
            border_color: "#4c78b8".to_owned(),
        };
        let mut first_payload = sample_credential("Legacy conflict one", "secret-one");
        first_payload.tags = vec![first_tag];
        manager.create_credential(CreateCredentialRequestDto {
            payload: first_payload,
        })?;

        let mut second_payload = sample_credential("Legacy conflict two", "secret-two");
        second_payload.tags = vec![crate::core::dto::CredentialTagDto {
            id: "00000000-0000-0000-0000-000000000002".to_owned(),
            name: "Different name".to_owned(),
            text_color: "#ffffff".to_owned(),
            background_color: "#263b5b".to_owned(),
            border_color: "#4c78b8".to_owned(),
        }];
        manager.create_credential(CreateCredentialRequestDto {
            payload: second_payload,
        })?;

        assert!(manager.import_legacy_tag_catalog().is_err());
        assert!(manager.list_tag_catalog()?.is_empty());

        Ok(())
    }

    #[test]
    fn legacy_credential_payload_defaults_tags_and_title_style() -> Result<()> {
        let legacy_payload = serde_json::json!({
            "recordType": "login",
            "title": "Old credential",
            "username": "legacy-user",
            "password": "legacy-secret",
            "website": "https://example.test",
            "notes": "",
            "category": "Личные",
            "icon": "🌐",
            "iconUrl": "",
            "favorite": false
        });
        let payload: CredentialPayloadDto = serde_json::from_value(legacy_payload)?;
        assert!(payload.tags.is_empty());
        assert!(!payload.title_style.bold);
        assert_eq!(payload.title_style.color, "#f4f7fb");
        Ok(())
    }

    #[test]
    fn credential_payload_rejects_unsafe_tag_colors() -> Result<()> {
        let mut payload = sample_credential("Tagged entry", "secret");
        payload.tags.push(crate::core::dto::CredentialTagDto {
            id: "00000000000000000000000000000003".to_owned(),
            name: "Finance".to_owned(),
            text_color: "#ffffff".to_owned(),
            background_color: "red;display:none".to_owned(),
            border_color: "#334455".to_owned(),
        });
        assert!(super::validate_credential_payload(&payload).is_err());
        Ok(())
    }

    #[test]
    fn browser_allowlist_is_encrypted_and_requires_an_unlocked_vault() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;
        let added = manager.add_browser_autofill_site(AddBrowserAutofillSiteRequestDto {
            origin: "https://EXAMPLE.test:443".to_owned(),
        })?;
        assert_eq!(added.origin, "https://example.test");
        assert_eq!(manager.list_browser_autofill_sites()?.len(), 1);
        assert!(
            manager
                .add_browser_autofill_site(AddBrowserAutofillSiteRequestDto {
                    origin: "https://example.test".to_owned(),
                })
                .is_err()
        );
        let stored = manager.repository.list_browser_sites()?;
        assert_eq!(stored.len(), 1);
        let raw_ciphertext = String::from_utf8_lossy(&stored[0].encrypted_payload);
        assert!(!raw_ciphertext.contains("example.test"));
        manager.remove_browser_autofill_site(BrowserAutofillSiteIdRequestDto {
            id: added.id,
        })?;
        assert!(manager.list_browser_autofill_sites()?.is_empty());
        manager.add_browser_autofill_site(AddBrowserAutofillSiteRequestDto {
            origin: "https://example.test".to_owned(),
        })?;
        manager.lock_vault()?;
        assert!(manager.list_browser_autofill_sites().is_err());
        assert!(
            manager
                .list_browser_autofill_candidates("https://example.test")
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn browser_allowlist_rejects_non_https_and_non_origin_values() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;
        for origin in [
            "http://example.test",
            "https://example.test/login",
            "https://user@example.test",
        ] {
            assert!(
                manager
                    .add_browser_autofill_site(AddBrowserAutofillSiteRequestDto {
                        origin: origin.to_owned(),
                    })
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn browser_autofill_candidates_match_exact_origin_and_exclude_non_login_records() -> Result<()>
    {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let mut matching = sample_credential("Example account", "browser-secret-value");
        matching.website = "https://example.test/login".to_owned();
        manager.create_credential(CreateCredentialRequestDto { payload: matching })?;

        let mut lookalike = sample_credential("Lookalike account", "lookalike-secret");
        lookalike.website = "https://example.test.attacker.invalid/login".to_owned();
        manager.create_credential(CreateCredentialRequestDto { payload: lookalike })?;

        let mut note = sample_credential("Private note", "note-secret");
        note.record_type = "secure_note".to_owned();
        note.website = "https://example.test".to_owned();
        manager.create_credential(CreateCredentialRequestDto { payload: note })?;

        assert!(manager.list_browser_autofill_candidates("https://example.test").is_err());
        manager.add_browser_autofill_site(AddBrowserAutofillSiteRequestDto {
            origin: "https://example.test".to_owned(),
        })?;
        let candidates = manager.list_browser_autofill_candidates("https://example.test")?;
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].title, "Example account");
        assert_eq!(candidates[0].website, "https://example.test/login");

        let serialized = serde_json::to_string(&candidates)?;
        assert!(!serialized.contains("browser-secret-value"));
        assert!(!serialized.contains("lookalike-secret"));
        assert!(!serialized.contains("private recovery note"));

        manager.lock_vault()?;
        assert!(
            manager
                .list_browser_autofill_candidates("https://example.test")
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn browser_autofill_candidates_reject_invalid_origins() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        assert!(
            manager
                .list_browser_autofill_candidates("https://example.test.attacker.invalid/path")
                .is_err()
        );
        assert!(
            manager
                .list_browser_autofill_candidates("http://example.test")
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn credential_summaries_never_serialize_secret_fields() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;
        manager.create_credential(CreateCredentialRequestDto {
            payload: sample_credential("Widget safe summary", "summary-secret-value"),
        })?;

        let summaries = manager.list_credential_summaries(SearchCredentialsRequestDto {
            query: "Widget safe".to_owned(),
        })?;
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].title, "Widget safe summary");

        let serialized = serde_json::to_value(&summaries[0])?;
        assert!(serialized.get("password").is_none());
        assert!(serialized.get("notes").is_none());
        assert!(!serialized.to_string().contains("summary-secret-value"));
        assert!(!serialized.to_string().contains("private recovery note"));

        manager.lock_vault()?;
        assert!(
            manager
                .list_credential_summaries(SearchCredentialsRequestDto {
                    query: String::new(),
                })
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn credential_crud_encrypts_payload_and_searches_only_decrypted_fields() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let created = manager.create_credential(CreateCredentialRequestDto {
            payload: sample_credential("Private account title", "private-secret-value"),
        })?;

        assert_eq!(created.payload.title, "Private account title");
        assert_eq!(created.payload.password, "private-secret-value");
        assert_eq!(created.id.len(), 32);

        let stored = manager
            .repository
            .get_entry(&created.id)?
            .expect("Inserted credential must exist");
        let ciphertext = String::from_utf8_lossy(&stored.encrypted_payload);
        let wrapped_dek = String::from_utf8_lossy(&stored.wrapped_dek);

        assert!(!ciphertext.contains("Private account title"));
        assert!(!ciphertext.contains("private-secret-value"));
        assert!(!wrapped_dek.contains("private-secret-value"));
        assert_eq!(stored.payload_version, RECORD_PAYLOAD_VERSION);

        let search = manager.list_credentials(SearchCredentialsRequestDto {
            query: "private account".to_owned(),
        })?;
        assert_eq!(search.len(), 1);
        assert_eq!(search[0].id, created.id);

        // Пароли намеренно не участвуют в поиске и не становятся поисковым индексом.
        let password_search = manager.list_credentials(SearchCredentialsRequestDto {
            query: "private-secret-value".to_owned(),
        })?;
        assert!(password_search.is_empty());

        let mut updated_payload = sample_credential("Renamed account", "rotated-password");
        updated_payload.favorite = true;
        let updated = manager.update_credential(UpdateCredentialRequestDto {
            id: created.id.clone(),
            payload: updated_payload,
        })?;

        assert_eq!(updated.payload.title, "Renamed account");
        assert_eq!(updated.payload.password, "rotated-password");
        assert!(updated.payload.favorite);

        let loaded = manager.get_credential(CredentialIdRequestDto {
            id: created.id.clone(),
        })?;
        assert_eq!(loaded.payload.password, "rotated-password");

        manager.delete_credential(CredentialIdRequestDto { id: created.id })?;
        assert!(
            manager
                .list_credentials(SearchCredentialsRequestDto {
                    query: String::new(),
                })?
                .is_empty()
        );

        manager.lock_vault()?;
        assert!(
            manager
                .list_credentials(SearchCredentialsRequestDto {
                    query: String::new(),
                })
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn credential_decryption_rejects_ciphertext_and_aad_tampering() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let created = manager.create_credential(CreateCredentialRequestDto {
            payload: sample_credential("Tamper test", "never-log-this-secret"),
        })?;

        let mut corrupted = manager
            .repository
            .get_entry(&created.id)?
            .expect("Inserted credential must exist");
        corrupted.encrypted_payload[0] ^= 1;
        manager.repository.update_entry(&corrupted)?;

        assert!(
            manager
                .get_credential(CredentialIdRequestDto {
                    id: created.id.clone(),
                })
                .is_err()
        );

        let aad_record = manager.create_credential(CreateCredentialRequestDto {
            payload: sample_credential("AAD test", "aad-secret"),
        })?;
        let mut aad_tampered = manager
            .repository
            .get_entry(&aad_record.id)?
            .expect("AAD test credential must exist");
        aad_tampered.record_type = "secure_note".to_owned();
        manager.repository.update_entry(&aad_tampered)?;

        assert!(
            manager
                .get_credential(CredentialIdRequestDto { id: aad_record.id })
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn concurrent_credential_writes_keep_all_records() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;

        let mut workers = Vec::new();
        for index in 0..8 {
            let worker_manager = manager.clone();
            workers.push(std::thread::spawn(move || {
                worker_manager.create_credential(CreateCredentialRequestDto {
                    payload: sample_credential(
                        &format!("Concurrent record {index}"),
                        &format!("concurrent-secret-{index}"),
                    ),
                })
            }));
        }

        for worker in workers {
            worker
                .join()
                .map_err(|_| anyhow::anyhow!("Поток теста завершился аварийно"))??;
        }

        let records = manager.list_credentials(SearchCredentialsRequestDto {
            query: String::new(),
        })?;
        assert_eq!(records.len(), 8);

        Ok(())
    }

    #[test]
    fn corrupted_database_is_rejected_during_initialization() -> Result<()> {
        let directory = create_test_directory()?;
        let manager = VaultManager::initialize(directory.path.clone())?;
        manager.create_vault(create_request())?;
        drop(manager);

        std::fs::write(
            directory.path.join("vaultix.sqlite3"),
            b"not a sqlite database",
        )?;

        assert!(VaultManager::initialize(directory.path.clone()).is_err());
        Ok(())
    }

    #[test]
    fn vault_can_be_created_unlocked_locked_and_reopened() -> Result<()> {
        let directory = create_test_directory()?;

        let manager = VaultManager::initialize(directory.path.clone())?;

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
        let wrong_password_manager = VaultManager::initialize(directory.path.clone())?;

        let wrong_password = UnlockVaultRequestDto {
            master_password: SecretString::new("incorrect password 123".to_owned()),
        };

        assert!(wrong_password_manager.unlock_vault(wrong_password).is_err());

        assert!(!wrong_password_manager.read_runtime_status()?.unlocked);

        // Проверяем восстановление доступа после повторной инициализации Manager.
        let reopened_manager = VaultManager::initialize(directory.path.clone())?;

        let correct_password = UnlockVaultRequestDto {
            master_password: SecretString::new("Correct horse battery staple 42!".to_owned()),
        };

        let unlocked = reopened_manager.unlock_vault(correct_password)?;

        assert!(unlocked.exists);
        assert!(unlocked.unlocked);

        let locked_again = reopened_manager.lock_vault()?;

        assert!(!locked_again.unlocked);

        Ok(())
    }

    #[test]
    fn vault_creation_rejects_mismatched_passwords() -> Result<()> {
        let directory = create_test_directory()?;

        // Клонируем путь: TestDirectory владеет им до Drop и удаляет временную БД.
        let manager = VaultManager::initialize(directory.path.clone())?;

        let request = CreateVaultRequestDto {
            master_password: SecretString::new("Correct horse battery staple".to_owned()),
            confirm_master_password: SecretString::new("Different password".to_owned()),
        };

        assert!(manager.create_vault(request).is_err());

        assert!(!manager.read_runtime_status()?.exists);

        Ok(())
    }
}
