use anyhow::Result;
use tauri::Emitter;

use crate::{
    core::dto::{CreateVaultRequestDto, UnlockVaultRequestDto, VaultRuntimeStatusDto},
    services::clipboard::ClipboardProtection,
    vault::manager::VaultManager,
};

/// Переносим SQLite и Argon2id за пределы async executor Tauri.
async fn run_blocking<F>(
    operation: F,
    action: &'static str,
) -> Result<VaultRuntimeStatusDto, String>
where
    F: FnOnce() -> Result<VaultRuntimeStatusDto> + Send + 'static,
{
    let result = tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| format!("Не удалось выполнить операцию «{action}»: {error}"))?;

    result.map_err(|error| format!("Не удалось {action}: {error:#}"))
}

/// Создаём Vault и открываем его в текущей сессии.
#[tauri::command]
pub async fn create_vault(
    manager: tauri::State<'_, VaultManager>,
    request: CreateVaultRequestDto,
) -> Result<VaultRuntimeStatusDto, String> {
    let manager = manager.inner().clone();

    run_blocking(move || manager.create_vault(request), "создать хранилище").await
}

/// Проверяем мастер-пароль и открываем существующий Vault.
#[tauri::command]
pub async fn unlock_vault(
    manager: tauri::State<'_, VaultManager>,
    request: UnlockVaultRequestDto,
) -> Result<VaultRuntimeStatusDto, String> {
    let manager = manager.inner().clone();

    run_blocking(
        move || manager.unlock_vault(request),
        "разблокировать хранилище",
    )
    .await
}

/// Закрываем Vault и удаляем Master Key из активной сессии.
#[tauri::command]
pub async fn lock_vault(
    manager: tauri::State<'_, VaultManager>,
    clipboard: tauri::State<'_, ClipboardProtection>,
    app: tauri::AppHandle,
) -> Result<VaultRuntimeStatusDto, String> {
    let manager = manager.inner().clone();
    let clipboard = clipboard.inner().clone();

    run_blocking(
        move || {
            let status = manager.lock_vault()?;
            // Даже если очистка clipboard завершится ошибкой, сам Vault останется заблокированным.
            let _ = clipboard.clear_sensitive_clipboard();
            let _ = clipboard.clear_generated_password();
            let _ = app.emit("vaultix://vault-locked", ());
            Ok(status)
        },
        "заблокировать хранилище",
    )
    .await
}
