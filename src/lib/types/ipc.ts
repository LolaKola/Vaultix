// Контракты Rust IPC. Все поля совпадают с DTO и serde(rename_all = "camelCase").
export type AppInfoDto = {
  name: string;
  version: string;
  platform: string;
};

export type VaultRuntimeStatusDto = {
  exists: boolean;
  unlocked: boolean;
  storageReady: boolean;
};

// Строки ошибок IPC не содержат секретов или содержимого записей.
export type IpcErrorDto = {
  command: string;
  message: string;
};
