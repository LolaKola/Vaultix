<script lang="ts">
  import { onMount } from "svelte";
  import { APP_NAVIGATION, type AppSection } from "$lib/types/app";
  import type { VaultEntryViewModel } from "$lib/types/vault";

  type Props = {
    activeSection: AppSection;
    entries: VaultEntryViewModel[];
    favoriteCount: number;
    categories: Array<{ id: string; label: string; categoryId?: string }>;
    onNavigate: (section: AppSection, search?: string) => void;
    onAddCategory: () => void;
    onRenameCategory: (categoryId: string, name: string) => void;
    onDeleteCategory: (categoryId: string, name: string) => void;
  };

  let {
    activeSection,
    entries,
    favoriteCount,
    categories,
    onNavigate,
    onAddCategory,
    onRenameCategory,
    onDeleteCategory
  }: Props = $props();

  const SIDEBAR_STORAGE_KEY = "vaultix.ui.sidebar-width.v1";
  const SIDEBAR_MIN_WIDTH = 68;
  const SIDEBAR_MAX_WIDTH = 360;
  const SIDEBAR_COMPACT_WIDTH = 80;

  let sidebarWidth = $state(264);
  let isResizing = $state(false);
  let dragStartX = 0;
  let dragStartWidth = 264;

  let categoryCounts = $derived(
    entries.reduce<Record<string, number>>((counts, entry) => {
      const category = entry.category || "Без категории";
      counts[category] = (counts[category] ?? 0) + 1;
      return counts;
    }, {})
  );

  function clampSidebarWidth(width: number): number {
    return Math.min(SIDEBAR_MAX_WIDTH, Math.max(SIDEBAR_MIN_WIDTH, width));
  }

  function persistSidebarWidth(): void {
    try {
      window.localStorage.setItem(SIDEBAR_STORAGE_KEY, String(Math.round(sidebarWidth)));
    } catch {
      // Ошибка локальных настроек не должна блокировать работу навигации.
    }
  }

  function setSidebarWidth(width: number): void {
    sidebarWidth = clampSidebarWidth(width);
    persistSidebarWidth();
  }

  function handleResizePointerMove(event: PointerEvent): void {
    if (!isResizing) return;
    sidebarWidth = clampSidebarWidth(dragStartWidth + event.clientX - dragStartX);
  }

  function finishSidebarResize(): void {
    if (!isResizing) return;
    isResizing = false;
    window.removeEventListener("pointermove", handleResizePointerMove);
    window.removeEventListener("pointerup", finishSidebarResize);
    window.removeEventListener("pointercancel", finishSidebarResize);
    persistSidebarWidth();
  }

  function startSidebarResize(event: PointerEvent): void {
    if (event.button !== 0) return;
    event.preventDefault();

    dragStartX = event.clientX;
    dragStartWidth = sidebarWidth;
    isResizing = true;

    window.addEventListener("pointermove", handleResizePointerMove);
    window.addEventListener("pointerup", finishSidebarResize);
    window.addEventListener("pointercancel", finishSidebarResize);
  }

  function handleResizeKeyboard(event: KeyboardEvent): void {
    const step = event.shiftKey ? 32 : 12;

    if (event.key === "ArrowLeft") {
      event.preventDefault();
      setSidebarWidth(sidebarWidth - step);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      setSidebarWidth(sidebarWidth + step);
    } else if (event.key === "Home") {
      event.preventDefault();
      setSidebarWidth(SIDEBAR_MIN_WIDTH);
    } else if (event.key === "End") {
      event.preventDefault();
      setSidebarWidth(SIDEBAR_MAX_WIDTH);
    }
  }

  function categoryClass(category: string): string {
    switch (category) {
      case "Работа": return "work";
      case "Личные": return "personal";
      case "Игры": return "games";
      default: return "social";
    }
  }

  onMount(() => {
    try {
      const storedWidth = Number(window.localStorage.getItem(SIDEBAR_STORAGE_KEY));
      if (Number.isFinite(storedWidth) && storedWidth >= SIDEBAR_MIN_WIDTH) {
        sidebarWidth = clampSidebarWidth(storedWidth);
      }
    } catch {
      // Используем стандартную ширину, если localStorage недоступен.
    }

    return () => {
      window.removeEventListener("pointermove", handleResizePointerMove);
      window.removeEventListener("pointerup", finishSidebarResize);
      window.removeEventListener("pointercancel", finishSidebarResize);
    };
  });
</script>

<aside
  class={sidebarWidth <= SIDEBAR_COMPACT_WIDTH ? "sidebar sidebar-compact" : "sidebar"}
  style:--vx-sidebar-width={sidebarWidth + "px"}
  aria-label="Боковая панель Vaultix"
