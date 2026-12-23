use anyhow::Result;

use crate::core::dto::VaultRuntimeStatusDto;

// Пока база не реализована, Backend честно сообщает, что хранилище отсутствует.
fn read_vault_status() -> Result<VaultRuntimeStatusDto> {
    Ok(VaultRuntimeStatusDto {
        exists: false,
        unlocked: false,
        storage_ready: false,
    })
}

#[tauri::command]
pub async fn get_vault_status() -> Result<VaultRuntimeStatusDto, String> {
    read_vault_status().map_err(|error| format!("Не удалось получить состояние хранилища: {error:#}"))
}
