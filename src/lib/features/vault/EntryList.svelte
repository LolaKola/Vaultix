<script lang="ts">
  import type { VaultEntryViewModel } from "$lib/types/vault";
  import CredentialIcon from "$lib/components/vault/CredentialIcon.svelte";
  import SearchInput from "$lib/components/ui/SearchInput.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";

  type Props = {
    entries: VaultEntryViewModel[];
    selectedEntryId?: string;
    searchQuery?: string;
    favoritesOnly?: boolean;
    onFavorite: (entryId: string) => void;
    onRenameTag: (id: string, name: string) => void;
    onDeleteTag: (id: string) => void;
  };

  let {
    entries,
    selectedEntryId = $bindable(""),
    searchQuery = $bindable(""),
    favoritesOnly = false,
    onFavorite,
    onRenameTag,
    onDeleteTag
  }: Props = $props();

  // Каталог строится из расшифрованных записей и не дублирует имена тегов.
  let selectedTagName = $state("all");
  let showTagFilter = $state(false);
  let editingTagId = $state("");
  let editingTagName = $state("");
  let availableTags = $derived.by(() => {
    const tags = new Map<string, string>();
    for (const entry of entries) {
      for (const tag of entry.tags ?? []) {
        const normalized = tag.name.trim().toLocaleLowerCase();
        if (normalized && !tags.has(normalized)) tags.set(normalized, tag.name.trim());
      }
    }
    return Array.from(tags, ([value, label]) => ({ value, label }))
      .sort((left, right) => left.label.localeCompare(right.label, "ru"));
  });

  let activeTag = $derived(availableTags.find((tag) => tag.value === selectedTagName));

  let filteredEntries = $derived.by(() => {
    const query = searchQuery.trim().toLowerCase();

    return entries.filter((entry) => {
      const matchesSearch =
        !query ||
        entry.title.toLowerCase().includes(query) ||
        entry.username.toLowerCase().includes(query) ||
        entry.website.toLowerCase().includes(query) ||
        entry.category.toLowerCase().includes(query);

      const matchesTag = selectedTagName === "all" ||
        (entry.tags ?? []).some((tag) => tag.name.toLocaleLowerCase() === selectedTagName);
      return matchesSearch && matchesTag && (!favoritesOnly || entry.favorite);
    });
  });

  function selectEntry(entryId: string): void {
    selectedEntryId = entryId;
  }

  function categoryClass(category: string): string {
    if (category === "Работа") return "work";
    if (category === "Личные") return "personal";
    if (category === "Игры") return "games";
    return "social";
  }
</script>

