use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

// Публичная информация приложения. Секреты и пользовательские данные сюда не попадают.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub name: String,
    pub version: String,
    pub platform: String,
}

// Отражает реальное состояние текущего Backend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultRuntimeStatusDto {
    pub exists: bool,
    pub unlocked: bool,
    pub storage_ready: bool,
}

/// Запрос создания хранилища. Мастер-пароль не сериализуется обратно в UI и не сохраняется.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVaultRequestDto {
    pub master_password: crate::security::secure_memory::SecretString,
    pub confirm_master_password: crate::security::secure_memory::SecretString,
}

/// Запрос разблокировки существующего хранилища.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnlockVaultRequestDto {
    pub master_password: crate::security::secure_memory::SecretString,
}

/// Пользовательская метка. Данные попадают только в зашифрованный payload записи.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialTagDto {
    pub id: String,
    pub name: String,
    pub text_color: String,
    pub background_color: String,
    pub border_color: String,
}

/// Параметры оформления названия записи.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialTitleStyleDto {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    #[serde(default)]
    pub glow: bool,
    pub color: String,
    pub background: String,
}

fn default_credential_icon_color() -> String {
    "#f4f7fb".to_owned()
}

impl Default for CredentialTitleStyleDto {
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
            underline: false,
            glow: false,
            color: "#f4f7fb".to_owned(),
            background: "#1b2432".to_owned(),
        }
    }
}

/// Содержимое записи. SQLite получает только JSON внутри authenticated ciphertext.
/// Новые поля имеют defaults для обратной совместимости со старыми Vault.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialPayloadDto {
    pub record_type: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub website: String,
    pub notes: String,
    pub category: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub icon_url: String,
    #[serde(default = "default_credential_icon_color")]
    pub icon_color: String,
    #[serde(default)]
    pub tags: Vec<CredentialTagDto>,
    #[serde(default)]
    pub title_style: CredentialTitleStyleDto,
    pub favorite: bool,
}

impl Drop for CredentialPayloadDto {
    fn drop(&mut self) {
        self.record_type.zeroize();
        self.title.zeroize();
        self.username.zeroize();
        self.password.zeroize();
        self.website.zeroize();
        self.notes.zeroize();
        self.category.zeroize();
        self.icon.zeroize();
        self.icon_url.zeroize();
        self.icon_color.zeroize();
        for tag in &mut self.tags {
            tag.id.zeroize();
            tag.name.zeroize();
            tag.text_color.zeroize();
            tag.background_color.zeroize();
            tag.border_color.zeroize();
        }
        self.title_style.color.zeroize();
        self.title_style.background.zeroize();
    }
}

/// Ответ содержит расшифрованную запись только после проверки активной сессии Vault.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialRecordDto {
    pub id: String,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(flatten)]
    pub payload: CredentialPayloadDto,
}

/// Метаданные записи для списков: не содержит пароль, заметки и другие секретные поля.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialSummaryDto {
    pub id: String,
    pub record_type: String,
    pub title: String,
    pub username: String,
    pub website: String,
    pub category: String,
    pub icon: String,
    pub icon_color: String,
    pub favorite: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCredentialRequestDto {
    pub payload: CredentialPayloadDto,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCredentialRequestDto {
    pub id: String,
    pub payload: CredentialPayloadDto,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialIdRequestDto {
    pub id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchCredentialsRequestDto {
    pub query: String,
}

/// Публичное представление пользовательской категории после расшифрования.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Разрешённый origin браузера. Возвращается только после расшифрования Vault.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserAutofillSiteDto {
    pub id: String,
    pub origin: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Добавляем сайт в зашифрованный список разрешений.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddBrowserAutofillSiteRequestDto {
    pub origin: String,
}

/// Удаляем разрешение по случайному ID.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserAutofillSiteIdRequestDto {
    pub id: String,
}

/// Запрос добавления категории. Значение шифруется Rust до записи в SQLite.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryRequestDto {
    pub name: String,
}

/// Запрос переименования категории. ID не раскрывает её зашифрованное имя.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameCategoryRequestDto {
    pub id: String,
    pub name: String,
}

/// Удаление категории всегда требует целевую категорию для безопасного переноса записей.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCategoryRequestDto {
    pub id: String,
    pub reassign_to: String,
}

/// Переименование тега во всех связанных записях.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameTagRequestDto {
    pub id: String,
    pub name: String,
}

