use crate::core::dto::VaultRuntimeStatusDto;
use crate::vault::manager::VaultManager;

// SQLite выполняет синхронный ввод-вывод, поэтому выносим его из async executor Tauri.
#[tauri::command]
pub async fn get_vault_status(
    manager: tauri::State<'_, VaultManager>,
) -> Result<VaultRuntimeStatusDto, String> {
    let manager = manager.inner().clone();

    let result = tauri::async_runtime::spawn_blocking(move || manager.read_runtime_status())
        .await
        .map_err(|error| {
            format!("Не удалось выполнить запрос состояния хранилища: {error}")
        })?;

    result.map_err(|error| {
        format!("Не удалось получить состояние хранилища: {error:#}")
    })
}
