import type {
  CredentialPayloadDto,
  CredentialRecordDto
} from "$lib/types/ipc";
import type { VaultEntryViewModel } from "$lib/types/vault";
import {
  createCredential,
  deleteCredential,
  getCredential,
  listCredentials,
  updateCredential
} from "$lib/services/commands";

function getWebsiteFaviconUrl(value: string): string {
  const trimmed = value.trim();
  if (!trimmed) return "";
  const candidate = /^https?:\/\//i.test(trimmed) ? trimmed : `https://${trimmed}`;

  try {
    const parsed = new URL(candidate);
    if (
      (parsed.protocol !== "https:" && parsed.protocol !== "http:") ||
      parsed.username ||
      parsed.password
    ) return "";
    return new URL("/favicon.ico", parsed.origin).toString();
  } catch {
    return "";
  }
}

function toViewModel(record: CredentialRecordDto): VaultEntryViewModel {
  const title = record.title.trim();
  const palette: Record<string, string> = {
    login: "#5798ff",
    secure_note: "#a58be8",
    wifi: "#42b89c",
    ssh_api_key: "#d59a53",
    bank_card: "#d47f91",
    identity: "#58a6b8",
    license: "#8c9bb0",
    server: "#6f91c9",
    passkey: "#71b58a"
  };

  return {
    ...record,
    initials: title.slice(0, 2).toUpperCase(),
    color: palette[record.recordType] ?? "#5798ff",
    displayIconUrl: record.iconUrl || getWebsiteFaviconUrl(record.website),
    updated: new Date(record.updatedAt * 1000).toLocaleString()
  };
}

export async function loadVaultEntries(query = ""): Promise<VaultEntryViewModel[]> {
  const records = await listCredentials(query);
  return records.map(toViewModel);
}

export async function loadVaultEntry(id: string): Promise<VaultEntryViewModel> {
  return toViewModel(await getCredential(id));
}

export async function createVaultEntry(
  payload: CredentialPayloadDto
): Promise<VaultEntryViewModel> {
  return toViewModel(await createCredential(payload));
}

export async function updateVaultEntry(
  id: string,
  payload: CredentialPayloadDto
): Promise<VaultEntryViewModel> {
  return toViewModel(await updateCredential(id, payload));
}

export function removeVaultEntry(id: string): Promise<void> {
  return deleteCredential(id);
}
