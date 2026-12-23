use anyhow::Result;

use crate::{
    core::dto::{ClipboardCopyResultDto, CopySensitiveTextRequestDto},
    services::clipboard::ClipboardProtection,
    vault::manager::VaultManager,
};

/// Копируем секрет из разблокированной сессии Vault.
#[tauri::command]
pub async fn copy_sensitive_text(
    manager: tauri::State<'_, VaultManager>,
    clipboard: tauri::State<'_, ClipboardProtection>,
    window: tauri::WebviewWindow,
    request: CopySensitiveTextRequestDto,
) -> Result<ClipboardCopyResultDto, String> {
    let manager = manager.inner().clone();
    let clipboard = clipboard.inner().clone();

    #[cfg(target_os = "windows")]
    let owner_window = window
        .hwnd()
        .map_err(|error| format!("Не удалось получить HWND окна Vaultix: {error}"))?
        .0 as isize;

    #[cfg(not(target_os = "windows"))]
    let owner_window = {
        let _ = window;
        0_isize
    };

    let result = tauri::async_runtime::spawn_blocking(move || -> Result<ClipboardCopyResultDto> {
        manager.ensure_unlocked()?;
        let settings = manager.get_security_settings()?;
        let clear_after_seconds = settings.clipboard_clear_seconds;

        clipboard.copy_sensitive_text(&request.text, clear_after_seconds, owner_window)?;

        Ok(ClipboardCopyResultDto {
            clear_after_seconds,
            ownership_guarded: cfg!(target_os = "windows"),
        })
    })
    .await
    .map_err(|error| format!("Не удалось выполнить копирование: {error}"))?;

    result.map_err(|error| format!("Не удалось скопировать секрет: {error:#}"))
}

/// Копируем только что сгенерированный пароль: генерация и копирование разрешены даже при заблокированном Vault.
#[tauri::command]
pub async fn copy_generated_password(
    manager: tauri::State<'_, VaultManager>,
    clipboard: tauri::State<'_, ClipboardProtection>,
    window: tauri::WebviewWindow,
    request: CopySensitiveTextRequestDto,
) -> Result<ClipboardCopyResultDto, String> {
    let manager = manager.inner().clone();
    let clipboard = clipboard.inner().clone();

    #[cfg(target_os = "windows")]
    let owner_window = window
        .hwnd()
        .map_err(|error| format!("Не удалось получить HWND окна Vaultix: {error}"))?
        .0 as isize;

    #[cfg(not(target_os = "windows"))]
    let owner_window = {
        let _ = window;
        0_isize
    };

    let result = tauri::async_runtime::spawn_blocking(move || -> Result<ClipboardCopyResultDto> {
        let settings = manager.get_security_settings()?;
        let clear_after_seconds = settings.clipboard_clear_seconds;

        // Backend сверяет содержимое с последним результатом Rust Generator.
        clipboard.copy_registered_generated_password(
            &request.text,
            clear_after_seconds,
            owner_window,
        )?;

        Ok(ClipboardCopyResultDto {
            clear_after_seconds,
            ownership_guarded: cfg!(target_os = "windows"),
        })
    })
    .await
    .map_err(|error| format!("Не удалось выполнить копирование: {error}"))?;

    result.map_err(|error| format!("Не удалось скопировать сгенерированный пароль: {error:#}"))
}
