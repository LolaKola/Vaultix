// Контракты Rust IPC. Имена полей совпадают с serde(rename_all = "camelCase").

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

export type SecuritySettingsDto = {
  autoLockMinutes: number;
  lockOnMinimize: boolean;
  clipboardClearSeconds: number;
};

export type ClipboardCopyResultDto = {
  clearAfterSeconds: number;
  ownershipGuarded: boolean;
};

export type CreateVaultRequestDto = {
  masterPassword: string;
  confirmMasterPassword: string;
};

export type CreateVaultBackupRequestDto = {
  backupPassword: string;
};

export type UnlockVaultRequestDto = {
  masterPassword: string;
};

export type CredentialRecordType =
  | "login"
  | "secure_note"
  | "wifi"
  | "ssh_api_key"
  | "bank_card"
  | "identity"
  | "license"
  | "server"
  | "passkey";

export type CredentialTagDto = {
  id: string;
  name: string;
  textColor: string;
  backgroundColor: string;
  borderColor: string;
};

export type CredentialTitleStyleDto = {
  bold: boolean;
  italic: boolean;
  underline: boolean;
  glow: boolean;
  color: string;
  background: string;
};

export type CredentialPayloadDto = {
  recordType: CredentialRecordType;
  title: string;
  username: string;
  password: string;
  website: string;
  notes: string;
  category: string;
  icon?: string;
  iconUrl?: string;
  iconColor?: string;
  tags: CredentialTagDto[];
  titleStyle: CredentialTitleStyleDto;
  favorite: boolean;
};

export type CredentialRecordDto = CredentialPayloadDto & {
  id: string;
  createdAt: number;
  updatedAt: number;
};

export type CredentialSummaryDto = {
  id: string;
  recordType: CredentialRecordType;
  title: string;
  username: string;
  website: string;
  category: string;
  icon: string;
  iconColor: string;
  favorite: boolean;
  createdAt: number;
  updatedAt: number;
};

export type SearchCredentialsRequestDto = {
  query: string;
};

export type CategoryDto = {
  id: string;
  name: string;
  createdAt: number;
  updatedAt: number;
};

export type CreateCategoryRequestDto = {
  name: string;
};

export type RenameCategoryRequestDto = {
  id: string;
  name: string;
};

export type DeleteCategoryRequestDto = {
  id: string;
  reassignTo: string;
};

export type TagCatalogDto = CredentialTagDto & { createdAt: number; updatedAt: number };
export type CreateTagCatalogRequestDto = Omit<TagCatalogDto, "id" | "createdAt" | "updatedAt">;
export type UpdateTagCatalogRequestDto = CredentialTagDto;
export type TagCatalogIdRequestDto = { id: string };

export type RenameTagRequestDto = { id: string; name: string };
export type DeleteTagRequestDto = { id: string };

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

export type IpcErrorDto = {
  command: string;
  message: string;
};
