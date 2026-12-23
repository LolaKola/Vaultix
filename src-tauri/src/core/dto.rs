use serde::Serialize;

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

#[cfg(test)]
mod tests {
    use super::{AppInfoDto, VaultRuntimeStatusDto};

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
}
