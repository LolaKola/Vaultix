use anyhow::Result;

use crate::services::clipboard::ClipboardProtection;

/// Очищаем буфер только если он всё ещё содержит значение, помещённое туда Vaultix.
#[tauri::command]
pub async fn clear_sensitive_clipboard(
    clipboard: tauri::State<'_, ClipboardProtection>,
) -> Result<bool, String> {
    let clipboard = clipboard.inner().clone();

    tauri::async_runtime::spawn_blocking(move || clipboard.clear_sensitive_clipboard())
        .await
        .map_err(|error| format!("Не удалось очистить буфер обмена: {error}"))?
        .map_err(|error| format!("Не удалось очистить буфер обмена: {error:#}"))
}
