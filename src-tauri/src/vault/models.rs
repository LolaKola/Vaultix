// Внутренняя модель состояния SQLite. Не содержит пользовательские данные и секреты.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct VaultStorageState {
    pub(super) database_ready: bool,
    pub(super) vault_exists: bool,
}
