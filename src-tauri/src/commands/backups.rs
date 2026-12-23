use anyhow::Result;
use zeroize::Zeroizing;

use crate::{
    core::dto::CreateVaultBackupRequestDto, security::secure_memory::SecretString,
    storage::backup::MAX_BACKUP_FILE_SIZE, vault::manager::VaultManager,
};

/// Выполняем SQLite и Argon2id вне async executor Tauri.
async fn run_blocking<T, F>(operation: F, action: &'static str) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> anyhow::Result<T> + Send + 'static,
{
    let result = tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| format!("Не удалось выполнить операцию «{action}»: {error}"))?;

    result.map_err(|error| format!("Не удалось {action}: {error:#}"))
}

/// Создаём .vxb и возвращаем его как raw ArrayBuffer без JSON-кодирования.
#[tauri::command]
pub async fn create_vault_backup(
    manager: tauri::State<'_, VaultManager>,
    request: CreateVaultBackupRequestDto,
) -> Result<tauri::ipc::Response, String> {
    let manager = manager.inner().clone();
    let backup = run_blocking(
        move || manager.create_backup(request),
        "создать резервную копию",
    )
    .await?;

    Ok(tauri::ipc::Response::new(backup))
}

/// Восстанавливаем .vxb из бинарного IPC payload.
/// Первые два байта — длина UTF-8 пароля, затем пароль и содержимое файла.
#[tauri::command]
pub async fn restore_vault_backup(
    manager: tauri::State<'_, VaultManager>,
    request: tauri::ipc::Request<'_>,
) -> Result<(), String> {
    // Сначала отделяем секрет и файл от заимствованного IPC request.
    // Это позволяет не удерживать ссылку на InvokeBody через await.
    let (secret_password, backup_data) = {
        let tauri::ipc::InvokeBody::Raw(payload) = request.body() else {
            return Err("Ожидались бинарные данные резервной копии".to_owned());
        };

        if payload.len() > MAX_BACKUP_FILE_SIZE + 1026 {
            return Err("Входящий файл превышает допустимый размер".to_owned());
        }
        if payload.len() < 3 {
            return Err("Бинарный запрос резервной копии слишком короткий".to_owned());
        }

        let password_length = usize::from(u16::from_be_bytes([payload[0], payload[1]]));
        if !(12..=1024).contains(&password_length) {
            return Err("Длина пароля резервной копии некорректна".to_owned());
        }

        let data_offset = 2 + password_length;
        if payload.len() <= data_offset {
            return Err("В бинарном запросе отсутствует файл резервной копии".to_owned());
        }

        let password = std::str::from_utf8(&payload[2..data_offset])
            .map_err(|_| "Пароль резервной копии имеет неверную кодировку".to_owned())?;

        (
            SecretString::new(password.to_owned()),
            Zeroizing::new(payload[data_offset..].to_vec()),
        )
    };
    drop(request);

    let manager = manager.inner().clone();
    run_blocking(
        move || manager.restore_backup(secret_password, backup_data),
        "восстановить резервную копию",
    )
    .await?;

    Ok(())
}
