use anyhow::{Context, Result, ensure};
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::Zeroizing;

/// Память Argon2id: 46 MiB.
const MEMORY_COST_KIB: u32 = 47_104;

/// Количество проходов алгоритма.
const ITERATIONS: u32 = 1;

/// Степень параллелизма.
const PARALLELISM: u32 = 1;

/// Длина результирующего ключа.
pub(crate) const DERIVED_KEY_LENGTH: usize = 32;

/// Длина соли Argon2id.
pub(crate) const SALT_LENGTH: usize = 16;

/// Максимальный размер мастер-пароля в UTF-8.
const MAX_PASSWORD_BYTES: usize = 1024;

/// Проверяем мастер-пароль при создании нового Vault.
pub(crate) fn validate_new_password(password: &str) -> Result<()> {
    ensure!(
        password.len() <= MAX_PASSWORD_BYTES,
        "Мастер-пароль слишком длинный"
    );

    ensure!(
        password.chars().count() >= 12,
        "Мастер-пароль должен содержать не менее 12 символов"
    );

    Ok(())
}

/// Получаем 256-битный ключ из мастер-пароля и уникальной соли.
pub(crate) fn derive_key(
    password: &str,
    salt: &[u8],
) -> Result<Zeroizing<[u8; DERIVED_KEY_LENGTH]>> {
    ensure!(
        !password.is_empty(),
        "Мастер-пароль не может быть пустым"
    );

    ensure!(
        password.len() <= MAX_PASSWORD_BYTES,
        "Мастер-пароль слишком длинный"
    );

    ensure!(
        salt.len() == SALT_LENGTH,
        "Некорректная длина соли Argon2id"
    );

    // Фиксируем параметры KDF, чтобы значения из SQLite
    // не могли произвольно увеличить расход памяти или CPU.
    let params = Params::new(
        MEMORY_COST_KIB,
        ITERATIONS,
        PARALLELISM,
        Some(DERIVED_KEY_LENGTH),
    )
    .map_err(|error| {
        anyhow::anyhow!("Не удалось настроить параметры Argon2id: {error}")
    })?;

    let argon2 = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        params,
    );

    // Результат хранится в Zeroizing и очищается при уничтожении.
    let mut derived_key = Zeroizing::new([0_u8; DERIVED_KEY_LENGTH]);

    argon2
        .hash_password_into(
            password.as_bytes(),
            salt,
            &mut *derived_key,
        )
        .map_err(|error| {
            anyhow::anyhow!("Ошибка получения ключа Argon2id: {error}")
        })?;

    Ok(derived_key)
}

#[cfg(test)]
mod tests {
    use super::{
        DERIVED_KEY_LENGTH,
        SALT_LENGTH,
        validate_new_password,
    };

    #[test]
    fn new_master_password_requires_twelve_characters() {
        assert!(validate_new_password("short-pass").is_err());
        assert!(validate_new_password("long-enough-password").is_ok());
    }

    #[test]
    fn new_master_password_rejects_oversized_input() {
        let password = "a".repeat(1025);

        assert!(validate_new_password(&password).is_err());
    }

    #[test]
    fn key_configuration_has_expected_sizes() {
        assert_eq!(DERIVED_KEY_LENGTH, 32);
        assert_eq!(SALT_LENGTH, 16);
    }
}