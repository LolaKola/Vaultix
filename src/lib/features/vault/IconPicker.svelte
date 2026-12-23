<script lang="ts">
  import { onMount } from "svelte";

  type Props = {
    value: string;
    onChange: (value: string) => void;
  };

  let { value, onChange }: Props = $props();
  let query = $state("");
  let category = $state("Все");
  let favoritesOnly = $state(false);
  let favoriteIcons = $state<string[]>([]);
  let favoritesLoaded = $state(false);

  const groups = [
    { name: "Аккаунты", icons: ["🌐", "🔐", "🔑", "📧", "🗝️", "🛡️", "👤", "🪪", "🧑‍💻", "🔒", "🧩", "🪪"] },
    { name: "Финансы", icons: ["💳", "🏦", "💰", "💵", "🪙", "📈", "🧾", "💎"] },
    { name: "Устройства", icons: ["📱", "🖥️", "💻", "⌚", "📡", "🖨️", "🎧", "📷"] },
    { name: "Работа", icons: ["💼", "📁", "📝", "📊", "📚", "📌", "🗂️", "📎"] },
    { name: "Сервисы", icons: ["☁️", "🛒", "🎮", "🎵", "🏠", "🚀", "🔧", "🌍"] },
    { name: "Прочее", icons: ["⭐", "❤️", "⚡", "🔥", "🎯", "🔔", "🧠", "🧰"] }
  ];
  const categories = ["Все", ...groups.map((group) => group.name)];

  let visibleIcons = $derived.by(() => {
    const normalized = query.trim().toLocaleLowerCase();
    const source = favoritesOnly
      ? favoriteIcons
      : category === "Все"
        ? groups.flatMap((group) => group.icons)
        : groups.find((group) => group.name === category)?.icons ?? [];

    return [...new Set(source)].filter((icon) => !normalized || icon.toLocaleLowerCase().includes(normalized));
  });

  onMount(() => {
    try {
      const stored = localStorage.getItem("vaultix.favorite-icons.v1");
      if (stored) {
        const parsed: unknown = JSON.parse(stored);
        if (Array.isArray(parsed) && parsed.every((item) => typeof item === "string")) {
          favoriteIcons = parsed.slice(0, 100);
        }
      }
    } catch {
      // Повреждённые локальные настройки не должны мешать работе менеджера паролей.
      favoriteIcons = [];
    }
    favoritesLoaded = true;
  });

  $effect(() => {
    if (!favoritesLoaded) return;
    try {
      localStorage.setItem("vaultix.favorite-icons.v1", JSON.stringify(favoriteIcons));
    } catch {
      // При недоступном хранилище избранное остаётся доступным до закрытия окна.
    }
  });

  function toggleFavorite(icon: string): void {
    favoriteIcons = favoriteIcons.includes(icon)
      ? favoriteIcons.filter((item) => item !== icon)
      : [...favoriteIcons, icon].slice(-100);
  }
</script>

<div class="icon-picker">
  <div class="picker-toolbar">
    <input bind:value={query} type="search" maxlength="32" placeholder="Найти иконку..." aria-label="Поиск иконок"/>
    <button type="button" class:active={favoritesOnly} aria-pressed={favoritesOnly} onclick={() => { favoritesOnly = !favoritesOnly; category = "Все"; }}>
      ★ Избранное ({favoriteIcons.length})
    </button>
  </div>
  {#if !favoritesOnly}
    <div class="picker-categories" role="group" aria-label="Категории иконок">
      {#each categories as item (item)}
        <button type="button" class:active={category === item} aria-pressed={category === item} onclick={() => category = item}>{item}</button>
      {/each}
    </div>
  {/if}
  <div class="picker-grid" role="group" aria-label="Доступные иконки">
    {#each visibleIcons as icon (icon)}
      <div class="picker-item">
        <button type="button" class:selected={value === icon} aria-label={`Выбрать ${icon}`} aria-pressed={value === icon} onclick={() => onChange(icon)}>{icon}</button>
        <button type="button" class="favorite-toggle" class:favorited={favoriteIcons.includes(icon)} aria-label={favoriteIcons.includes(icon) ? `Убрать ${icon} из избранного` : `Добавить ${icon} в избранное`} aria-pressed={favoriteIcons.includes(icon)} onclick={() => toggleFavorite(icon)}>★</button>
      </div>
    {/each}
    {#if visibleIcons.length === 0}
      <p class="picker-empty">{favoritesOnly ? "Избранных иконок пока нет." : "Иконки не найдены."}</p>
    {/if}
  </div>
</div>

<style>
  .icon-picker { display: grid; gap: 9px; }
  .picker-toolbar { display: flex; gap: 8px; }
  .picker-toolbar input { min-width: 0; flex: 1; height: 34px; padding: 0 10px; border: 1px solid var(--vx-border); border-radius: 7px; color: var(--vx-text-primary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 11px; }
  .picker-toolbar button, .picker-categories button { border: 1px solid var(--vx-border); border-radius: 7px; padding: 6px 9px; color: var(--vx-text-secondary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 10px; cursor: pointer; }
  .picker-toolbar button.active, .picker-categories button.active { border-color: var(--vx-accent); color: var(--vx-text); background: rgba(87,152,255,.14); }
  .picker-categories { display: flex; flex-wrap: wrap; gap: 5px; }
  .picker-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(38px, 1fr)); gap: 5px; max-height: 180px; overflow: auto; }
  .picker-item { position: relative; }
  .picker-item > button:first-child { display: grid; width: 100%; aspect-ratio: 1; place-items: center; border: 1px solid var(--vx-border); border-radius: 8px; color: var(--vx-text); background: rgba(255,255,255,.025); font-size: 19px; cursor: pointer; }
  .picker-item > button:first-child.selected { border-color: var(--vx-accent); background: rgba(87,152,255,.16); box-shadow: 0 0 0 1px var(--vx-accent); }
  .favorite-toggle { position: absolute; top: 1px; right: 2px; padding: 0; border: 0; color: #788394; background: transparent; font-size: 10px; cursor: pointer; }
  .favorite-toggle.favorited { color: #f5c451; }
  .picker-empty { grid-column: 1 / -1; margin: 4px; color: var(--vx-text-muted); font-size: 10px; }
</style>
