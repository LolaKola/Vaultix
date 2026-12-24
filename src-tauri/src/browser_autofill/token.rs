//! Защищённое хранилище per-install IPC token.
//!
//! Windows: токен шифруется DPAPI в пользовательском контексте.
//! Unix: токен хранится в отдельном файле с правами 0600 внутри каталога 0700.

use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use zeroize::Zeroizing;

/// Секрет аутентификации одного экземпляра установки Vaultix.
pub struct BrowserIpcToken {
    value: Zeroizing<[u8; 32]>,
}

impl BrowserIpcToken {
    /// Загружаем существующий токен или атомарно создаём новый.
    pub fn load_or_create(app_data_dir: &Path) -> Result<Self> {
        let directory = app_data_dir.join("browser-autofill");
        prepare_private_directory(&directory)?;
        let path = directory.join("ipc.token");

        match read_token(&path) {
            Ok(value) => return Ok(Self { value }),
            Err(error) if !path.exists() => {
                let _ = error;
            }
            Err(error) => return Err(error).context("Не удалось прочитать IPC token"),
        }

        let mut generated = Zeroizing::new([0_u8; 32]);
        getrandom::fill(generated.as_mut()).map_err(|error| {\n            anyhow::anyhow!("Не удалось создать случайный IPC token: {error}")\n        })?;
        let encoded = protect_token(&generated)?;
        if create_token_file(&path, &encoded)? {
            Ok(Self { value: generated })
        } else {
            // При параллельном запуске используем токен, который первым записал другой процесс.
            let value = read_token(&path)?;
            Ok(Self { value })
        }
    }

    /// Передаём токен только синхронной внутренней операции, не копируя его наружу.
    pub fn with_token<T>(&self, operation: impl FnOnce(&[u8; 32]) -> T) -> T {
        operation(&self.value)
    }
}

fn prepare_private_directory(directory: &Path) -> Result<()> {
    fs::create_dir_all(directory).context("Не удалось создать каталог Browser Autofill")?;
    let metadata =
        fs::symlink_metadata(directory).context("Не удалось проверить каталог Browser Autofill")?;
    ensure!(
        metadata.is_dir() && !metadata.file_type().is_symlink(),
        "Каталог Browser Autofill не должен быть ссылкой или файлом"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
            .context("Не удалось ограничить права каталога IPC token")?;
    }

    Ok(())
}

fn read_token(path: &Path) -> Result<Zeroizing<[u8; 32]>> {
    let metadata = fs::symlink_metadata(path).context("IPC token отсутствует")?;
    ensure!(
        metadata.is_file() && !metadata.file_type().is_symlink(),
        "IPC token должен быть обычным файлом"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            metadata.permissions().mode() & 0o077 == 0,
            "Права IPC token должны запрещать доступ группе и другим пользователям"
        );
    }

    let file = fs::File::open(path).context("Не удалось открыть IPC token")?;
    let mut stored = Vec::new();
    file.take(1025)
        .read_to_end(&mut stored)
        .context("Не удалось прочитать IPC token")?;
    ensure!(
        !stored.is_empty() && stored.len() <= 1024,
        "Некорректный размер файла IPC token"
    );

    unprotect_token(&stored)
}

fn create_token_file(path: &Path, contents: &[u8]) -> Result<bool> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let mut file = match options.open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            // Другой экземпляр мог создать токен одновременно; читаем только его итоговый файл.
            return Ok(false);
        }
        Err(error) => return Err(error).context("Не удалось безопасно создать IPC token"),
    };

    file.write_all(contents)
        .context("Не удалось записать IPC token")?;
    file.sync_all()
        .context("Не удалось синхронизировать IPC token на диск")?;
    Ok(true)
}

#[cfg(unix)]
fn protect_token(token: &[u8; 32]) -> Result<Vec<u8>> {
    Ok(token.to_vec())
}

#[cfg(unix)]
fn unprotect_token(stored: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    ensure!(stored.len() == 32, "Некорректный размер IPC token");
    let mut token = Zeroizing::new([0_u8; 32]);
    token.copy_from_slice(stored);
    Ok(token)
}

#[cfg(windows)]
fn protect_token(token: &[u8; 32]) -> Result<Vec<u8>> {
    dpapi_transform(token, true)
}

#[cfg(windows)]
fn unprotect_token(stored: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    let plaintext = Zeroizing::new(dpapi_transform(stored, false)?);
    ensure!(plaintext.len() == 32, "Некорректный размер IPC token");
    let mut token = Zeroizing::new([0_u8; 32]);
    token.copy_from_slice(&plaintext);
    Ok(token)
}

#[cfg(windows)]
fn dpapi_transform(input: &[u8], protect: bool) -> Result<Vec<u8>> {
    use std::{ffi::c_void, ptr};

    #[repr(C)]
    struct DataBlob {
        size: u32,
        data: *mut u8,
    }

    #[link(name = "Crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(
            input: *const DataBlob,
            description: *const u16,
            entropy: *const DataBlob,
            reserved: *const c_void,
            prompt: *const c_void,
            flags: u32,
            output: *mut DataBlob,
        ) -> i32;
        fn CryptUnprotectData(
            input: *const DataBlob,
            description: *mut *mut u16,
            entropy: *const DataBlob,
            reserved: *const c_void,
            prompt: *const c_void,
            flags: u32,
            output: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    ensure!(
        !input.is_empty() && input.len() <= u32::MAX as usize,
        "Некорректный размер данных DPAPI"
    );

    let input_blob = DataBlob {
        size: input.len() as u32,
        data: input.as_ptr() as *mut u8,
    };
    let mut output_blob = DataBlob {
        size: 0,
        data: ptr::null_mut(),
    };

    // DPAPI связывает зашифрованный токен с учётной записью текущего Windows-пользователя.
    let succeeded = unsafe {
        if protect {
            CryptProtectData(
                &input_blob,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output_blob,
            )
        } else {
            CryptUnprotectData(
                &input_blob,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output_blob,
            )
        }
    };

    ensure!(succeeded != 0, "Операция DPAPI завершилась ошибкой");
    ensure!(
        !output_blob.data.is_null() && output_blob.size > 0,
        "DPAPI вернул пустой результат"
    );

    let result = unsafe {
        let bytes = std::slice::from_raw_parts(output_blob.data, output_blob.size as usize);
        let copied = bytes.to_vec();
        let _ = LocalFree(output_blob.data.cast());
        copied
    };

    Ok(result)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::BrowserIpcToken;

    fn test_directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock must be valid")
            .as_nanos();
        std::env::temp_dir().join(format!("vaultix-ipc-token-{nonce}"))
    }

    #[test]
    fn token_is_persistent_and_stable_between_loads() {
        let directory = test_directory();
        let first =
            BrowserIpcToken::load_or_create(&directory).expect("first token must be created");
        let first_bytes = first.with_token(|token| *token);

        let second =
            BrowserIpcToken::load_or_create(&directory).expect("existing token must be loaded");
        let second_bytes = second.with_token(|token| *token);

        assert_eq!(first_bytes, second_bytes);
        let _ = fs::remove_dir_all(directory);
    }

    #[cfg(unix)]
    #[test]
    fn token_file_is_private() {
        use std::os::unix::fs::PermissionsExt;

        let directory = test_directory();
        let _token = BrowserIpcToken::load_or_create(&directory).expect("token must be created");
        let token_path = directory.join("browser-autofill").join("ipc.token");
        let metadata = fs::metadata(token_path).expect("token file must exist");
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        let _ = fs::remove_dir_all(directory);
    }
}