/// Удаление тега из всех связанных записей.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteTagRequestDto {
    pub id: String,
}

/// Тег глобального каталога после расшифрования в активной сессии.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagCatalogDto {
    pub id: String,
    pub name: String,
    pub text_color: String,
    pub background_color: String,
    pub border_color: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTagCatalogRequestDto {
    pub name: String,
    pub text_color: String,
    pub background_color: String,
    pub border_color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTagCatalogRequestDto {
    pub id: String,
    pub name: String,
    pub text_color: String,
    pub background_color: String,
    pub border_color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagCatalogIdRequestDto {
    pub id: String,
}

/// Настройки безопасности не содержат пользовательских секретов.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecuritySettingsDto {
    pub auto_lock_minutes: u16,
    pub lock_on_minimize: bool,
    pub clipboard_clear_seconds: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSecuritySettingsRequestDto {
    pub auto_lock_minutes: u16,
    pub lock_on_minimize: bool,
    pub clipboard_clear_seconds: u16,
}

/// Пароль резервной копии существует только на время команды и очищается через SecretString.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVaultBackupRequestDto {
    pub backup_password: crate::security::secure_memory::SecretString,
}

/// Строка буфера передаётся в Backend как секрет и не сериализуется обратно в UI.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopySensitiveTextRequestDto {
    pub text: crate::security::secure_memory::SecretString,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardCopyResultDto {
    pub clear_after_seconds: u16,
    pub ownership_guarded: bool,
}

// Настройки генератора приходят из UI как обычные параметры, без секретов.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePasswordRequestDto {
    pub length: usize,
    pub uppercase: bool,
    pub lowercase: bool,
    pub numbers: bool,
    pub symbols: bool,
}

// Результат генерации передаётся в UI только после получения случайных байтов ОС.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedPasswordDto {
    pub password: String,
    pub length: usize,
}

#[cfg(test)]
mod tests {
    use super::{
        AppInfoDto, GeneratePasswordRequestDto, GeneratedPasswordDto, VaultRuntimeStatusDto,
    };

    #[test]
    fn app_info_uses_camel_case_contract() {
        let dto = AppInfoDto {
            name: "Vaultix".to_owned(),
            version: "0.1.0".to_owned(),
            platform: "windows".to_owned(),
        };

        let value = serde_json::to_value(dto).expect("DTO serialization must succeed");

        assert_eq!(value["name"], "Vaultix");
        assert_eq!(value["version"], "0.1.0");
        assert_eq!(value["platform"], "windows");
    }

    #[test]
    fn vault_status_reports_uninitialized_storage() {
        let dto = VaultRuntimeStatusDto {
            exists: false,
            unlocked: false,
            storage_ready: false,
        };

        let value = serde_json::to_value(dto).expect("DTO serialization must succeed");

        assert_eq!(value["exists"], false);
        assert_eq!(value["unlocked"], false);
        assert_eq!(value["storageReady"], false);
    }

    #[test]
    fn generator_request_deserializes_camel_case_fields() {
        let value = serde_json::json!({
            "length": 24,
            "uppercase": true,
            "lowercase": true,
            "numbers": true,
            "symbols": false
        });

        let request: GeneratePasswordRequestDto =
            serde_json::from_value(value).expect("Generator request must deserialize");

        assert_eq!(request.length, 24);
        assert!(request.uppercase);
        assert!(request.lowercase);
        assert!(request.numbers);
        assert!(!request.symbols);
    }

    #[test]
    fn legacy_credential_payload_deserializes_without_icon_fields() {
        let value = serde_json::json!({
            "recordType": "login",
            "title": "Legacy entry",
            "username": "user@example.test",
            "password": "legacy-secret",
            "website": "https://example.test",
            "notes": "",
            "category": "Личные",
            "favorite": false
        });

        let payload: super::CredentialPayloadDto =
            serde_json::from_value(value).expect("Legacy credential must remain readable");

        assert_eq!(payload.icon, "");
        assert_eq!(payload.icon_url, "");
    }

    #[test]
    fn generated_password_serializes_expected_contract() {
        let dto = GeneratedPasswordDto {
            password: "A1example".to_owned(),
            length: 9,
        };

        let value = serde_json::to_value(dto).expect("Generator response must serialize");

        assert_eq!(value["password"], "A1example");
        assert_eq!(value["length"], 9);
    }
}
