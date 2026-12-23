// Внутренняя модель состояния SQLite.
// Не содержит пользовательские данные и секреты.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct VaultStorageState {
    pub(super) database_ready: bool,
    pub(super) vault_exists: bool,
}

/// Криптографические метаданные Vault.
/// Здесь хранятся только соль, параметры KDF и зашифрованные ключевые данные.
#[derive(Debug, Clone)]
pub(super) struct VaultMetadata {
    pub(super) format_version: i64,
    pub(super) kdf_salt: Vec<u8>,
    pub(super) kdf_parameters: Vec<u8>,
    pub(super) wrapped_master_key: Vec<u8>,
    pub(super) key_check: Vec<u8>,
    pub(super) created_at: i64,
    pub(super) updated_at: i64,
}

/// Зашифрованная строка БД. Открытые поля записи сюда не попадают.
#[derive(Debug, Clone)]
pub(super) struct EncryptedCredential {
    pub(super) id: String,
    pub(super) record_type: String,
    pub(super) wrapped_dek: Vec<u8>,
    pub(super) encrypted_payload: Vec<u8>,
    pub(super) payload_version: i64,
    pub(super) created_at: i64,
    pub(super) updated_at: i64,
}

/// Зашифрованная пользовательская категория. Имя не хранится в открытом виде.
#[derive(Debug, Clone)]
pub(super) struct EncryptedCategory {
    pub(super) id: String,
    pub(super) encrypted_payload: Vec<u8>,
    pub(super) payload_version: i64,
    pub(super) created_at: i64,
    pub(super) updated_at: i64,
}

/// Зашифрованная запись независимого каталога тегов.
#[derive(Debug, Clone)]
pub(super) struct EncryptedTag {
    pub(super) id: String,
    pub(super) encrypted_payload: Vec<u8>,
    pub(super) payload_version: i64,
    pub(super) created_at: i64,
    pub(super) updated_at: i64,
}

/// Настройки авто-блокировки и очистки буфера. В SQLite не содержится секретов.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SecuritySettings {
    pub(super) auto_lock_minutes: u16,
    pub(super) lock_on_minimize: bool,
    pub(super) clipboard_clear_seconds: u16,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            auto_lock_minutes: 5,
            lock_on_minimize: true,
            clipboard_clear_seconds: 30,
        }
    }
}

/// Зашифрованное разрешение Browser Autofill; origin не хранится в открытом виде.
#[derive(Debug, Clone)]
pub(super) struct EncryptedBrowserSite {
    pub(super) id: String,
    pub(super) encrypted_payload: Vec<u8>,
    pub(super) payload_version: i64,
    pub(super) created_at: i64,
    pub(super) updated_at: i64,
}
