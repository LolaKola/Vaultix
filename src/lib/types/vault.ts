import type { CredentialPayloadDto, CredentialRecordType } from "$lib/types/ipc";

// Представление расшифрованной записи в интерфейсе.
// Секретные поля существуют в памяти только пока Vault разблокирован.
export type VaultEntryViewModel = CredentialPayloadDto & {
  id: string;
  createdAt: number;
  updatedAt: number;
  initials: string;
  color: string;
  displayIconUrl?: string;
  updated: string;
};

export type CreateVaultEntryInput = CredentialPayloadDto;

export const CREDENTIAL_TYPE_LABELS: Record<CredentialRecordType, string> = {
  login: "Учётная запись",
  secure_note: "Защищённая заметка",
  wifi: "Wi-Fi",
  ssh_api_key: "SSH / API Key",
  bank_card: "Банковская карта",
  identity: "Личные данные",
  license: "Лицензия / Software Key",
  server: "Сервер / RDP",
  passkey: "Passkey"
};
