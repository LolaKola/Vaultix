use anyhow::Result;

use crate::{
    core::dto::{
        CreateCredentialRequestDto, CredentialIdRequestDto, CredentialRecordDto,
        CredentialSummaryDto, SearchCredentialsRequestDto, UpdateCredentialRequestDto,
    },
    vault::manager::VaultManager,
};

/// SQLite и шифрование выполняются вне async executor Tauri.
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

/// Создаём зашифрованную запись.
#[tauri::command]
pub async fn create_credential(
    manager: tauri::State<'_, VaultManager>,
    request: CreateCredentialRequestDto,
) -> Result<CredentialRecordDto, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.create_credential(request), "создать запись").await
}

/// Возвращаем записи, расшифровывая их только в разблокированной сессии.
#[tauri::command]
pub async fn list_credentials(
    manager: tauri::State<'_, VaultManager>,
    request: SearchCredentialsRequestDto,
) -> Result<Vec<CredentialRecordDto>, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.list_credentials(request), "получить записи").await
}

/// Возвращаем безопасный список метаданных без паролей и заметок.
#[tauri::command]
pub async fn list_credential_summaries(
    manager: tauri::State<'_, VaultManager>,
    request: SearchCredentialsRequestDto,
) -> Result<Vec<CredentialSummaryDto>, String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.list_credential_summaries(request),
        "получить метаданные записей",
    )
    .await
}

/// Получаем одну запись по ID.
#[tauri::command]
pub async fn get_credential(
    manager: tauri::State<'_, VaultManager>,
    request: CredentialIdRequestDto,
) -> Result<CredentialRecordDto, String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.get_credential(request), "получить запись").await
}

/// Обновляем запись с повторным созданием DEK и ciphertext.
#[tauri::command]
pub async fn update_credential(
    manager: tauri::State<'_, VaultManager>,
    request: UpdateCredentialRequestDto,
) -> Result<CredentialRecordDto, String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.update_credential(request),
        "обновить запись",
    )
    .await
}

/// Удаляем запись транзакционно.
#[tauri::command]
pub async fn delete_credential(
    manager: tauri::State<'_, VaultManager>,
    request: CredentialIdRequestDto,
) -> Result<(), String> {
    let manager = manager.inner().clone();
    run_blocking(move || manager.delete_credential(request), "удалить запись").await
}
