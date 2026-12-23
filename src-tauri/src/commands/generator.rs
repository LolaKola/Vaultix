use crate::core::dto::{GeneratePasswordRequestDto, GeneratedPasswordDto};

// Генерация короткая и не выполняет файловый ввод-вывод, поэтому не блокирует executor надолго.
#[tauri::command]
pub async fn generate_password(
    request: GeneratePasswordRequestDto,
) -> Result<GeneratedPasswordDto, String> {
    crate::services::password_generator::generate_password(&request)
        .map_err(|error| format!("Не удалось сгенерировать пароль: {error:#}"))
}
