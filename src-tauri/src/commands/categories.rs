use anyhow::Result;

use crate::{
    core::dto::{CategoryDto, CreateCategoryRequestDto},
    vault::manager::VaultManager,
};

/// Категории шифруются и расшифровываются в Rust вне async executor Tauri.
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

/// Возвращаем имена пользовательских категорий только для активной сессии.
#[tauri::command]
pub async fn list_categories(
    manager: tauri::State<'_, VaultManager>,
) -> Result<Vec<CategoryDto>, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.list_categories(), "получить категории").await
}

/// Создаём категорию и сразу шифруем её имя Master Key.
#[tauri::command]
pub async fn create_category(
    manager: tauri::State<'_, VaultManager>,
    request: CreateCategoryRequestDto,
) -> Result<CategoryDto, String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.create_category(request),
        "создать категорию",
    )
    .await
}
