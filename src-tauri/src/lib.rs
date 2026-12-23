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
            app.manage(vault_manager);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::auth::create_vault,
            commands::auth::unlock_vault,
            commands::auth::lock_vault,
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
