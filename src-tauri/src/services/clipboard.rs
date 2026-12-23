use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
use std::{thread, time::Duration};

use anyhow::{Result, ensure};
use zeroize::Zeroizing;

use crate::security::secure_memory::SecretString;

/// Идентификатор конкретной записи Vaultix в системном буфере обмена.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClipboardLease {
    sequence: u32,
    owner_window: isize,
}

/// Сервис чувствительного буфера обмена.
/// Windows sequence number не позволяет стереть текст, скопированный позже другим приложением.
#[derive(Clone, Default)]
pub struct ClipboardProtection {
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    last_lease: Arc<Mutex<Option<ClipboardLease>>>,
    // Разрешаем копировать без разблокировки только пароль, который выдал Rust Generator.
    generated_password: Arc<Mutex<Option<Zeroizing<String>>>>,
}

impl ClipboardProtection {
    /// Запоминаем только результат Rust Generator для последующего защищённого копирования.
    pub fn register_generated_password(&self, password: &str) -> Result<()> {
        ensure!(!password.is_empty(), "Сгенерированный пароль пуст");
        ensure!(
            password.len() <= 512,
            "Сгенерированный пароль слишком длинный"
        );

        let mut generated_password = self
            .generated_password
            .lock()
            .map_err(|_| anyhow::anyhow!("Кэш генератора Vaultix повреждён"))?;

        *generated_password = Some(Zeroizing::new(password.to_owned()));
        Ok(())
    }

    /// Очищаем кэш пароля генератора при блокировке или выходе из приложения.
    pub fn clear_generated_password(&self) -> Result<()> {
        let mut generated_password = self
            .generated_password
            .lock()
            .map_err(|_| anyhow::anyhow!("Кэш генератора Vaultix повреждён"))?;

        *generated_password = None;
        Ok(())
    }

    /// Копируем только значение, ранее выданное Rust Generator, без универсального clipboard-write IPC.
    pub fn copy_registered_generated_password(
        &self,
        text: &SecretString,
        clear_after_seconds: u16,
        owner_window: isize,
    ) -> Result<()> {
        let is_registered = {
            let generated_password = self
                .generated_password
                .lock()
                .map_err(|_| anyhow::anyhow!("Кэш генератора Vaultix повреждён"))?;

            generated_password
                .as_ref()
                .is_some_and(|registered| registered.as_str() == text.expose_secret())
        };

        ensure!(
            is_registered,
            "Этот пароль не совпадает с последним результатом Rust Generator"
        );

        self.copy_sensitive_text(text, clear_after_seconds, owner_window)
    }

    /// Копируем секрет и запускаем независимую проверку владения через заданный интервал.
    pub fn copy_sensitive_text(
        &self,
        text: &SecretString,
        clear_after_seconds: u16,
        owner_window: isize,
    ) -> Result<()> {
        let secret = text.expose_secret();

        ensure!(!secret.is_empty(), "Нельзя копировать пустое значение");
        ensure!(
            secret.len() <= 64 * 1024,
            "Копируемое значение слишком длинное"
        );
        ensure!(
            (5..=600).contains(&clear_after_seconds),
            "Интервал очистки должен быть от 5 до 600 секунд"
        );

        #[cfg(target_os = "windows")]
        {
            ensure!(
                owner_window != 0,
                "Не удалось получить HWND окна Vaultix для буфера обмена"
            );

            let sequence = platform::copy_text(secret, owner_window)?;
            let lease = ClipboardLease {
                sequence,
                owner_window,
            };

            {
                let mut last_lease = self
                    .last_lease
                    .lock()
                    .map_err(|_| anyhow::anyhow!("Состояние Clipboard Protection повреждено"))?;
                *last_lease = Some(lease);
            }

            let delay = Duration::from_secs(u64::from(clear_after_seconds));
            let clipboard = self.clone();

            // Поток захватывает только ID lease и HWND, plaintext в нём не хранится.
            thread::Builder::new()
                .name("vaultix-clipboard-clear".to_owned())
                .spawn(move || {
                    thread::sleep(delay);
                    let _ = clipboard.clear_if_still_owned(lease);
                })
                .map_err(|error| {
                    // При ошибке таймера пробуем очистить только ещё принадлежащую Vaultix запись.
                    let _ = self.clear_if_still_owned(lease);
                    anyhow::anyhow!("Не удалось запустить автоочистку буфера: {error}")
                })?;

            Ok(())
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = secret;
            let _ = clear_after_seconds;
            let _ = owner_window;
            anyhow::bail!(
                "NATIVE_CLIPBOARD_UNAVAILABLE: системный sequence guard пока реализован для Windows"
            )
        }
    }

