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
