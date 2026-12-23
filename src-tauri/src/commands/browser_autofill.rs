use anyhow::Result;

use crate::{
    core::dto::{
        AddBrowserAutofillSiteRequestDto, BrowserAutofillSiteDto,
        BrowserAutofillSiteIdRequestDto,
    },
    vault::manager::VaultManager,
};

/// Выполняем операции с шифрованием вне async executor Tauri.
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

/// Возвращаем разрешённые сайты только при разблокированном Vault.
#[tauri::command]
pub async fn list_browser_autofill_sites(
    manager: tauri::State<'_, VaultManager>,
) -> Result<Vec<BrowserAutofillSiteDto>, String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.list_browser_autofill_sites(),
        "получить разрешённые сайты",
    )
    .await
}

/// Добавляем HTTPS origin в зашифрованный allowlist.
#[tauri::command]
pub async fn add_browser_autofill_site(
    manager: tauri::State<'_, VaultManager>,
    request: AddBrowserAutofillSiteRequestDto,
) -> Result<BrowserAutofillSiteDto, String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.add_browser_autofill_site(request),
        "разрешить сайт для Browser Autofill",
    )
    .await
}

/// Отзываем разрешение сайта по его случайному ID.
#[tauri::command]
pub async fn remove_browser_autofill_site(
    manager: tauri::State<'_, VaultManager>,
    request: BrowserAutofillSiteIdRequestDto,
) -> Result<(), String> {
    let manager = manager.inner().clone();
    run_blocking(
        move || manager.remove_browser_autofill_site(request),
        "отозвать разрешение сайта",
    )
    .await
}