    /// Немедленно очищаем буфер, только если системная версия всё ещё совпадает с нашей.
    pub fn clear_sensitive_clipboard(&self) -> Result<bool> {
        #[cfg(target_os = "windows")]
        {
            let lease = self
                .last_lease
                .lock()
                .map_err(|_| anyhow::anyhow!("Состояние Clipboard Protection повреждено"))?
                .as_ref()
                .copied();

            let Some(lease) = lease else {
                return Ok(false);
            };

            self.clear_if_still_owned(lease)
        }

        #[cfg(not(target_os = "windows"))]
        {
            Ok(false)
        }
    }

    #[cfg(target_os = "windows")]
    fn clear_if_still_owned(&self, lease: ClipboardLease) -> Result<bool> {
        {
            let mut last_lease = self
                .last_lease
                .lock()
                .map_err(|_| anyhow::anyhow!("Состояние Clipboard Protection повреждено"))?;

            if !lease_is_current(*last_lease, lease) {
                return Ok(false);
            }

            // Сбрасываем lease до системного вызова, чтобы старый таймер не очистил новую запись.
            *last_lease = None;
        }

        let result = platform::clear_if_sequence_matches(lease.sequence, lease.owner_window);

        if result.is_err() {
            // При временной ошибке Windows возвращаем lease, только если его не заменило новое копирование.
            let mut last_lease = self
                .last_lease
                .lock()
                .map_err(|_| anyhow::anyhow!("Состояние Clipboard Protection повреждено"))?;
            if last_lease.is_none() {
                *last_lease = Some(lease);
            }
        }

        result
    }
}

/// Сопоставляем lease полностью: новый sequence или HWND отменяет старую очистку.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn lease_is_current(current: Option<ClipboardLease>, expected: ClipboardLease) -> bool {
    current == Some(expected)
}

#[cfg(target_os = "windows")]
mod platform {
    use std::ptr::copy_nonoverlapping;

    use anyhow::{Result, bail};
    use windows_sys::Win32::{
        Foundation::{GlobalFree, HWND},
        System::{
            DataExchange::{
                CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
                OpenClipboard, SetClipboardData,
            },
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
            Ole::CF_UNICODETEXT,
        },
    };
    use zeroize::Zeroizing;

    struct ClipboardGuard;

