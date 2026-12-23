use anyhow::Result;

use crate::core::dto::AppInfoDto;

// Собираем метаданные Backend отдельно от Tauri-команды, чтобы логику можно было тестировать.
fn build_app_info() -> Result<AppInfoDto> {
    Ok(AppInfoDto {
        name: "Vaultix".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        platform: std::env::consts::OS.to_owned(),
    })
}

#[tauri::command]
pub async fn get_app_info() -> Result<AppInfoDto, String> {
    build_app_info()
        .map_err(|error| format!("Не удалось получить информацию приложения: {error:#}"))
}
