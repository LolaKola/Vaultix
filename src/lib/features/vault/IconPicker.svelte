<script lang="ts">
  import { onMount } from "svelte";

  type Props = { value: string; onChange: (value: string) => void };
  type IconGroup = { name: string; icons: string[] };

  let { value, onChange }: Props = $props();
  let query = $state("");
  let category = $state("Все");
  let favoritesOnly = $state(false);
  let favoriteIcons = $state<string[]>([]);
  let favoritesLoaded = $state(false);

  // Каталог содержит только текстовые символы: удалённая разметка и SVG не исполняются.
  const groups: IconGroup[] = [
    { name: "Аккаунты", icons: ["🌐","🔐","🔑","📧","🗝️","🛡️","👤","🪪","🧑‍💻","🔒","🧩","👥","🆔","📨","✉️","🗃️","🕵️"] },
    { name: "Финансы", icons: ["💳","🏦","💰","💵","🪙","📈","🧾","💎","💶","💷","💴","💸","🧮","🏧","📉"] },
    { name: "Устройства", icons: ["📱","🖥️","💻","⌚","📡","🖨️","🎧","📷","📺","🕹️","⌨️","🖱️","💾","💿","🔋","🔌","🎮","📟"] },
    { name: "Работа", icons: ["💼","📁","📝","📊","📚","📌","🗂️","📎","📋","📆","🗓️","🖊️","✏️","📐","📏","🗄️","🧑‍🏫","🧑‍🔬"] },
    { name: "Сервисы", icons: ["☁️","🛒","🎮","🎵","🏠","🚀","🔧","🌍","🧭","🗺️","📦","🚚","✈️","🚆","🛠️","🧰","🧪","🛰️"] },
    { name: "Безопасность", icons: ["🔐","🔒","🔓","🛡️","🔑","🗝️","🚨","⚠️","🧯","🕶️","🧬","🧿","🔏","🔍","🧱"] },
    { name: "Разработка", icons: ["💻","⌨️","🖥️","🧑‍💻","👨‍💻","👩‍💻","🐛","⚙️","🧩","📦","🔧","🛠️","🧪","🗜️","📟","🌐","🔗","🧠"] },
    { name: "Медиа", icons: ["🎵","🎧","🎬","📷","📸","🎥","🖼️","🎨","🎤","🎹","🎸","🎮","📺","📻","🎙️","🎞️"] },
    { name: "Прочее", icons: ["⭐","❤️","⚡","🔥","🎯","🔔","🧠","🧰","🌟","💡","🎁","🏆","☕","🌈","🌙","☀️","🍀","🧸","🐾","🪄"] }
  ];
  const categories = ["Все", ...groups.map((group) => group.name)];
  const allIcons = [...new Set(groups.flatMap((group) => group.icons))];
  const iconCategory = new Map<string, string>();
  for (const group of groups) for (const icon of group.icons) if (!iconCategory.has(icon)) iconCategory.set(icon, group.name);

  // Поиск понимает распространённые названия и назначение значков на русском и английском.
  const iconKeywords: Record<string, string> = {
    "🌐": "internet web website browser globe сеть сайт",
    "🔐": "password пароль vault secure защита",
    "🔑": "key ключ access доступ",
    "📧": "email почта mail",
    "🛡️": "security shield безопасность защита",
    "💳": "card карта payment платеж",
    "🏦": "bank банк",
    "💰": "money деньги cash наличные",
    "📱": "phone телефон mobile мобильный",
    "💻": "laptop ноутбук computer компьютер",
    "🖥️": "desktop монитор pc компьютер",
    "💼": "work работа briefcase",
    "📁": "folder папка files файлы",
    "☁️": "cloud облако storage хранилище",
    "🛒": "shop магазин cart покупки",
    "🚀": "launch запуск",
    "⚙️": "settings настройки config конфигурация",
    "🐛": "bug ошибка debug отладка",
    "🎵": "music музыка audio аудио",
    "🎬": "video видео кино",
    "⭐": "favorite избранное star звезда",
    "❤️": "heart сердце любовь",
    "🔔": "notification уведомление bell"
  };

  let visibleIcons = $derived.by(() => {
    const normalized = query.trim().toLocaleLowerCase();
    const source = favoritesOnly ? favoriteIcons : category === "Все"
      ? allIcons
      : groups.find((group) => group.name === category)?.icons ?? [];
    return [...new Set(source)].filter((icon) => {
      if (!normalized) return true;
      return [icon, iconKeywords[icon] ?? "", iconCategory.get(icon) ?? ""]
        .join(" ").toLocaleLowerCase().includes(normalized);
    });
  });

  onMount(() => {
    try {
      const stored = localStorage.getItem("vaultix.favorite-icons.v1");
      if (stored) {
        const parsed: unknown = JSON.parse(stored);
        if (Array.isArray(parsed) && parsed.every((item) => typeof item === "string")) {
          favoriteIcons = [...new Set(parsed.filter((item) => allIcons.includes(item)))].slice(0, 100);
        }
      }
    } catch {
      // Повреждённые настройки не должны мешать работе менеджера паролей.
      favoriteIcons = [];
    }
    favoritesLoaded = true;
  });

  $effect(() => {
    if (!favoritesLoaded) return;
    try {
      localStorage.setItem("vaultix.favorite-icons.v1", JSON.stringify(favoriteIcons));
    } catch {
      // Избранное остаётся доступным в текущем окне при недоступном localStorage.
    }
  });

  function toggleFavorite(icon: string): void {
    favoriteIcons = favoriteIcons.includes(icon)
      ? favoriteIcons.filter((item) => item !== icon)
      : [...favoriteIcons, icon].slice(-100);
  }

  function selectCategory(nextCategory: string): void {
    category = nextCategory;
    favoritesOnly = false;
  }