    impl ClipboardGuard {
        fn open(owner_window: isize) -> Result<Self> {
            // Используем HWND основного окна: OpenClipboard(NULL) после EmptyClipboard
            // назначает владельца NULL и приводит к отказу SetClipboardData.
            let opened = unsafe { OpenClipboard(owner_window as HWND) };
            if opened == 0 {
                bail!("Windows не разрешила открыть буфер обмена");
            }

            Ok(Self)
        }
    }

    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            // Всегда освобождаем системную блокировку буфера обмена.
            unsafe {
                CloseClipboard();
            }
        }
    }

    /// Записываем UTF-16 в переносимый GlobalAlloc-блок и передаём владение окну Vaultix.
    pub(super) fn copy_text(text: &str, owner_window: isize) -> Result<u32> {
        let utf16 = Zeroizing::new(
            text.encode_utf16()
                .chain(std::iter::once(0))
                .collect::<Vec<u16>>(),
        );
        let byte_length = utf16.len() * std::mem::size_of::<u16>();

        // Для SetClipboardData требуется перемещаемый глобальный блок.
        let allocation = unsafe { GlobalAlloc(GMEM_MOVEABLE, byte_length) };
        if allocation.is_null() {
            bail!("Windows не смогла выделить память для буфера обмена");
        }

        let locked = unsafe { GlobalLock(allocation) };
        if locked.is_null() {
            unsafe {
                GlobalFree(allocation);
            }
            bail!("Windows не смогла заблокировать память буфера обмена");
        }

        unsafe {
            copy_nonoverlapping(utf16.as_ptr(), locked.cast::<u16>(), utf16.len());
            GlobalUnlock(allocation);
        }

        let _clipboard = match ClipboardGuard::open(owner_window) {
            Ok(guard) => guard,
            Err(error) => {
                unsafe {
                    GlobalFree(allocation);
                }
                return Err(error);
            }
        };

        if unsafe { EmptyClipboard() } == 0 {
            unsafe {
                GlobalFree(allocation);
            }
            bail!("Windows не смогла подготовить буфер обмена");
        }

        // После успешной передачи handle принадлежит системе, освободит его EmptyClipboard.
        let stored = unsafe { SetClipboardData(CF_UNICODETEXT.into(), allocation) };
        if stored.is_null() {
            unsafe {
                GlobalFree(allocation);
            }
            bail!("Windows не смогла записать текст в буфер обмена");
        }

        let sequence = unsafe { GetClipboardSequenceNumber() };
        if sequence == 0 {
            // Без sequence number нельзя безопасно гарантировать ownership guard.
            unsafe {
                EmptyClipboard();
            }
            bail!("Windows не вернула sequence number буфера обмена");
        }

        Ok(sequence)
    }

    /// Очищаем буфер только если его версия не менялась с момента копирования.
    pub(super) fn clear_if_sequence_matches(
        expected_sequence: u32,
        owner_window: isize,
    ) -> Result<bool> {
        let _clipboard = ClipboardGuard::open(owner_window)?;
        let current_sequence = unsafe { GetClipboardSequenceNumber() };

        // Пользователь или другое приложение уже изменили clipboard — не трогаем его.
        if current_sequence != expected_sequence {
            return Ok(false);
        }

        // Перед освобождением системного блока затираем его содержимое в памяти.
        let stored = unsafe { GetClipboardData(CF_UNICODETEXT.into()) };
        if !stored.is_null() {
            let allocation = stored;
            let allocation_size = unsafe { GlobalSize(allocation) };

            if allocation_size > 0 {
                let locked = unsafe { GlobalLock(allocation) };
                if !locked.is_null() {
                    unsafe {
                        locked.cast::<u8>().write_bytes(0, allocation_size);
                        GlobalUnlock(allocation);
                    }
                }
            }
        }

        if unsafe { EmptyClipboard() } == 0 {
            bail!("Windows не смогла очистить принадлежащий Vaultix буфер");
        }

        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::{ClipboardLease, ClipboardProtection, SecretString, lease_is_current};

    #[test]
    fn clipboard_policy_rejects_invalid_delay_and_empty_secret() {
        let service = ClipboardProtection::default();
        let empty = SecretString::new(String::new());
        let secret = SecretString::new("vault-secret".to_owned());

        assert!(service.copy_sensitive_text(&empty, 30, 1).is_err());
        assert!(service.copy_sensitive_text(&secret, 0, 1).is_err());
        assert!(service.copy_sensitive_text(&secret, 601, 1).is_err());
        assert!(service.copy_sensitive_text(&secret, 30, 0).is_err());
    }

    #[test]
    fn generated_password_copy_rejects_text_not_issued_by_rust_generator() -> Result<()> {
        let service = ClipboardProtection::default();
        service.register_generated_password("rust-generated-password")?;

        let arbitrary_text = SecretString::new("arbitrary-webview-text".to_owned());
        let error = service
            .copy_registered_generated_password(&arbitrary_text, 30, 0)
            .expect_err("Произвольный текст нельзя копировать через bypass-команду");

        assert!(
            error
                .to_string()
                .contains("не совпадает с последним результатом Rust Generator")
        );

        service.register_generated_password("new-generated-password")?;
        let previous_text = SecretString::new("rust-generated-password".to_owned());
        assert!(
            service
                .copy_registered_generated_password(&previous_text, 30, 0)
                .is_err()
        );

        service.clear_generated_password()?;
        assert!(
            service
                .copy_registered_generated_password(
                    &SecretString::new("new-generated-password".to_owned()),
                    30,
                    0
                )
                .is_err()
        );

        Ok(())
    }

    #[test]
    fn clipboard_lease_tracks_both_sequence_and_owner_window() {
        let first = ClipboardLease {
            sequence: 10,
            owner_window: 100,
        };
        let same_clipboard = ClipboardLease {
            sequence: 10,
            owner_window: 100,
        };
        let different_sequence = ClipboardLease {
            sequence: 11,
            owner_window: 100,
        };
        let different_window = ClipboardLease {
            sequence: 10,
            owner_window: 101,
        };

        assert_eq!(first, same_clipboard);
        assert_ne!(first, different_sequence);
        assert_ne!(first, different_window);
        assert!(lease_is_current(Some(first), same_clipboard));
        assert!(!lease_is_current(Some(different_sequence), first));
        assert!(!lease_is_current(Some(different_window), first));
        assert!(!lease_is_current(None, first));
    }
}
