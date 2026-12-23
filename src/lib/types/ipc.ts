// Контракты Rust IPC.
// Все поля совпадают с DTO и serde(rename_all = "camelCase").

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

export type CreateVaultRequestDto = {
  masterPassword: string;
  confirmMasterPassword: string;
};

export type UnlockVaultRequestDto = {
  masterPassword: string;
};

export type GeneratePasswordRequestDto = {
  length: number;
  uppercase: boolean;
  lowercase: boolean;
  numbers: boolean;
  symbols: boolean;
};

export type GeneratedPasswordDto = {
  password: string;
  length: number;
};

// Строки ошибок IPC не содержат секретов или содержимого записей.
export type IpcErrorDto = {
  command: string;
  message: string;
};