import type { VaultEntryViewModel } from "$lib/types/vault";

type VaultState = {
  selectedEntryId: string;
  searchQuery: string;
  entries: VaultEntryViewModel[];
};

// В памяти UI остаются только записи, полученные из активной сессии Rust Backend.
export const vaultState = $state<VaultState>({
  selectedEntryId: "",
  searchQuery: "",
  entries: []
});

export function getFavoriteCount(): number {
  return vaultState.entries.filter((entry) => entry.favorite).length;
}

export function setVaultEntries(entries: VaultEntryViewModel[]): void {
  vaultState.entries = entries;
  if (!entries.some((entry) => entry.id === vaultState.selectedEntryId)) {
    vaultState.selectedEntryId = entries[0]?.id ?? "";
  }
}

export function upsertVaultEntry(entry: VaultEntryViewModel): void {
  const index = vaultState.entries.findIndex((candidate) => candidate.id === entry.id);
  if (index < 0) {
    vaultState.entries = [entry, ...vaultState.entries];
  } else {
    vaultState.entries = vaultState.entries.map((candidate) =>
      candidate.id === entry.id ? entry : candidate
    );
  }
  vaultState.selectedEntryId = entry.id;
}

export function removeVaultEntryFromState(entryId: string): void {
  vaultState.entries = vaultState.entries.filter((entry) => entry.id !== entryId);
  if (vaultState.selectedEntryId === entryId) {
    vaultState.selectedEntryId = vaultState.entries[0]?.id ?? "";
  }
}
