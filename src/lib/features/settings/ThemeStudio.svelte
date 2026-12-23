<script lang="ts">
  import { THEMES, THEME_GROUPS } from "$lib/theme/themes";
  import { setTheme, themeState } from "$lib/stores/theme.svelte";

  let query = $state("");
  let activeGroup = $state<(typeof THEME_GROUPS)[number]>("Все темы");

  let filteredThemes = $derived(
    THEMES.filter((theme) => {
      const matchesGroup = activeGroup === "Все темы" || theme.group === activeGroup;
      const normalizedQuery = query.trim().toLocaleLowerCase();
      const matchesQuery = !normalizedQuery
        || theme.name.toLocaleLowerCase().includes(normalizedQuery)
        || theme.id.includes(normalizedQuery);
      return matchesGroup && matchesQuery;
    })
  );

  let currentTheme = $derived(
    THEMES.find((theme) => theme.id === themeState.selectedId) ?? THEMES[1]
  );
</script>

<section class="theme-studio" aria-labelledby="theme-studio-title">
  <div class="theme-studio-heading">
    <div>
      <span class="theme-studio-eyebrow">PERSONALIZATION / 01</span>
      <h2 id="theme-studio-title">Оформление интерфейса</h2>
      <p>45 цветовых систем для рабочего пространства Vaultix. Изменения применяются сразу и сохраняются локально.</p>
    </div>
    <div class="theme-current">
      <span class="theme-current-preview" style={`background: ${currentTheme.gradient ?? currentTheme.background}; --preview-accent: ${currentTheme.accent};`}></span>
      <span><small>АКТИВНАЯ ТЕМА</small><strong>{currentTheme.name}</strong></span>
    </div>
  </div>

  <label class="theme-search">
    <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m16 16 4 4"/></svg>
    <input bind:value={query} type="search" placeholder="Найти тему..." aria-label="Поиск тем" />
    <kbd>{filteredThemes.length} / {THEMES.length}</kbd>
  </label>

  <div class="theme-filters" aria-label="Категории тем">
    {#each THEME_GROUPS as group}
      <button
        type="button"
        class={activeGroup === group ? "active" : ""}
        aria-pressed={activeGroup === group}
        onclick={() => activeGroup = group}
      >{group}</button>
    {/each}
  </div>

  <div class="theme-grid" aria-live="polite">
    {#each filteredThemes as theme (theme.id)}
      <button
        type="button"
        class={themeState.selectedId === theme.id ? "theme-card theme-selected" : "theme-card"}
        aria-pressed={themeState.selectedId === theme.id}
        onclick={() => setTheme(theme.id)}
      >
        <span class="theme-card-preview" style={`--preview-bg: ${theme.gradient ?? theme.background}; --preview-surface: ${theme.surface}; --preview-accent: ${theme.accent}; --preview-text: ${theme.text};`}>
          <span class="preview-sidebar"></span>
          <span class="preview-main">
            <span class="preview-topline"></span>
            <span class="preview-line"></span>
            <span class="preview-line short"></span>
            <span class="preview-pill"></span>
          </span>
          <span class="preview-glow"></span>
        </span>
        <span class="theme-card-meta">
          <span><strong>{theme.name}</strong><small>{theme.group} · {theme.mode === "light" ? "Светлая" : "Тёмная"}</small></span>
          <span class="theme-check" aria-hidden="true">{#if themeState.selectedId === theme.id}✓{:else}<span></span>{/if}</span>
        </span>
      </button>
    {/each}
    {#if filteredThemes.length === 0}
      <p class="theme-empty">По вашему запросу темы не найдены.</p>
    {/if}
  </div>

  <div class="theme-studio-note">
    <span class="theme-note-icon">✦</span>
    <span><strong>Тема хранится только на этом устройстве.</strong> Переключение оформления не меняет данные Vault, параметры шифрования или настройки безопасности.</span>
  </div>
</section>

<style>
  .theme-studio {
    margin: 0 0 22px;
    padding: clamp(18px, 2.6vw, 28px);
    overflow: hidden;
    color: var(--vx-text);
    background: var(--vx-surface);
    border: 1px solid var(--vx-border);
    border-radius: 20px;
    box-shadow: var(--vx-shadow);
  }
  .theme-studio-heading { display:flex; align-items:flex-start; justify-content:space-between; gap:22px; margin-bottom:22px; }
  .theme-studio-eyebrow { color:var(--vx-accent); font-size:9px; font-weight:800; letter-spacing:1.5px; }
  .theme-studio-heading h2 { margin:8px 0 7px; color:var(--vx-text); font-size:clamp(19px,2vw,25px); font-weight:750; letter-spacing:-.7px; }
  .theme-studio-heading p { max-width:620px; margin:0; color:var(--vx-text-secondary); font-size:11px; line-height:1.7; }
  .theme-current { display:flex; align-items:center; gap:10px; min-width:145px; padding:9px 11px; background:var(--vx-surface-raised); border:1px solid var(--vx-border); border-radius:12px; }
  .theme-current-preview { width:34px; height:34px; flex:0 0 auto; border:2px solid var(--vx-accent); border-radius:10px; }
  .theme-current > span:last-child { display:flex; flex-direction:column; gap:4px; min-width:0; }
  .theme-current small { color:var(--vx-text-muted); font-size:7px; font-weight:800; letter-spacing:.9px; }
  .theme-current strong { color:var(--vx-text); font-size:10px; }
  .theme-search { display:flex; align-items:center; gap:10px; height:42px; padding:0 12px; background:var(--vx-input-bg); border:1px solid var(--vx-border-strong); border-radius:11px; }
  .theme-search:focus-within { border-color:var(--vx-accent); box-shadow:0 0 0 3px var(--vx-accent-soft); }
  .theme-search svg { width:16px; height:16px; fill:none; stroke:var(--vx-text-muted); stroke-width:1.8; stroke-linecap:round; }
  .theme-search input { width:100%; min-width:0; color:var(--vx-text); background:transparent; border:0; outline:0; font-size:11px; }
  .theme-search input::placeholder { color:var(--vx-text-muted); }
  .theme-search kbd { color:var(--vx-text-muted); font-size:9px; white-space:nowrap; }
  .theme-filters { display:flex; flex-wrap:wrap; gap:7px; margin:15px 0 18px; }
  .theme-filters button { min-height:30px; padding:0 11px; color:var(--vx-text-secondary); background:var(--vx-surface-raised); border:1px solid var(--vx-border); border-radius:999px; cursor:pointer; font-size:9px; transition:var(--vx-transition); }
  .theme-filters button:hover { color:var(--vx-text); border-color:var(--vx-accent); }
  .theme-filters button.active { color:var(--vx-text); background:var(--vx-accent-soft); border-color:var(--vx-accent); }
  .theme-grid { display:grid; grid-template-columns:repeat(4,minmax(0,1fr)); gap:12px; }
  .theme-card { min-width:0; padding:7px; overflow:hidden; color:var(--vx-text); background:var(--vx-surface-raised); border:1px solid var(--vx-border); border-radius:13px; text-align:left; cursor:pointer; transition:transform 170ms ease,border-color 170ms ease,box-shadow 170ms ease; }
  .theme-card:hover { border-color:var(--vx-accent); transform:translateY(-2px); }
  .theme-card.theme-selected { border-color:var(--vx-accent); box-shadow:0 0 0 2px var(--vx-accent-soft),var(--vx-glow); }
  .theme-card-preview { position:relative; display:flex; gap:6px; height:78px; padding:8px; overflow:hidden; background:var(--preview-bg); border:1px solid var(--vx-border); border-radius:8px; }
  .preview-sidebar { width:22%; border:1px solid color-mix(in srgb,var(--preview-text) 12%,transparent); border-radius:5px; background:color-mix(in srgb,var(--preview-surface) 90%,transparent); }
  .preview-main { display:flex; flex:1; flex-direction:column; gap:6px; padding:5px; border:1px solid color-mix(in srgb,var(--preview-text) 12%,transparent); border-radius:5px; background:color-mix(in srgb,var(--preview-surface) 88%,transparent); }
  .preview-topline { width:65%; height:5px; border-radius:4px; background:var(--preview-text); opacity:.75; }
  .preview-line { width:90%; height:4px; border-radius:4px; background:var(--preview-text); opacity:.25; }
  .preview-line.short { width:55%; }
  .preview-pill { width:35%; height:8px; margin-top:auto; border-radius:4px; background:var(--preview-accent); }
  .preview-glow { position:absolute; right:-15px; bottom:-25px; width:70px; height:70px; background:var(--preview-accent); border-radius:50%; opacity:.18; filter:blur(16px); }
  .theme-card-meta { display:flex; align-items:center; justify-content:space-between; gap:8px; min-height:45px; padding:7px 3px 1px; }
  .theme-card-meta > span:first-child { display:flex; flex-direction:column; gap:4px; min-width:0; }
  .theme-card-meta strong { overflow:hidden; color:var(--vx-text); font-size:10px; font-weight:700; text-overflow:ellipsis; white-space:nowrap; }
  .theme-card-meta small { color:var(--vx-text-muted); font-size:8px; }
  .theme-check { display:grid; place-items:center; width:19px; height:19px; flex:0 0 auto; color:white; background:var(--vx-accent); border-radius:50%; font-size:11px; font-weight:800; }
  .theme-check > span { width:6px; height:6px; border:1px solid var(--vx-text-muted); border-radius:50%; }
  .theme-empty { grid-column:1/-1; padding:24px; color:var(--vx-text-muted); text-align:center; }
  .theme-studio-note { display:flex; align-items:flex-start; gap:10px; margin-top:17px; padding:12px 13px; color:var(--vx-text-secondary); background:var(--vx-accent-soft); border:1px solid var(--vx-border); border-radius:10px; font-size:9px; line-height:1.6; }
  .theme-note-icon { color:var(--vx-accent); font-size:15px; }
  .theme-studio-note strong { color:var(--vx-text); }
  @media(max-width:1050px) { .theme-grid { grid-template-columns:repeat(3,minmax(0,1fr)); } }
  @media(max-width:700px) { .theme-studio-heading { flex-direction:column; } .theme-current { width:100%; } .theme-grid { grid-template-columns:repeat(2,minmax(0,1fr)); } }
  @media(max-width:420px) { .theme-grid { grid-template-columns:1fr; } }
  @media(prefers-reduced-motion:reduce) { .theme-card,.theme-filters button { transition:none; } .theme-card:hover { transform:none; } }
</style>
