mod commands;
mod core;
mod security;
mod services;
mod vault;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Создаём локальную БД и применяем миграции до регистрации IPC-команд.
        // При повреждённой или несовместимой схеме приложение не продолжает работу.
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let vault_manager = vault::manager::VaultManager::initialize(app_data_dir)?;
            let clipboard = services::clipboard::ClipboardProtection::default();

            // Rust monitor блокирует сессию и очищает clipboard даже при приостановленном WebView.
            let idle_clipboard = clipboard.clone();
            vault_manager.start_idle_monitor(move || {
                let _ = idle_clipboard.clear_sensitive_clipboard();
            })?;

            app.manage(vault_manager);
            app.manage(clipboard);
            Ok(())
        })
        // При штатном завершении очищаем только ещё принадлежащий Vaultix clipboard.
        // Очищаем clipboard до уничтожения HWND главного окна.
        .on_window_event(|window, event| {
            if window.label() == "main"
                && matches!(event, tauri::WindowEvent::CloseRequested { .. })
            {
                let clipboard = window.state::<services::clipboard::ClipboardProtection>();
                let _ = clipboard.clear_sensitive_clipboard();
            }
        })
        .on_event(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                if let Some(clipboard) = app.try_state::<services::clipboard::ClipboardProtection>() {
                    let _ = clipboard.clear_sensitive_clipboard();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::auth::create_vault,
            commands::auth::unlock_vault,
            commands::auth::lock_vault,
            commands::security::get_security_settings,
            commands::security::save_security_settings,
            commands::security::record_user_activity,
            commands::security::enforce_idle_lock,
            commands::clipboard::copy_sensitive_text,
            commands::clipboard_clear::clear_sensitive_clipboard,
            commands::vault::get_vault_status,
            commands::passwords::create_credential,
            commands::passwords::list_credentials,
            commands::passwords::get_credential,
            commands::passwords::update_credential,
            commands::passwords::delete_credential,
            commands::generator::generate_password
        ])
        .run(tauri::generate_context!())
}
