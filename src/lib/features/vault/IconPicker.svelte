<script lang="ts">
  import { onMount } from "svelte";
  import IconGlyph from "$lib/components/vault/IconGlyph.svelte";
  import {
    BUILT_IN_ICON_ITEMS,
    ICON_CATEGORIES,
    isSupportedIconId,
    type IconCatalogItem
  } from "$lib/features/vault/icon-catalog";

  type CustomIcon = { id: string; label: string; keywords: string; kind: "emoji" | "lucide" };
  type CustomIconPack = { id: string; name: string; icons: CustomIcon[] };
  type Props = { value: string; iconColor?: string; onChange: (value: string) => void };

  let { value, iconColor = "#f4f7fb", onChange }: Props = $props();
  let query = $state("");
  let category = $state("Все");
  let favoritesOnly = $state(false);
  let favoriteIcons = $state<string[]>([]);
  let customPacks = $state<CustomIconPack[]>([]);
  let selectedPackId = $state("");
  let newPackName = $state("");
  let newIconValue = $state("");
  let newIconLabel = $state("");
  let importError = $state("");
  let storageLoaded = $state(false);

  let selectedPack = $derived(customPacks.find((pack) => pack.id === selectedPackId));
  let customItems = $derived.by(() => customPacks.flatMap((pack) =>
    pack.icons.map((icon) => ({
      ...icon,
      category: pack.name,
      packId: pack.id,
      packName: pack.name
    }))
  ));

  let visibleIcons = $derived.by(() => {
    const normalized = query.trim().toLocaleLowerCase();
    let source: Array<IconCatalogItem & { packId?: string; packName?: string }>;
    if (favoritesOnly) {
      const byId = new Map([...BUILT_IN_ICON_ITEMS, ...customItems].map((item) => [item.id, item]));
      source = favoriteIcons.map((id) => byId.get(id)).filter((item): item is IconCatalogItem & { packId?: string; packName?: string } => Boolean(item));
    } else if (category === "Наборы") {
      source = selectedPack
        ? selectedPack.icons.map((icon) => ({ ...icon, category: selectedPack.name, packId: selectedPack.id, packName: selectedPack.name }))
        : customItems;
    } else if (category === "Все") {
      source = [...BUILT_IN_ICON_ITEMS, ...customItems];
    } else {
      source = BUILT_IN_ICON_ITEMS.filter((item) => item.category === category);
    }

    return source.filter((item) => {
      if (!normalized) return true;
      return `${item.id} ${item.label} ${item.keywords} ${item.category}`
        .toLocaleLowerCase().includes(normalized);
    });
  });

  function isSafeLabel(value: string): boolean {
    return value.trim().length > 0 && value.trim().length <= 48 && !/[<>\u0000-\u001f]/.test(value);
  }

  function isSafeCustomIcon(value: string): boolean {
    const normalized = value.trim();
    if (isSupportedIconId(normalized)) return true;
    return normalized.length > 0
      && normalized.length <= 16
      && !/[<>\u0000-\u001f]/.test(normalized)
      && !normalized.startsWith("lucide:");
  }

  function normalizePack(value: unknown): CustomIconPack | null {
    if (!value || typeof value !== "object") return null;
    const candidate = value as Record<string, unknown>;
    if (typeof candidate.name !== "string" || !isSafeLabel(candidate.name) || !Array.isArray(candidate.icons)) return null;
    const icons: CustomIcon[] = [];
    for (const rawIcon of candidate.icons.slice(0, 100)) {
      if (!rawIcon || typeof rawIcon !== "object") continue;
      const item = rawIcon as Record<string, unknown>;
      if (typeof item.id !== "string" || !isSafeCustomIcon(item.id)) continue;
      const label = typeof item.label === "string" && isSafeLabel(item.label) ? item.label.trim() : item.id;
      const keywords = typeof item.keywords === "string" ? item.keywords.slice(0, 160) : "";
      if (!icons.some((icon) => icon.id === item.id)) {
        icons.push({ id: item.id, label, keywords, kind: isSupportedIconId(item.id) && item.id.startsWith("lucide:") ? "lucide" : "emoji" });
      }
    }
    return {
      id: typeof candidate.id === "string" && /^[a-zA-Z0-9_-]{1,64}$/.test(candidate.id) ? candidate.id : `pack-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
      name: candidate.name.trim(),
      icons
    };
  }

  onMount(() => {
    try {
      const storedPacks = localStorage.getItem("vaultix.icon-packs.v1");
      if (storedPacks) {
        const parsed: unknown = JSON.parse(storedPacks);
        if (parsed && typeof parsed === "object" && Array.isArray((parsed as { packs?: unknown }).packs)) {
          customPacks = (parsed as { packs: unknown[] }).packs
            .slice(0, 10)
            .map(normalizePack)
            .filter((pack): pack is CustomIconPack => pack !== null);
        }
      }
    } catch {
      customPacks = [];
    }

    try {
      const storedFavorites = localStorage.getItem("vaultix.favorite-icons.v1");
      if (storedFavorites) {
        const parsed: unknown = JSON.parse(storedFavorites);
        if (Array.isArray(parsed) && parsed.every((item) => typeof item === "string")) {
          favoriteIcons = [...new Set(parsed.filter((id) =>
            isSupportedIconId(id) || customPacks.some((pack) => pack.icons.some((icon) => icon.id === id))
          ))].slice(0, 200);
        }
      }
    } catch {
      favoriteIcons = [];
    }
    storageLoaded = true;
  });

  $effect(() => {
    if (!storageLoaded) return;
    try {
      localStorage.setItem("vaultix.favorite-icons.v1", JSON.stringify(favoriteIcons));
      localStorage.setItem("vaultix.icon-packs.v1", JSON.stringify({ version: 1, packs: customPacks }));
    } catch {
      // Если браузерное хранилище недоступно, текущая сессия продолжает работать.
    }
  });

  function toggleFavorite(iconId: string): void {
    favoriteIcons = favoriteIcons.includes(iconId)
      ? favoriteIcons.filter((item) => item !== iconId)
      : [...favoriteIcons, iconId].slice(-200);
  }

  function createPack(): void {
    const name = newPackName.trim();
    if (!isSafeLabel(name) || customPacks.length >= 10) return;
    const pack: CustomIconPack = {
      id: `pack-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
      name,
      icons: []
    };
    customPacks = [...customPacks, pack];
    selectedPackId = pack.id;
    category = "Наборы";
    newPackName = "";
    importError = "";
  }

  function addCustomIcon(): void {
    const iconId = newIconValue.trim();
    const label = newIconLabel.trim() || iconId;
    if (!selectedPack || !isSafeCustomIcon(iconId) || !isSafeLabel(label)) return;
    if (selectedPack.icons.some((icon) => icon.id === iconId) || selectedPack.icons.length >= 100) return;
    const nextPack = {
      ...selectedPack,
      icons: [...selectedPack.icons, {
        id: iconId,
        label,
        keywords: `${label} ${iconId}`,
        kind: isSupportedIconId(iconId) && iconId.startsWith("lucide:") ? "lucide" as const : "emoji" as const
      }]
    };
    customPacks = customPacks.map((pack) => pack.id === nextPack.id ? nextPack : pack);
    newIconValue = "";
    newIconLabel = "";
    importError = "";
  }

  function removeCustomIcon(iconId: string): void {
    if (!selectedPack) return;
    customPacks = customPacks.map((pack) => pack.id === selectedPack.id
      ? { ...pack, icons: pack.icons.filter((icon) => icon.id !== iconId) }
      : pack);
    if (!customPacks.some((pack) => pack.icons.some((icon) => icon.id === iconId))) {
      favoriteIcons = favoriteIcons.filter((id) => id !== iconId);
    }
  }

  function removePack(): void {
    if (!selectedPack || !window.confirm(`Удалить набор «${selectedPack.name}»?`)) return;
    const removedIds = selectedPack.icons.map((icon) => icon.id);
    customPacks = customPacks.filter((pack) => pack.id !== selectedPack.id);
    favoriteIcons = favoriteIcons.filter((id) => !removedIds.includes(id) || BUILT_IN_ICON_ITEMS.some((item) => item.id === id));
    selectedPackId = "";
  }

  function exportPack(): void {
    if (!selectedPack) return;
    const blob = new Blob([JSON.stringify({ version: 1, packs: [selectedPack] }, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = `vaultix-icons-${selectedPack.name.replace(/[^\p{L}\p{N}-]+/gu, "-").slice(0, 32) || "pack"}.json`;
    anchor.click();
    URL.revokeObjectURL(url);
  }

  async function importPacks(event: Event): Promise<void> {
    const input = event.currentTarget;
    if (!(input instanceof HTMLInputElement) || !input.files?.[0]) return;
    try {
      const parsed: unknown = JSON.parse(await input.files[0].text());
      if (!parsed || typeof parsed !== "object" || !Array.isArray((parsed as { packs?: unknown }).packs)) {
        throw new Error("Файл не содержит наборы Vaultix");
      }
      const imported = (parsed as { packs: unknown[] }).packs
        .slice(0, 10)
        .map(normalizePack)
        .filter((pack): pack is CustomIconPack => pack !== null);
      if (imported.length === 0) throw new Error("В файле нет корректных наборов иконок");
      const merged = [...customPacks];
      for (const pack of imported) {
        if (merged.length >= 10) break;
        const uniqueId = merged.some((existing) => existing.id === pack.id)
          ? `${pack.id}-${Date.now().toString(36)}`
          : pack.id;
        merged.push({ ...pack, id: uniqueId });
      }
      customPacks = merged;
      selectedPackId = merged[merged.length - 1]?.id ?? "";
      category = "Наборы";
      importError = "";
    } catch (error) {
      importError = error instanceof Error ? error.message : "Не удалось импортировать набор";
    } finally {
      input.value = "";
    }
  }
</script>

<div class="icon-picker">
  <div class="picker-toolbar">
    <input bind:value={query} type="search" maxlength="64" placeholder="Поиск: пароль, банк, email, lock..." aria-label="Поиск иконок по названию или назначению"/>
    <button type="button" class={{ active: favoritesOnly }} aria-pressed={favoritesOnly} onclick={() => favoritesOnly = !favoritesOnly}>
      ★ Избранное ({favoriteIcons.length})
    </button>
  </div>

  <div class="picker-categories" role="group" aria-label="Категории иконок">
    {#each [...ICON_CATEGORIES, "Наборы"] as item (item)}
      <button type="button" class={{ active: category === item && !favoritesOnly }} aria-pressed={category === item && !favoritesOnly} onclick={() => { category = item; favoritesOnly = false; if (item !== "Наборы") selectedPackId = ""; }}>{item}</button>
    {/each}
  </div>

  {#if category === "Наборы" && !favoritesOnly}
    <div class="pack-manager">
      <div class="pack-create">
        <input bind:value={newPackName} maxlength="48" placeholder="Название нового набора" aria-label="Название нового набора"/>
        <button type="button" disabled={!newPackName.trim() || customPacks.length >= 10} onclick={createPack}>Создать набор</button>
      </div>
      {#if customPacks.length > 0}
        <div class="pack-list">
          {#each customPacks as pack (pack.id)}
            <button type="button" class={{ active: selectedPackId === pack.id }} aria-pressed={selectedPackId === pack.id} onclick={() => selectedPackId = pack.id}>{pack.name} ({pack.icons.length})</button>
          {/each}
        </div>
      {/if}
      {#if selectedPack}
        <div class="pack-tools">
          <input bind:value={newIconValue} maxlength="64" placeholder="Emoji или lucide:lock-keyhole" aria-label="Идентификатор пользовательской иконки"/>
          <input bind:value={newIconLabel} maxlength="48" placeholder="Название (необязательно)" aria-label="Название пользовательской иконки"/>
          <button type="button" disabled={!newIconValue.trim() || selectedPack.icons.length >= 100} onclick={addCustomIcon}>Добавить</button>
          <button type="button" onclick={exportPack}>Экспорт JSON</button>
          <button type="button" class="danger" onclick={removePack}>Удалить набор</button>
        </div>
      {/if}
      <label class="import-control">
        Импорт набора JSON
        <input type="file" accept="application/json,.json" onchange={importPacks}/>
      </label>
      {#if importError}<p class="picker-error" role="alert">{importError}</p>{/if}
    </div>
  {/if}

  <div class="picker-meta">
    <span>{visibleIcons.length} иконок</span>
    <span>{favoritesOnly ? "Избранное" : category === "Наборы" ? selectedPack?.name ?? "Пользовательские наборы" : category}</span>
  </div>

  <div class="picker-grid" role="group" aria-label="Доступные иконки">
    {#each visibleIcons as icon (icon.id + (icon.packId ?? ""))}
      <div class="picker-item">
        <button type="button" class={{ selected: value === icon.id }} aria-label={"Выбрать иконку " + icon.label} title={icon.label + " · " + icon.id} aria-pressed={value === icon.id} onclick={() => onChange(icon.id)}>
          <IconGlyph icon={icon.id} color={iconColor} size={23}/>
        </button>
        <button type="button" class={{ "favorite-toggle": true, favorited: favoriteIcons.includes(icon.id) }} aria-label={favoriteIcons.includes(icon.id) ? "Убрать из избранного" : "Добавить в избранное"} aria-pressed={favoriteIcons.includes(icon.id)} onclick={() => toggleFavorite(icon.id)}>★</button>
        {#if category === "Наборы" && !favoritesOnly && selectedPack}
          <button type="button" class="remove-icon" aria-label="Удалить иконку из набора" title="Удалить из набора" onclick={() => removeCustomIcon(icon.id)}>×</button>
        {/if}
        <span class="picker-item-label">{icon.label}</span>
      </div>
    {/each}
    {#if visibleIcons.length === 0}
      <p class="picker-empty">{favoritesOnly ? "Избранных иконок пока нет." : "Иконки не найдены. Измените запрос или категорию."}</p>
    {/if}
  </div>
</div>

<style>
  .icon-picker { display: grid; gap: 9px; }
  .picker-toolbar { display: flex; gap: 8px; }
  .picker-toolbar input, .pack-create input, .pack-tools input { min-width: 0; flex: 1; height: 34px; padding: 0 10px; border: 1px solid var(--vx-border); border-radius: 7px; color: var(--vx-text-primary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 11px; }
  .picker-toolbar button, .picker-categories button, .pack-manager button, .import-control { border: 1px solid var(--vx-border); border-radius: 7px; padding: 6px 9px; color: var(--vx-text-secondary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 10px; cursor: pointer; }
  .picker-toolbar button.active, .picker-categories button.active, .pack-manager button.active { border-color: var(--vx-accent); color: var(--vx-text); background: rgba(87,152,255,.14); }
  .picker-toolbar button:disabled, .pack-manager button:disabled { opacity: .45; cursor: not-allowed; }
  .picker-categories, .pack-list { display: flex; flex-wrap: wrap; gap: 5px; }
  .pack-manager { display: grid; gap: 7px; padding: 8px; border: 1px solid var(--vx-border); border-radius: 8px; background: rgba(255,255,255,.02); }
  .pack-create, .pack-tools { display: flex; flex-wrap: wrap; gap: 6px; }
  .pack-tools input { flex: 1 1 130px; }
  .pack-manager button.danger { color: #ef7777; }
  .import-control { display: inline-flex; width: fit-content; align-items: center; gap: 8px; }
  .import-control input { max-width: 170px; font-size: 9px; }
  .picker-error { margin: 0; color: #ef7777; font-size: 10px; }
  .picker-meta { display: flex; justify-content: space-between; gap: 8px; color: var(--vx-text-muted); font-size: 9px; }
  .picker-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(54px, 1fr)); gap: 7px; max-height: 270px; overflow: auto; padding: 1px; }
  .picker-item { position: relative; display: grid; justify-items: center; gap: 3px; min-width: 0; }
  .picker-item > button:first-child { display: grid; width: 100%; aspect-ratio: 1; place-items: center; border: 1px solid var(--vx-border); border-radius: 8px; color: var(--vx-text); background: rgba(255,255,255,.025); cursor: pointer; }
  .picker-item > button:first-child.selected { border-color: var(--vx-accent); background: rgba(87,152,255,.16); box-shadow: 0 0 0 1px var(--vx-accent); }
  .favorite-toggle { position: absolute; top: 1px; right: 2px; padding: 0; border: 0; color: #788394; background: transparent; font-size: 10px; cursor: pointer; }
  .favorite-toggle.favorited { color: #f5c451; }
  .remove-icon { position: absolute; top: 1px; left: 2px; padding: 0 3px; border: 0; color: #ef7777; background: transparent; font-size: 12px; cursor: pointer; }
  .picker-item-label { width: 100%; overflow: hidden; color: var(--vx-text-muted); font-size: 8px; text-align: center; text-overflow: ellipsis; white-space: nowrap; }
  .picker-empty { grid-column: 1 / -1; margin: 4px; color: var(--vx-text-muted); font-size: 10px; }
</style>
