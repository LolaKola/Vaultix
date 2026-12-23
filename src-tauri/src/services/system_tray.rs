use tauri::{
    App, AppHandle, Emitter, Manager, WebviewUrl,
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::WebviewWindowBuilder,
};

use crate::{services::clipboard::ClipboardProtection, vault::manager::VaultManager};

/// Создаём системное меню и иконку Vaultix при запуске Desktop-приложения.
pub fn initialize(app: &mut App) -> tauri::Result<()> {
    let open_main = MenuItem::with_id(
        app,
        "open-main",
        "Открыть Vaultix    Ctrl+Alt+O",
        true,
        None::<&str>,
    )?;
    let open_quick = MenuItem::with_id(
        app,
        "open-quick",
        "Быстрый доступ    Ctrl+Alt+Space",
        true,
        None::<&str>,
    )?;
    let lock = MenuItem::with_id(
        app,
        "lock-vault",
        "Заблокировать хранилище    Ctrl+Alt+L",
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&open_main, &open_quick, &lock, &separator, &quit])?;

    // Если основная иконка приложения ещё не добавлена, используем простой временный знак V.
    let icon = match app.default_window_icon() {
        Some(icon) => icon.clone(),
        None => create_fallback_tray_icon(),
    };

    let tray_icon = TrayIconBuilder::with_id("vaultix-tray")
        .icon(icon)
        .tooltip("Vaultix — быстрый доступ")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open-main" => open_main_window(app),
            "open-quick" => {
                let app = app.clone();
                std::thread::spawn(move || open_quick_access(app));
            }
            "lock-vault" => lock_vault_from_tray(app.clone()),
            "quit" => quit_application(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                // Создание WebView выполняем не внутри tray callback, чтобы не блокировать Windows message loop.
                let app = tray.app_handle().clone();
                std::thread::spawn(move || toggle_quick_access(app));
            }
        })
        .build(app)?;

    // TrayIcon хранит native handle. Сохраняем его в App state, иначе Drop удалит иконку.
    app.manage(tray_icon);

    Ok(())
}

/// Показываем основное окно и скрываем Quick Access, если оно открыто.
pub(crate) fn open_main_window(app: &AppHandle) {
    if let Some(quick_window) = app.get_webview_window("quick-access") {
        let _ = quick_window.hide();
    }

    if let Some(main_window) = app.get_webview_window("main") {
        let _ = main_window.unminimize();
        let _ = main_window.show();
        let _ = main_window.set_focus();
    }
}

/// Открываем или скрываем компактное окно Quick Access.
pub(crate) fn toggle_quick_access(app: AppHandle) {
    if let Some(window) = app.get_webview_window("quick-access") {
        let is_visible = match window.is_visible() {
            Ok(is_visible) => is_visible,
            Err(_) => false,
        };
        let is_focused = match window.is_focused() {
            Ok(is_focused) => is_focused,
            Err(_) => false,
        };

        if is_visible && is_focused {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }

        return;
    }

    let result =
        WebviewWindowBuilder::new(&app, "quick-access", WebviewUrl::App("index.html".into()))
            .title("Vaultix Quick Access")
            .inner_size(390.0, 620.0)
            .min_inner_size(360.0, 540.0)
            .resizable(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(true)
            .build();

    if let Ok(window) = result {
        let _ = window.set_focus();
    }
}

/// Меню «Быстрый доступ» всегда показывает компактное окно, не переключая его состояние.
fn open_quick_access(app: AppHandle) {
    if let Some(window) = app.get_webview_window("quick-access") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    toggle_quick_access(app);
}

/// Блокируем сессию в отдельном потоке и сообщаем обо всех открытых окнах.
pub(crate) fn lock_vault_from_tray(app: AppHandle) {
    let manager = app.state::<VaultManager>().inner().clone();
    let clipboard = app.state::<ClipboardProtection>().inner().clone();

    std::thread::spawn(move || {
        let _ = manager.lock_vault();
        let _ = clipboard.clear_sensitive_clipboard();
        let _ = clipboard.clear_generated_password();
        let _ = app.emit("vaultix://vault-locked", ());
    });
}

/// Перед выходом синхронно очищаем активную сессию и принадлежащий Vaultix clipboard.
fn quit_application(app: &AppHandle) {
    if let Some(manager) = app.try_state::<VaultManager>() {
        let _ = manager.lock_vault();
    }

    if let Some(clipboard) = app.try_state::<ClipboardProtection>() {
        let _ = clipboard.clear_sensitive_clipboard();
        let _ = clipboard.clear_generated_password();
    }

    app.exit(0);
}

/// Формируем небольшой временный RGBA-значок, пока пользователь не добавил собственную иконку.
fn create_fallback_tray_icon() -> Image<'static> {
    const SIZE: u32 = 32;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as i32 - 16;
            let dy = y as i32 - 16;
            if dx * dx + dy * dy > 225 {
                continue;
            }

            let offset = ((y * SIZE + x) * 4) as usize;
            rgba[offset..offset + 4].copy_from_slice(&[44, 112, 224, 255]);

            if (5..=26).contains(&y) {
                let step = ((y - 5) / 2) as i32;
                let left = 7 + step;
                let right = 25 - step;

                if (x as i32 - left).abs() <= 1 || (x as i32 - right).abs() <= 1 {
                    rgba[offset..offset + 4].copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
    }

    Image::new_owned(rgba, SIZE, SIZE)
}
