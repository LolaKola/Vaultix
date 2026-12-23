<script lang="ts">
  import EntryList from "$lib/features/vault/EntryList.svelte";
  import EntryDetails from "$lib/features/vault/EntryDetails.svelte";
  import type { VaultEntryViewModel } from "$lib/types/vault";

  type Props = {
    entries: VaultEntryViewModel[];
    selectedEntryId?: number;
    searchQuery?: string;
    favoritesOnly?: boolean;
    onFavorite: (entryId: number) => void;
    onCopyUsername: () => void;
    onEdit: () => void;
    onAction: (action: string) => void;
    onFilter: () => void;
  };

  let {
    entries,
    selectedEntryId = $bindable(0),
    searchQuery = $bindable(""),
    favoritesOnly = false,
    onFavorite,
    onCopyUsername,
    onEdit,
    onAction,
    onFilter
  }: Props = $props();

  let selectedEntry = $derived(
    entries.find((entry) => entry.id === selectedEntryId) ?? entries[0]
  );
</script>

<div class="workspace-grid">
  <EntryList
    {entries}
    bind:selectedEntryId
    bind:searchQuery
    {favoritesOnly}
    {onFavorite}
    {onFilter}
  />

  <EntryDetails
    entry={selectedEntry}
    {onFavorite}
    {onCopyUsername}
    {onEdit}
    {onAction}
  />
</div>