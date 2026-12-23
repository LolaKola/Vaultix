//! Формат дополнительного шифрования резервных копий Vaultix (.vxb).
//! Расшифрованный SQLite snapshot не записывается во временный файл.

use anyhow::{Result, ensure};
use zeroize::Zeroizing;

use crate::security::{
    crypto,
    key_derivation::{self, SALT_LENGTH},
};

const MAGIC: &[u8; 8] = b"VLTIXBK1";
const FORMAT_VERSION: u16 = 1;
const HEADER_LENGTH: usize = MAGIC.len() + 2 + SALT_LENGTH;

/// Максимальный размер SQLite snapshot — 64 MiB.
pub(crate) const MAX_BACKUP_DATABASE_SIZE: usize = 64 * 1024 * 1024;

/// Header + nonce + authentication tag поверх SQLite snapshot.
pub(crate) const MAX_BACKUP_FILE_SIZE: usize =
    MAX_BACKUP_DATABASE_SIZE + HEADER_LENGTH + crypto::NONCE_LENGTH + crypto::AUTH_TAG_LENGTH;

/// Проверяем пароль до запуска ресурсоёмкого Argon2id.
fn validate_backup_password(password: &str) -> Result<()> {
    ensure!(
        password.chars().count() >= 12,
        "Пароль резервной копии должен содержать не менее 12 символов"
    );
    ensure!(
        password.len() <= 1024,
        "Пароль резервной копии слишком длинный"
    );
    Ok(())
}

/// Шифруем SQLite snapshot отдельным паролем, не связанным с мастер-паролем Vault.
pub(crate) fn encrypt_backup(password: &str, snapshot: &[u8]) -> Result<Vec<u8>> {
    validate_backup_password(password)?;
    ensure!(
        !snapshot.is_empty() && snapshot.len() <= MAX_BACKUP_DATABASE_SIZE,
        "Размер SQLite snapshot превышает лимит резервной копии"
    );

    let mut salt = [0_u8; SALT_LENGTH];
    getrandom::fill(&mut salt)
        .map_err(|error| anyhow::anyhow!("Не удалось создать соль резервной копии: {error}"))?;

    let key = key_derivation::derive_key(password, &salt)?;

    // Header входит в AAD: версию и соль нельзя незаметно изменить.
    let mut output = Vec::with_capacity(
        snapshot.len() + HEADER_LENGTH + crypto::NONCE_LENGTH + crypto::AUTH_TAG_LENGTH,
    );
    output.extend_from_slice(MAGIC);
    output.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    output.extend_from_slice(&salt);

    let encrypted = crypto::encrypt(&key, snapshot, &output)?;
    output.extend_from_slice(&encrypted);

    ensure!(
        output.len() <= MAX_BACKUP_FILE_SIZE,
        "Размер зашифрованной резервной копии превышает допустимый лимит"
    );

    Ok(output)
}

/// Расшифровываем backup только в очищаемую память и проверяем AEAD до передачи SQLite.
pub(crate) fn decrypt_backup(password: &str, backup: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    validate_backup_password(password)?;
    ensure!(
        backup.len() >= HEADER_LENGTH + crypto::NONCE_LENGTH + crypto::AUTH_TAG_LENGTH,
        "Файл резервной копии обрезан или имеет неверный формат"
    );
    ensure!(
        backup.len() <= MAX_BACKUP_FILE_SIZE,
        "Файл резервной копии превышает допустимый размер"
    );
    ensure!(
        &backup[..MAGIC.len()] == MAGIC,
        "Файл не является резервной копией Vaultix"
    );

    let version_offset = MAGIC.len();
    let version = u16::from_le_bytes([backup[version_offset], backup[version_offset + 1]]);
    ensure!(
        version == FORMAT_VERSION,
        "Версия резервной копии Vaultix не поддерживается"
    );

    let salt = &backup[MAGIC.len() + 2..HEADER_LENGTH];
    let header = &backup[..HEADER_LENGTH];
    let key = key_derivation::derive_key(password, salt)?;

    crypto::decrypt(&key, &backup[HEADER_LENGTH..], header)
}

#[cfg(test)]
mod tests {
    use super::{MAX_BACKUP_FILE_SIZE, decrypt_backup, encrypt_backup};

    #[test]
    fn backup_roundtrip_wrong_password_and_tamper_are_handled() {
        let password = "Distinct backup phrase 2026!";
        let snapshot = b"encrypted sqlite snapshot payload";

        let backup = encrypt_backup(password, snapshot).expect("backup encryption must succeed");
        assert!(backup.len() <= MAX_BACKUP_FILE_SIZE);

        let restored = decrypt_backup(password, &backup).expect("backup decryption must succeed");
        assert_eq!(restored.as_slice(), snapshot);

        assert!(
            decrypt_backup("Wrong backup phrase 2026!", &backup).is_err(),
            "wrong backup password must not decrypt a snapshot"
        );

        let mut tampered = backup;
        let last_byte = tampered.len() - 1;
        tampered[last_byte] ^= 0x40;
        assert!(
            decrypt_backup(password, &tampered).is_err(),
            "modified backup must fail AEAD authentication"
        );
    }

    #[test]
    fn backup_password_and_size_are_validated_before_kdf() {
        assert!(encrypt_backup("short", b"snapshot").is_err());
        assert!(encrypt_backup("valid backup passphrase", &[]).is_err());
    }
}
