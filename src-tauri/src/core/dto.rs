use serde::{Deserialize, Serialize};

// Публичная информация приложения. Секреты и пользовательские данные сюда не попадают.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub name: String,
    pub version: String,
    pub platform: String,
}

// Отражает реальное состояние текущего Backend: хранилище пока не создано.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultRuntimeStatusDto {
    pub exists: bool,
    pub unlocked: bool,
    pub storage_ready: bool,
}

/// Запрос создания хранилища.
/// Пароли не сериализуются обратно во Frontend и не сохраняются в БД.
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

// Результат генерации передаётся в UI только после успешного получения случайных байтов ОС.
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
