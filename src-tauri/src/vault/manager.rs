use std::path::PathBuf;

use anyhow::Result;

use crate::core::dto::VaultRuntimeStatusDto;

use super::repository::VaultRepository;

#[derive(Debug, Clone)]
pub struct VaultManager {
    repository: VaultRepository,
}

impl VaultManager {
    // Репозиторий владеет путём к БД; отдельные команды открывают короткоживущие соединения.
    pub fn initialize(app_data_dir: PathBuf) -> Result<Self> {
        let repository = VaultRepository::initialize(app_data_dir)?;
        Ok(Self { repository })
    }

    // Не выдаём готовность vault за готовность SQLite: это разные состояния.
    pub fn read_runtime_status(&self) -> Result<VaultRuntimeStatusDto> {
        let state = self.repository.read_state()?;

        Ok(VaultRuntimeStatusDto {
            exists: state.vault_exists,
            unlocked: false,
            storage_ready: state.database_ready,
        })
    }
}
