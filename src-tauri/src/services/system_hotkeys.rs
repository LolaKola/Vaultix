use std::{
    ptr::null_mut,
    sync::{
        Mutex,
        mpsc::{SyncSender, sync_channel},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use anyhow::{Context, Result};
use tauri::AppHandle;
use windows_sys::Win32::{
    System::Threading::GetCurrentThreadId,
    UI::{
        Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey},
        WindowsAndMessaging::{
            GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WM_HOTKEY, WM_QUIT,
            WM_USER,
        },
    },
};

use super::system_tray::{lock_vault_from_tray, open_main_window, toggle_quick_access};

// Используем отдельный диапазон ID, не пересекающийся с системными hotkey ID.
const HOTKEY_QUICK_ACCESS_ID: i32 = 0x5101;
const HOTKEY_LOCK_VAULT_ID: i32 = 0x5102;
const HOTKEY_OPEN_MAIN_ID: i32 = 0x5103;

// Ctrl + Alt + клавиша. MOD_NOREPEAT не даёт удержанию клавиши запускать очередь действий.
const HOTKEY_MODIFIERS: u32 = 0x0001 | 0x0002 | 0x4000;
const VIRTUAL_KEY_SPACE: u32 = 0x20;
const VIRTUAL_KEY_L: u32 = 0x4C;
const VIRTUAL_KEY_O: u32 = 0x4F;

/// Результат регистрации системных сочетаний. Конфликт с другой программой не ломает запуск Vaultix.
struct HotkeyStartup {
    thread_id: u32,
    quick_access_registered: bool,
    lock_vault_registered: bool,
    open_main_registered: bool,
}

/// Владелец message loop. Поток останавливается до завершения Tauri process.
pub struct SystemHotkeys {
    thread_id: u32,
    worker: Mutex<Option<JoinHandle<()>>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HotkeyAction {
    ToggleQuickAccess,
    LockVault,
    OpenMain,
}

impl SystemHotkeys {
    /// Регистрируем три глобальные клавиши на отдельном Win32 message thread.
    pub fn initialize(app: AppHandle) -> Result<Self> {
        let (ready_sender, ready_receiver) = sync_channel(1);

        let worker = thread::Builder::new()
            .name("vaultix-global-hotkeys".to_owned())
            .spawn(move || run_hotkey_message_loop(app, ready_sender))
            .context("Не удалось запустить поток глобальных горячих клавиш Vaultix")?;

        let startup = ready_receiver
            .recv_timeout(Duration::from_secs(5))
            .context("Поток глобальных горячих клавиш не завершил инициализацию")?;

        // Если сочетание уже занято другой программой, продолжаем работу с остальными клавишами.
        if !startup.quick_access_registered {
            eprintln!("Vaultix: Ctrl+Alt+Space уже занято; Quick Access доступен через трей.");
        }
        if !startup.lock_vault_registered {
            eprintln!("Vaultix: Ctrl+Alt+L уже занято; блокировка доступна через меню трея.");
        }
        if !startup.open_main_registered {
            eprintln!("Vaultix: Ctrl+Alt+O уже занято; главное окно доступно через меню трея.");
        }

        let has_registered_hotkeys = startup.quick_access_registered
            || startup.lock_vault_registered
            || startup.open_main_registered;

        // Не оставляем пустой message loop, если все сочетания заняты системой или другими приложениями.
        let worker = if has_registered_hotkeys {
            Some(worker)
        } else {
            let _ = worker.join();
            None
        };

        Ok(Self {
            thread_id: startup.thread_id,
            worker: Mutex::new(worker),
        })
    }

    /// Запрашиваем WM_QUIT и дожидаемся снятия регистрации всех горячих клавиш.
    pub fn shutdown(&self) {
        let Ok(mut worker) = self.worker.lock() else {
            return;
        };

        let Some(worker) = worker.take() else {
            return;
        };

        // Поток создаёт очередь сообщений до отправки Ready, поэтому PostThreadMessage безопасен здесь.
        let posted = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };

        if posted != 0 {
            let _ = worker.join();
        } else {
            // Если поток уже завершился, JoinHandle просто освобождаем без блокировки выхода приложения.
            drop(worker);
        }
    }
}

/// Создаём собственную очередь сообщений и обрабатываем только WM_HOTKEY.
fn run_hotkey_message_loop(app: AppHandle, ready_sender: SyncSender<HotkeyStartup>) {
    let mut message: MSG = unsafe { std::mem::zeroed() };

    // PeekMessageW создаёт message queue до регистрации hotkeys и публикации thread ID.
    unsafe {
        PeekMessageW(&mut message, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
    }

    let thread_id = unsafe { GetCurrentThreadId() };

    let quick_access_registered = unsafe {
        RegisterHotKey(
            null_mut(),
            HOTKEY_QUICK_ACCESS_ID,
            HOTKEY_MODIFIERS,
            VIRTUAL_KEY_SPACE,
        ) != 0
    };

    let lock_vault_registered = unsafe {
        RegisterHotKey(
            null_mut(),
            HOTKEY_LOCK_VAULT_ID,
            HOTKEY_MODIFIERS,
            VIRTUAL_KEY_L,
        ) != 0
    };

    let open_main_registered = unsafe {
        RegisterHotKey(
            null_mut(),
            HOTKEY_OPEN_MAIN_ID,
            HOTKEY_MODIFIERS,
            VIRTUAL_KEY_O,
        ) != 0
    };

    let startup = HotkeyStartup {
        thread_id,
        quick_access_registered,
        lock_vault_registered,
        open_main_registered,
    };

    if ready_sender.send(startup).is_err() {
        unregister_hotkeys(
            quick_access_registered,
            lock_vault_registered,
            open_main_registered,
        );
        return;
    }

    if !(quick_access_registered || lock_vault_registered || open_main_registered) {
        return;
    }

    loop {
        let result = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };

        // GetMessageW возвращает 0 для WM_QUIT и -1 при ошибке.
        if result <= 0 {
            break;
        }

        if message.message != WM_HOTKEY {
            continue;
        }

        if let Some(action) = action_for_hotkey(message.wParam as u32) {
            // Нативный message loop не выполняет оконные операции: это предотвращает задержку WM_QUIT.
            dispatch_hotkey_action(app.clone(), action);
        }
    }

    unregister_hotkeys(
        quick_access_registered,
        lock_vault_registered,
        open_main_registered,
    );
}

/// Выполняем оконные операции вне Win32 message loop, чтобы поток всегда мог принять WM_QUIT.
fn dispatch_hotkey_action(app: AppHandle, action: HotkeyAction) {
    let result = thread::Builder::new()
        .name("vaultix-hotkey-action".to_owned())
        .spawn(move || match action {
            HotkeyAction::ToggleQuickAccess => toggle_quick_access(app),
            HotkeyAction::LockVault => lock_vault_from_tray(app),
            HotkeyAction::OpenMain => open_main_window(&app),
        });

    if let Err(error) = result {
        eprintln!("Vaultix: не удалось выполнить глобальную горячую клавишу: {error}");
    }
}

/// Снимаем только те сочетания, которые удалось зарегистрировать.
fn unregister_hotkeys(quick_access: bool, lock_vault: bool, open_main: bool) {
    unsafe {
        if quick_access {
            UnregisterHotKey(null_mut(), HOTKEY_QUICK_ACCESS_ID);
        }
        if lock_vault {
            UnregisterHotKey(null_mut(), HOTKEY_LOCK_VAULT_ID);
        }
        if open_main {
            UnregisterHotKey(null_mut(), HOTKEY_OPEN_MAIN_ID);
        }
    }
}

fn action_for_hotkey(id: u32) -> Option<HotkeyAction> {
    match id as i32 {
        HOTKEY_QUICK_ACCESS_ID => Some(HotkeyAction::ToggleQuickAccess),
        HOTKEY_LOCK_VAULT_ID => Some(HotkeyAction::LockVault),
        HOTKEY_OPEN_MAIN_ID => Some(HotkeyAction::OpenMain),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HOTKEY_LOCK_VAULT_ID, HOTKEY_OPEN_MAIN_ID, HOTKEY_QUICK_ACCESS_ID, HotkeyAction,
        action_for_hotkey,
    };

    #[test]
    fn hotkey_message_ids_map_to_expected_actions() {
        assert_eq!(
            action_for_hotkey(HOTKEY_QUICK_ACCESS_ID as u32),
            Some(HotkeyAction::ToggleQuickAccess)
        );
        assert_eq!(
            action_for_hotkey(HOTKEY_LOCK_VAULT_ID as u32),
            Some(HotkeyAction::LockVault)
        );
        assert_eq!(
            action_for_hotkey(HOTKEY_OPEN_MAIN_ID as u32),
            Some(HotkeyAction::OpenMain)
        );
        assert_eq!(action_for_hotkey(0), None);
    }
}