>
  <div class="brand">
    <div class="brand-symbol">
      <svg viewBox="0 0 32 32" fill="none">
        <path d="M16 3.5L27 8V15.5C27 22.2 22.3 27 16 29C9.7 27 5 22.2 5 15.5V8L16 3.5Z" stroke="currentColor" stroke-width="2"/>
        <path d="M12.5 15V12.5C12.5 10.6 14 9 16 9C18 9 19.5 10.6 19.5 12.5V15" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
        <rect x="10" y="14" width="12" height="9" rx="2" stroke="currentColor" stroke-width="2"/>
        <circle cx="16" cy="18" r="1.3" fill="currentColor"/>
      </svg>
    </div>

    <div class="brand-copy">
      <span class="brand-name">vaultix</span>
      <span class="brand-caption">PASSWORD MANAGER</span>
    </div>
    <span class="brand-version">0.1</span>
  </div>

  <div class="sidebar-content">
    <div class="sidebar-label">РАБОЧЕЕ ПРОСТРАНСТВО</div>

    <nav class="navigation" aria-label="Основная навигация">
      {#each APP_NAVIGATION.filter((item) => item.id !== "security") as item (item.id)}
        <button
          type="button"
          class={activeSection === item.id || (activeSection === "security" && item.id === "settings") ? "nav-item active" : "nav-item"}
          aria-label={item.label}
          title={sidebarWidth <= SIDEBAR_COMPACT_WIDTH ? item.label : undefined}
          aria-current={activeSection === item.id || (activeSection === "security" && item.id === "settings") ? "page" : undefined}
          onclick={() => onNavigate(item.id)}
        >
          <span class="nav-icon">
            {#if item.icon === "grid"}
              <svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/></svg>
            {:else if item.icon === "layers"}
              <svg viewBox="0 0 24 24"><path d="m12 3 9 5-9 5-9-5 9-5Z"/><path d="m3 12 9 5 9-5M3 16l9 5 9-5"/></svg>
            {:else if item.icon === "star"}
              <svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
            {:else if item.icon === "key"}
              <svg viewBox="0 0 24 24"><circle cx="8" cy="15" r="5"/><path d="m12 11 9-8M17 6l3 3M14 9l3 3"/></svg>
            {:else}
              <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1 1.4 1.1-1.4 2.4-1.7-.6a8 8 0 0 1-1.5.9L16 21h-3l-.4-1.9a8 8 0 0 1-1.5-.9l-1.7.6L8 16.4l1.4-1.3a8 8 0 0 1 0-1.8L8 12l1.4-2.4 1.7.6a8 8 0 0 1 1.5-.9L13 7h3l.4 1.9a8 8 0 0 1 1.5.9l1.7-.6L21 11.6l-1.4 1.3a8 8 0 0 1-.2 2.1Z" transform="translate(-1 -2) scale(1.05)"/></svg>
            {/if}
          </span>

          <span>{item.label}</span>
          {#if item.id === "all"}
            <span class="nav-count">{entries.length}</span>
          {:else if item.id === "favorites"}
            <span class="nav-count">{favoriteCount}</span>
          {/if}
        </button>
      {/each}
    </nav>

    <div class="sidebar-divider"></div>
    <div class="sidebar-category-heading">
      <div class="sidebar-label">КАТЕГОРИИ</div>
      <button
        type="button"
        class="category-add-button"
        title="Создать категорию"
        aria-label="Создать категорию"
        onclick={onAddCategory}
      >+</button>
    </div>

    <div class="category-list">
      {#each categories as category (category.id)}
        <div class="category-row">
          <button class="category-item" title={sidebarWidth <= SIDEBAR_COMPACT_WIDTH ? category.label : undefined} onclick={() => onNavigate("all", category.id)}>
            <span class={"category-dot " + categoryClass(category.id)}></span>
            <span class="category-name">{category.label}</span>
            <span class="category-count">{(categoryCounts[category.id] ?? 0).toString().padStart(2, "0")}</span>
          </button>
          {#if category.categoryId}
            <span class="category-actions">
              <button type="button" title={"Переименовать " + category.label} aria-label={"Переименовать " + category.label} onclick={() => onRenameCategory(category.categoryId!, category.label)}>✎</button>
              <button type="button" title={"Удалить " + category.label} aria-label={"Удалить " + category.label} onclick={() => onDeleteCategory(category.categoryId!, category.label)}>×</button>
            </span>
          {/if}
        </div>
      {/each}
    </div>
  </div>

  <div class="sidebar-bottom">
    <div class="vault-status" title={sidebarWidth <= SIDEBAR_COMPACT_WIDTH ? "Локальное хранилище защищено шифрованием" : undefined}>
      <div class="vault-status-icon">
        <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/></svg>
      </div>
      <div class="vault-status-copy">
        <strong>Локальное хранилище</strong>
        <span>Данные защищены шифрованием</span>
      </div>
      <span class="status-indicator"></span>
    </div>

    <button class="profile-button" title={sidebarWidth <= SIDEBAR_COMPACT_WIDTH ? "Открыть настройки" : undefined} onclick={() => onNavigate("settings")}>
      <div class="avatar">V</div>
      <div class="profile-copy">
        <strong>Vaultix User</strong>
        <span>Локальный профиль</span>
      </div>
      <svg class="profile-more" viewBox="0 0 24 24"><circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/></svg>
    </button>
  </div>

  <div
    class={isResizing ? "sidebar-resize-handle resizing" : "sidebar-resize-handle"}
    role="separator"
    aria-label="Изменить ширину боковой панели"
    aria-orientation="vertical"
    aria-valuemin={SIDEBAR_MIN_WIDTH}
    aria-valuemax={SIDEBAR_MAX_WIDTH}
    aria-valuenow={Math.round(sidebarWidth)}
    tabindex="0"
    onpointerdown={startSidebarResize}
    onkeydown={handleResizeKeyboard}
  ></div>
</aside>

<style>
  .sidebar { position:relative; flex-shrink:0; min-width:68px; max-width:360px; }
  .brand { min-width:0; }
  .brand-copy { min-width:0; flex:1; overflow:hidden; }
  .brand-name,.brand-caption { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .brand-version { flex:0 0 auto; align-self:center; margin:0 0 0 auto; padding:4px 7px; color:var(--vx-text-muted); background:var(--vx-surface-raised); border:1px solid var(--vx-border); border-radius:6px; font-size:9px; line-height:1; }
  .sidebar-resize-handle { position:absolute; z-index:45; top:0; right:-3px; bottom:0; width:6px; cursor:col-resize; touch-action:none; outline:none; }
  .sidebar-resize-handle::after { position:absolute; top:0; bottom:0; left:2px; width:2px; background:transparent; content:""; transition:background 140ms ease; }
  .sidebar-resize-handle:hover::after,.sidebar-resize-handle:focus-visible::after,.sidebar-resize-handle.resizing::after { background:var(--vx-accent); }
  .sidebar-resize-handle:focus-visible { outline:2px solid var(--vx-accent); outline-offset:-2px; }
  .sidebar-compact .brand { justify-content:center; gap:0; padding-inline:8px; }
  .sidebar-compact .brand-copy,.sidebar-compact .brand-version,.sidebar-compact .sidebar-label,.sidebar-compact .nav-item>span:not(.nav-icon),.sidebar-compact .nav-count,.sidebar-compact .sidebar-divider,.sidebar-compact .sidebar-category-heading,.sidebar-compact .category-list,.sidebar-compact .vault-status-copy,.sidebar-compact .profile-copy,.sidebar-compact .profile-more { display:none !important; }
  .sidebar-compact .sidebar-content { padding:20px 8px 14px; }
  .sidebar-compact .nav-item { justify-content:center; gap:0; padding-inline:0; }
  .sidebar-compact .nav-icon { width:22px; height:22px; }
  .sidebar-compact .sidebar-bottom { padding:9px 7px; }
  .sidebar-compact .vault-status { justify-content:center; padding:9px 0; }
  .sidebar-compact .status-indicator { display:none !important; }
  .sidebar-compact .profile-button { justify-content:center; padding:8px 0; }
  .sidebar-category-heading { display:flex; align-items:center; justify-content:space-between; margin:17px 0 7px; }
  .sidebar-category-heading .sidebar-label { margin:0; }
  .category-add-button { display:grid; width:22px; height:22px; place-items:center; padding:0; border:1px solid var(--vx-border-strong); border-radius:6px; color:var(--vx-text-secondary); background:transparent; cursor:pointer; font:inherit; font-size:17px; line-height:1; }
  .category-add-button:hover { color:var(--vx-text); border-color:var(--vx-accent); background:var(--vx-surface-hover); }
  .category-row { display:flex; align-items:center; gap:4px; min-width:0; }
  .category-row .category-item { flex:1; min-width:0; }
  .category-name { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .category-actions { display:inline-flex; gap:2px; opacity:.35; transition:opacity .15s ease; }
  .category-row:hover .category-actions,.category-row:focus-within .category-actions { opacity:1; }
  .category-actions button { width:23px; height:24px; padding:0; border:1px solid transparent; border-radius:5px; color:var(--vx-text-secondary); background:transparent; cursor:pointer; font:inherit; font-size:13px; }
  .category-actions button:hover { color:var(--vx-text); border-color:var(--vx-border-strong); background:var(--vx-surface-hover); }
</style>