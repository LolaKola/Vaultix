mod commands;
mod core;
mod security;
mod services;
mod vault;

use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Создаём локальную БД и применяем миграции до регистрации IPC-команд.
        // При повреждённой или несовместимой схеме приложение не продолжает работу.
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let vault_manager = vault::manager::VaultManager::initialize(app_data_dir)?;
            let clipboard = services::clipboard::ClipboardProtection::default();

            // Rust monitor блокирует сессию и очищает clipboard даже при приостановленном WebView.
            let idle_clipboard = clipboard.clone();
            let idle_app = app.handle().clone();
            vault_manager.start_idle_monitor(move || {
                let _ = idle_clipboard.clear_sensitive_clipboard();
                let _ = idle_clipboard.clear_generated_password();
                let _ = idle_app.emit("vaultix://vault-locked", ());
                #[cfg(target_os = "windows")]
                let _ = services::widget_status::publish_status(Some(false));
            })?;

            // Widgets получают только фиксированный статус, без ключей и содержимого записей.
            #[cfg(target_os = "windows")]
            services::widget_status::start(vault_manager.clone())
                .map_err(|error| std::io::Error::other(error.to_string()))?;

            app.manage(vault_manager);
            app.manage(clipboard);

            // System Tray доступен на Desktop-сборках; мобильные targets не импортируют tray API.
            #[cfg(desktop)]
            services::system_tray::initialize(app)?;

            // Win32 hotkeys работают независимо от того, скрыто ли основное окно Vaultix.
            #[cfg(target_os = "windows")]
            {
                match services::system_hotkeys::SystemHotkeys::initialize(app.handle().clone()) {
                    Ok(hotkeys) => {
                        app.manage(hotkeys);
                    }
                    Err(error) => {
                        // Сбой регистрации hotkeys не должен мешать запуску основного Vault.
                        eprintln!(
                            "Vaultix: не удалось включить глобальные горячие клавиши: {error:#}"
                        );
                    }
                }
            }

            Ok(())
        })
        // Закрытие главного окна сворачивает приложение в трей и блокирует Vault.
        .on_window_event(|window, event| {
            if window.label() == "quick-access" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
                return;
            }

            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();

                    let manager = window
                        .state::<vault::manager::VaultManager>()
                        .inner()
                        .clone();
                    let clipboard = window
                        .state::<services::clipboard::ClipboardProtection>()
                        .inner()
                        .clone();
                    let app_handle = window.app_handle().clone();

                    std::thread::spawn(move || {
                        let _ = manager.lock_vault();
                        let _ = clipboard.clear_sensitive_clipboard();
                        let _ = clipboard.clear_generated_password();
                        let _ = app_handle.emit("vaultix://vault-locked", ());
                        #[cfg(target_os = "windows")]
                        let _ = services::widget_status::publish_status(Some(false));
                    });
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
            commands::clipboard::copy_generated_password,
            commands::clipboard_clear::clear_sensitive_clipboard,
            commands::window::show_main_window,
            commands::vault::get_vault_status,
            commands::passwords::create_credential,
            commands::passwords::list_credentials,
            commands::passwords::list_credential_summaries,
            commands::passwords::get_credential,
            commands::passwords::update_credential,
            commands::passwords::delete_credential,
            commands::categories::list_categories,
            commands::categories::create_category,
            commands::categories::rename_category,
            commands::categories::delete_category,
            commands::tags::list_tag_catalog,
            commands::tags::import_legacy_tag_catalog,
            commands::tags::create_tag_catalog,
            commands::tags::update_tag_catalog,
            commands::tags::delete_tag_catalog,
            commands::tags::rename_tag,
            commands::tags::delete_tag,
            commands::generator::generate_password
        ])
        .build(tauri::generate_context!())?;

    // Гарантированно очищаем Master Key, временный generator cache и clipboard при завершении процесса.
    app.run(|app, event| {
        if let tauri::RunEvent::ExitRequested { .. } = event {
            #[cfg(target_os = "windows")]
            if let Some(hotkeys) = app.try_state::<services::system_hotkeys::SystemHotkeys>() {
                hotkeys.shutdown();
            }

            if let Some(manager) = app.try_state::<vault::manager::VaultManager>() {
                let _ = manager.lock_vault();
            }
            if let Some(clipboard) = app.try_state::<services::clipboard::ClipboardProtection>() {
                let _ = clipboard.clear_sensitive_clipboard();
                let _ = clipboard.clear_generated_password();
            }
            #[cfg(target_os = "windows")]
            let _ = services::widget_status::shutdown();
        }
    });

    Ok(())
}
