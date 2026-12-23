<script lang="ts">
  import EntryList from "$lib/features/vault/EntryList.svelte";
  import EntryDetails from "$lib/features/vault/EntryDetails.svelte";
  import type { VaultEntryViewModel } from "$lib/types/vault";

  type Props = {
    entries: VaultEntryViewModel[];
    selectedEntryId?: string;
    searchQuery?: string;
    favoritesOnly?: boolean;
    onFavorite: (entryId: string) => void;
    onCopyUsername: () => void;
    onCopyPassword: () => void;
    onEdit: () => void;
    onAction: (action: string) => void;
    onFilter: () => void;
  };

  let {
    entries,
    selectedEntryId = $bindable(""),
    searchQuery = $bindable(""),
    favoritesOnly = false,
    onFavorite,
    onCopyUsername,
    onCopyPassword,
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
    {onCopyPassword}
    {onEdit}
    {onAction}
  />
</div>