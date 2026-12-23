use crate::{
    core::dto::{GeneratePasswordRequestDto, GeneratedPasswordDto},
    services::clipboard::ClipboardProtection,
};

// Генерация короткая и не выполняет файловый ввод-вывод, поэтому не блокирует executor надолго.
#[tauri::command]
pub async fn generate_password(
    clipboard: tauri::State<'_, ClipboardProtection>,
    request: GeneratePasswordRequestDto,
) -> Result<GeneratedPasswordDto, String> {
    let generated = crate::services::password_generator::generate_password(&request)
        .map_err(|error| format!("Не удалось сгенерировать пароль: {error:#}"))?;

    clipboard
        .register_generated_password(&generated.password)
        .map_err(|error| format!("Не удалось зарегистрировать результат генератора: {error:#}"))?;

    Ok(generated)
}
