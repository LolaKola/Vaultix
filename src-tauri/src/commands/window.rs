use tauri::{AppHandle, Manager};

/// Показываем основное окно из компактного Quick Access или системного трея.
#[tauri::command]
pub async fn show_main_window(app: AppHandle) -> Result<(), String> {
    let main_window = app
        .get_webview_window("main")
        .ok_or_else(|| "Главное окно Vaultix не найдено".to_owned())?;

    main_window
        .unminimize()
        .map_err(|error| format!("Не удалось восстановить окно Vaultix: {error}"))?;
    main_window
        .show()
        .map_err(|error| format!("Не удалось показать окно Vaultix: {error}"))?;
    main_window
        .set_focus()
        .map_err(|error| format!("Не удалось активировать окно Vaultix: {error}"))?;

    if let Some(quick_window) = app.get_webview_window("quick-access") {
        let _ = quick_window.hide();
    }

    Ok(())
}
