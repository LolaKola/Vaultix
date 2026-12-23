use anyhow::Result;
use tauri::Emitter;

use crate::{
    core::dto::{SaveSecuritySettingsRequestDto, SecuritySettingsDto, VaultRuntimeStatusDto},
    services::clipboard::ClipboardProtection,
    vault::manager::VaultManager,
};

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

/// Загружаем реальные настройки безопасности из SQLite.
#[tauri::command]
pub async fn get_security_settings(
    manager: tauri::State<'_, VaultManager>,
) -> Result<SecuritySettingsDto, String> {
    let manager = manager.inner().clone();

    run_blocking(
        move || manager.get_security_settings(),
        "прочитать настройки безопасности",
    )
    .await
}

/// Сохраняем настройки авто-блокировки и срока очистки буфера.
#[tauri::command]
pub async fn save_security_settings(
    manager: tauri::State<'_, VaultManager>,
    request: SaveSecuritySettingsRequestDto,
) -> Result<SecuritySettingsDto, String> {
    let manager = manager.inner().clone();

    run_blocking(
        move || manager.save_security_settings(request),
        "сохранить настройки безопасности",
    )
    .await
}

/// Сообщаем Rust Backend о действиях пользователя и обрабатываем истёкшую сессию.
#[tauri::command]
pub async fn record_user_activity(
    manager: tauri::State<'_, VaultManager>,
    clipboard: tauri::State<'_, ClipboardProtection>,
    app: tauri::AppHandle,
) -> Result<VaultRuntimeStatusDto, String> {
    let manager = manager.inner().clone();
    let clipboard = clipboard.inner().clone();

    run_blocking(
        move || {
            let status = manager.register_user_activity()?;

            if !status.unlocked {
                // Heartbeat мог первым обнаружить просроченную сессию вместо фонового монитора.
                let _ = clipboard.clear_sensitive_clipboard();
                let _ = clipboard.clear_generated_password();
                let _ = app.emit("vaultix://vault-locked", ());
            }

            Ok(status)
        },
        "обновить активность сессии",
    )
    .await
}

/// Сверяем deadline и очищаем временные секреты при автоматической блокировке.
#[tauri::command]
pub async fn enforce_idle_lock(
    manager: tauri::State<'_, VaultManager>,
    clipboard: tauri::State<'_, ClipboardProtection>,
    app: tauri::AppHandle,
) -> Result<VaultRuntimeStatusDto, String> {
    let manager = manager.inner().clone();
    let clipboard = clipboard.inner().clone();

    run_blocking(
        move || {
            let expired = manager.lock_if_idle()?;

            if expired {
                let _ = clipboard.clear_sensitive_clipboard();
                let _ = clipboard.clear_generated_password();
                let _ = app.emit("vaultix://vault-locked", ());
            }

            manager.read_runtime_status()
        },
        "проверить автоматическую блокировку",
    )
    .await
}