<section class="entries-panel">
  <div class="panel-heading">
    <div>
      <h2>{favoritesOnly ? "Избранные записи" : "Ваши записи"}</h2>
      <p>Управляйте своими учётными данными</p>
    </div>
    <div class="panel-tools">
      <SearchInput bind:value={searchQuery} placeholder="Поиск..." ariaLabel="Поиск записей" shortcut="⌘ K" class="search-box"/>
      <Tooltip text="Показать фильтрацию по тегам">
        <IconButton class="icon-button filter-button" title="Фильтр" ariaLabel="Фильтр записей" onclick={() => showTagFilter = !showTagFilter}>
          <svg viewBox="0 0 24 24"><path d="M4 7h16M7 12h10m-7 5h4"/></svg>
        </IconButton>
      </Tooltip>
      {#if showTagFilter && availableTags.length > 0}
        <select class="tag-filter-select" bind:value={selectedTagName} aria-label="Фильтр по тегам">
          <option value="all">Все теги</option>
          {#each availableTags as tag (tag.value)}
            <option value={tag.value}>{tag.label}</option>
          {/each}
        </select>
        {#if selectedTagName !== "all"}
          {#if activeTag}
            <button type="button" class="tag-manage-button" onclick={() => { editingTagId = entries.flatMap((entry) => entry.tags ?? []).find((tag) => tag.name.toLocaleLowerCase() === selectedTagName)?.id ?? ""; editingTagName = activeTag.label; }}>Переименовать</button>
            <button type="button" class="tag-manage-button danger" onclick={() => { const id = entries.flatMap((entry) => entry.tags ?? []).find((tag) => tag.name.toLocaleLowerCase() === selectedTagName)?.id; if (id) onDeleteTag(id); selectedTagName = "all"; }}>Удалить</button>
          {/if}
        {/if}
      {/if}
      {#if editingTagId}
        <form class="tag-rename-form" onsubmit={(event) => { event.preventDefault(); if (editingTagName.trim()) onRenameTag(editingTagId, editingTagName.trim()); editingTagId = ""; }}>
          <input aria-label="Новое имя тега" maxlength="32" bind:value={editingTagName}/>
          <button type="submit">Сохранить</button>
          <button type="button" onclick={() => editingTagId = ""}>Отмена</button>
        </form>
      {/if}
    </div>
  </div>

  <div class="entries-table">
    <div class="table-header">
      <span>НАЗВАНИЕ</span><span>КАТЕГОРИЯ</span><span>ОБНОВЛЕНО</span><span></span>
    </div>

    {#each filteredEntries as entry (entry.id)}
      <div class={`entry-row ${selectedEntryId === entry.id ? "selected" : ""}`}>
        <button type="button" class="entry-select" aria-pressed={selectedEntryId === entry.id} onclick={() => selectEntry(entry.id)}>
          <span class="entry-name">
            <CredentialIcon class="entry-logo" icon={entry.icon ?? ""} iconUrl={entry.displayIconUrl || entry.iconUrl || ""} initials={entry.initials} color={entry.color} iconColor={entry.iconColor ?? "#f4f7fb"}/>
            <span class="entry-text">
              <strong class="entry-title" style:color={entry.titleStyle?.color === "#f4f7fb" ? "var(--vx-text)" : entry.titleStyle?.color ?? "var(--vx-text)"} style:background-color={entry.titleStyle?.background === "#1b2432" ? "transparent" : entry.titleStyle?.background ?? "transparent"} style:font-weight={entry.titleStyle?.bold ? "700" : "600"} style:font-style={entry.titleStyle?.italic ? "italic" : "normal"} style:text-decoration={entry.titleStyle?.underline ? "underline" : "none"} style:text-shadow={entry.titleStyle?.glow ? `0 0 7px ${entry.titleStyle.color}, 0 0 13px ${entry.titleStyle.color}` : "none"}>{entry.title}</strong>
              <small>{entry.username}</small>
              {#if entry.tags?.length}
                <span class="entry-tags">
                  {#each entry.tags as tag (tag.id)}
                    <span style:color={tag.textColor} style:background-color={tag.backgroundColor} style:border-color={tag.borderColor}>{tag.name}</span>
                  {/each}
                </span>
              {/if}
            </span>
          </span>
          <span class="entry-category">
            <span class={`category-dot ${categoryClass(entry.category)}`}></span>
            {entry.category}
          </span>
          <span class="entry-date">{entry.updated}</span>
        </button>

        <span class="entry-actions">
          <button
            type="button"
            class={`mini-action ${entry.favorite ? "favorite-active" : ""}`}
            title={entry.favorite ? "Убрать из избранного" : "Добавить в избранное"}
            aria-label={entry.favorite ? "Убрать из избранного" : "Добавить в избранное"}
            aria-pressed={entry.favorite}
            onclick={() => onFavorite(entry.id)}
          >
            <svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
          </button>
        </span>
      </div>
    {/each}

    {#if filteredEntries.length === 0}
      <div class="empty-state">
        <div class="empty-icon"><svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="m16 16 4 4"/></svg></div>
        <strong>Ничего не найдено</strong>
        <span>Попробуйте изменить поисковый запрос.</span>
      </div>
    {/if}
  </div>

  <div class="table-footer">
    <span>Показано <strong>{filteredEntries.length}</strong> из {entries.length} записей</span>
    <span class="sync-label"><span></span> Зашифрованное хранилище</span>
  </div>
</section>

<style>
  .entry-tags { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 4px; }
  .entry-tags span { width: fit-content; padding: 2px 6px; border: 1px solid; border-radius: 999px; font-size: 8px; line-height: 1.4; }
  .tag-filter-select { max-width: 150px; min-width: 100px; height: 32px; padding: 0 8px; border: 1px solid var(--vx-border); border-radius: 7px; color: var(--vx-text-secondary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 10px; }
  .tag-manage-button, .tag-rename-form button { border: 1px solid var(--vx-border); border-radius: 6px; padding: 5px 8px; color: var(--vx-text-secondary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 10px; cursor: pointer; }
  .tag-manage-button.danger { color: #ef7777; }
  .tag-rename-form { display: flex; gap: 5px; align-items: center; }
  .tag-rename-form input { width: 110px; min-width: 0; height: 28px; border: 1px solid var(--vx-border); border-radius: 6px; padding: 0 6px; color: var(--vx-text-primary); background: var(--vx-panel, #1a202a); }
</style>