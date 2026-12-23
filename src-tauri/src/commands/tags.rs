use anyhow::Result;

use crate::{
    core::dto::{
        CreateTagCatalogRequestDto, DeleteTagRequestDto, RenameTagRequestDto, TagCatalogDto,
        TagCatalogIdRequestDto, UpdateTagCatalogRequestDto,
    },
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

/// Возвращаем каталог тегов текущего разблокированного Vault.
#[tauri::command]
pub async fn list_tag_catalog(
    manager: tauri::State<'_, VaultManager>,
) -> Result<Vec<TagCatalogDto>, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.list_tag_catalog(), "получить каталог тегов").await
}

/// Импортируем старые теги из зашифрованных записей без потери ID и оформления.
#[tauri::command]
pub async fn import_legacy_tag_catalog(
    manager: tauri::State<'_, VaultManager>,
) -> Result<usize, String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.import_legacy_tag_catalog(),
        "импортировать старые теги",
    )
    .await
}

/// Создаём тег без привязки к записи.
#[tauri::command]
pub async fn create_tag_catalog(
    manager: tauri::State<'_, VaultManager>,
    request: CreateTagCatalogRequestDto,
) -> Result<TagCatalogDto, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.create_tag_catalog(request), "создать тег").await
}

/// Обновляем название и палитру тега с синхронизацией связанных записей.
#[tauri::command]
pub async fn update_tag_catalog(
    manager: tauri::State<'_, VaultManager>,
    request: UpdateTagCatalogRequestDto,
) -> Result<TagCatalogDto, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.update_tag_catalog(request), "обновить тег").await
}

/// Удаляем тег из каталога и связанных записей.
#[tauri::command]
pub async fn delete_tag_catalog(
    manager: tauri::State<'_, VaultManager>,
    request: TagCatalogIdRequestDto,
) -> Result<usize, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.delete_tag_catalog(request), "удалить тег").await
}
