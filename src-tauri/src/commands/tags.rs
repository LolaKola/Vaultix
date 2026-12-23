use anyhow::Result;

use crate::{
    core::dto::{DeleteTagRequestDto, RenameTagRequestDto},
    vault::manager::VaultManager,
};

/// Выполняем шифрование вне async executor Tauri.
async fn run_blocking<T, F>(operation: F, action: &'static str) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    let result = tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| format!("Не удалось выполнить операцию «{action}»: {error}"))?;
    result.map_err(|error| format!("Не удалось {action}: {error:#}"))
}

/// Переименовываем тег во всех связанных записях.
#[tauri::command]
pub async fn rename_tag(
    manager: tauri::State<'_, VaultManager>,
    request: RenameTagRequestDto,
) -> Result<usize, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.rename_tag(request), "переименовать тег").await
}

/// Удаляем тег из всех связанных записей.
#[tauri::command]
pub async fn delete_tag(
    manager: tauri::State<'_, VaultManager>,
    request: DeleteTagRequestDto,
) -> Result<usize, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.delete_tag(request), "удалить тег").await
}
