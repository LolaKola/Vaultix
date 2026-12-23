//! Передаём Windows Widgets только минимальный статус Vault.
//! Пароли, логины, заметки, ключи и содержимое записей в канал не попадают.

use std::{
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GENERIC_WRITE, GetLastError, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING, WriteFile},
};

use crate::vault::manager::VaultManager;

const PIPE_NAME: &str = r"\\.\pipe\Vaultix.WidgetProvider.Status.v1";
const POLL_INTERVAL: Duration = Duration::from_secs(2);

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
static PUBLISH_GATE: Mutex<()> = Mutex::new(());

/// Запускаем независимую синхронизацию статуса с COM provider.
/// Повторная отправка нужна, если Windows Widgets запускает provider позже Vaultix.
pub fn start(manager: VaultManager) -> Result<()> {
    STOP_REQUESTED.store(false, Ordering::Release);

    thread::Builder::new()
        .name("vaultix-widget-status".to_owned())
        .spawn(move || {
            while !STOP_REQUESTED.load(Ordering::Acquire) {
                let unlocked = manager
                    .read_runtime_status()
                    .ok()
                    .map(|status| status.unlocked);

                if STOP_REQUESTED.load(Ordering::Acquire) {
                    break;
                }

                if let Err(error) = publish_status(unlocked) {
                    eprintln!("Vaultix: не удалось обновить Windows Widget: {error:#}");
                }

                thread::sleep(POLL_INTERVAL);
            }
        })
        .context("Не удалось запустить синхронизацию Windows Widget")?;

    Ok(())
}

/// Блокируем новые публикации unlocked и отправляем финальный locked перед выходом.
pub fn shutdown() -> Result<()> {
    STOP_REQUESTED.store(true, Ordering::Release);
    let _guard = PUBLISH_GATE
        .lock()
        .map_err(|_| anyhow::anyhow!("Блокировка канала Windows Widget повреждена"))?;

    publish_status_inner(Some(false))
}

/// Отправляем только одно из трёх фиксированных состояний.
/// Отсутствующий COM provider — штатная ситуация, сообщение будет повторено позже.
pub fn publish_status(unlocked: Option<bool>) -> Result<()> {
    let _guard = PUBLISH_GATE
        .lock()
        .map_err(|_| anyhow::anyhow!("Блокировка канала Windows Widget повреждена"))?;

    // После начала завершения приложения запрещаем запоздалой выборке вернуть unlocked.
    if STOP_REQUESTED.load(Ordering::Acquire) && unlocked == Some(true) {
        return Ok(());
    }

    publish_status_inner(unlocked)
}

fn publish_status_inner(unlocked: Option<bool>) -> Result<()> {
    let pipe_name: Vec<u16> = OsStr::new(PIPE_NAME)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let handle = unsafe {
        CreateFileW(
            pipe_name.as_ptr(),
            GENERIC_WRITE,
            0,
            null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return Ok(());
    }

    let payload = status_payload(unlocked);
    let mut message = Vec::with_capacity(payload.len() + 1);
    message.extend_from_slice(payload);
    message.push(b'\n');

    let mut written = 0_u32;
    let write_result = unsafe {
        WriteFile(
            handle,
            message.as_ptr(),
            message.len() as u32,
            &mut written,
            null_mut(),
        )
    };
    let last_error = if write_result == 0 {
        unsafe { GetLastError() }
    } else {
        0
    };

    unsafe {
        CloseHandle(handle);
    }

    if write_result == 0 {
        bail!("Windows pipe write failed with error code {last_error}");
    }

    if written != message.len() as u32 {
        bail!(
            "Windows pipe accepted {written} of {} status bytes",
            message.len()
        );
    }

    Ok(())
}

/// Возвращаем только заранее разрешённые состояния — произвольный текст не передаётся.
fn status_payload(unlocked: Option<bool>) -> &'static [u8] {
    match unlocked {
        Some(true) => br#"{"version":1,"state":"unlocked"}"#,
        Some(false) => br#"{"version":1,"state":"locked"}"#,
        None => br#"{"version":1,"state":"unavailable"}"#,
    }
}

#[cfg(test)]
mod tests {
    use super::status_payload;

    #[test]
    fn widget_status_payload_contains_only_allowlisted_state() {
        assert_eq!(
            status_payload(Some(true)),
            br#"{"version":1,"state":"unlocked"}"#
        );
        assert_eq!(
            status_payload(Some(false)),
            br#"{"version":1,"state":"locked"}"#
        );
        assert_eq!(
            status_payload(None),
            br#"{"version":1,"state":"unavailable"}"#
        );
    }
}
