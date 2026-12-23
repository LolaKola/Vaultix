import type { VaultEntryViewModel } from "$lib/types/vault";

export type CreateVaultEntryInput = Pick<
  VaultEntryViewModel,
  "title" | "username" | "website" | "category"
>;

type VaultState = {
  selectedEntryId: number;
  searchQuery: string;
  entries: VaultEntryViewModel[];
};

// Демонстрационные записи. Позже этот слой будет заменён вызовами Rust IPC.
export const vaultState = $state<VaultState>({
  selectedEntryId: 1,
  searchQuery: "",
  entries: [
    {
      id: 1,
      title: "GitHub",
      username: "developer@example.com",
      website: "https://github.com",
      category: "Работа",
      initials: "GH",
      color: "#8b91a7",
      favorite: true,
      updated: "Сегодня"
    },
    {
      id: 2,
      title: "Google",
      username: "user@gmail.com",
      website: "https://google.com",
      category: "Личные",
      initials: "G",
      color: "#5798ff",
      favorite: true,
      updated: "Вчера"
    },
    {
      id: 3,
      title: "Discord",
      username: "vaultix_user",
      website: "https://discord.com",
      category: "Социальные",
      initials: "D",
      color: "#7189ed",
      favorite: false,
      updated: "12 дек."
    },
    {
      id: 4,
      title: "Steam",
      username: "vaultix_player",
      website: "https://store.steampowered.com",
      category: "Игры",
      initials: "S",
      color: "#72a5cf",
      favorite: false,
      updated: "10 дек."
    },
    {
      id: 5,
      title: "Microsoft",
      username: "user@outlook.com",
      website: "https://account.microsoft.com",
      category: "Личные",
      initials: "M",
      color: "#42a5e8",
      favorite: false,
      updated: "8 дек."
    }
  ]
});

// Возвращаем производное значение через функцию: Svelte запрещает экспорт $derived из модуля.
export function getFavoriteCount(): number {
  return vaultState.entries.filter((entry) => entry.favorite).length;
}

// Переключаем избранное централизованно, не меняя исходный объект записи.
export function toggleFavorite(entryId: number): void {
  vaultState.entries = vaultState.entries.map((entry) =>
    entry.id === entryId
      ? { ...entry, favorite: !entry.favorite }
      : entry
  );
}

// Добавляем запись только в демонстрационную память интерфейса.
export function addDemoEntry(input: CreateVaultEntryInput): VaultEntryViewModel {
  const title = input.title.trim();
  const nextId =
    vaultState.entries.reduce((highest, entry) => Math.max(highest, entry.id), 0) + 1;

  const entry: VaultEntryViewModel = {
    id: nextId,
    title,
    username: input.username.trim(),
    website: input.website.trim() || "Не указан",
    category: input.category,
    initials: title.slice(0, 2).toUpperCase(),
    color: "#5798ff",
    favorite: false,
    updated: "Только что"
  };

  vaultState.entries = [...vaultState.entries, entry];
  vaultState.selectedEntryId = entry.id;

  return entry;
}