</script>

<div class="icon-picker">
  <div class="picker-toolbar">
    <input bind:value={query} type="search" maxlength="48" placeholder="Поиск: пароль, банк, email, работа..." aria-label="Поиск иконок по названию или назначению"/>
    <button type="button" class={{ active: favoritesOnly }} aria-pressed={favoritesOnly} onclick={() => favoritesOnly = !favoritesOnly}>
      ★ Избранное ({favoriteIcons.length})
    </button>
  </div>
  {#if !favoritesOnly}
    <div class="picker-categories" role="group" aria-label="Категории иконок">
      {#each categories as item (item)}
        <button type="button" class={{ active: category === item }} aria-pressed={category === item} onclick={() => selectCategory(item)}>{item}</button>
      {/each}
    </div>
  {/if}
  <div class="picker-meta">
    <span>{visibleIcons.length} иконок</span>
    {#if favoritesOnly}<span>Локальное избранное</span>{:else}<span>{category === "Все" ? "Все категории" : category}</span>{/if}
  </div>
  <div class="picker-grid" role="group" aria-label="Доступные иконки">
    {#each visibleIcons as icon (icon)}
      <div class="picker-item">
        <button type="button" class={{ selected: value === icon }} aria-label={"Выбрать иконку " + icon} title={iconKeywords[icon] ?? icon} aria-pressed={value === icon} onclick={() => onChange(icon)}>{icon}</button>
        <button type="button" class={{ "favorite-toggle": true, favorited: favoriteIcons.includes(icon) }} aria-label={favoriteIcons.includes(icon) ? "Убрать из избранного" : "Добавить в избранное"} aria-pressed={favoriteIcons.includes(icon)} onclick={() => toggleFavorite(icon)}>★</button>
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
  .picker-toolbar input { min-width: 0; flex: 1; height: 34px; padding: 0 10px; border: 1px solid var(--vx-border); border-radius: 7px; color: var(--vx-text-primary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 11px; }
  .picker-toolbar button, .picker-categories button { border: 1px solid var(--vx-border); border-radius: 7px; padding: 6px 9px; color: var(--vx-text-secondary); background: var(--vx-panel, #1a202a); font: inherit; font-size: 10px; cursor: pointer; }
  .picker-toolbar button.active, .picker-categories button.active { border-color: var(--vx-accent); color: var(--vx-text); background: rgba(87,152,255,.14); }
  .picker-categories { display: flex; flex-wrap: wrap; gap: 5px; }
  .picker-meta { display: flex; justify-content: space-between; gap: 8px; color: var(--vx-text-muted); font-size: 9px; }
  .picker-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(38px, 1fr)); gap: 5px; max-height: 210px; overflow: auto; padding: 1px; }
  .picker-item { position: relative; }
  .picker-item > button:first-child { display: grid; width: 100%; aspect-ratio: 1; place-items: center; border: 1px solid var(--vx-border); border-radius: 8px; color: var(--vx-text); background: rgba(255,255,255,.025); font-size: 19px; cursor: pointer; }
  .picker-item > button:first-child.selected { border-color: var(--vx-accent); background: rgba(87,152,255,.16); box-shadow: 0 0 0 1px var(--vx-accent); }
  .favorite-toggle { position: absolute; top: 1px; right: 2px; padding: 0; border: 0; color: #788394; background: transparent; font-size: 10px; cursor: pointer; }
  .favorite-toggle.favorited { color: #f5c451; }
  .picker-empty { grid-column: 1 / -1; margin: 4px; color: var(--vx-text-muted); font-size: 10px; }
</style>
