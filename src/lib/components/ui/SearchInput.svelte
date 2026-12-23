<script lang="ts">
  let {
    value = $bindable(""),
    placeholder = "Поиск...",
    ariaLabel = "Поиск",
    shortcut = "",
    class: className = ""
  } = $props<{
    value?: string;
    placeholder?: string;
    ariaLabel?: string;
    shortcut?: string;
    class?: string;
  }>();
</script>

<div class={`ui-search-input ${className}`}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <circle cx="11" cy="11" r="7"/>
    <path d="m16 16 4 4"/>
  </svg>

  <input bind:value {placeholder} aria-label={ariaLabel} type="search" />

  {#if shortcut}
    <kbd>{shortcut}</kbd>
  {/if}

  {#if value.length > 0}
    <button
      type="button"
      class="ui-search-clear"
      aria-label="Очистить поиск"
      onclick={() => value = ""}
    >
      <svg viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></svg>
    </button>
  {/if}
</div>

<style>
  .ui-search-input { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .ui-search-input > svg { width: 14px; height: 14px; flex: 0 0 auto; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .ui-search-input input { flex: 1; width: 100%; min-width: 0; padding: 0; color: inherit; background: transparent; border: 0; outline: none; font: inherit; }
  .ui-search-input input::-webkit-search-cancel-button { display: none; }
  .ui-search-input kbd { color: var(--vx-text-muted); font: inherit; font-size: 9px; white-space: nowrap; }
  .ui-search-clear { display: grid; place-items: center; width: 18px; height: 18px; padding: 0; color: var(--vx-text-muted); background: transparent; border-radius: 5px; cursor: pointer; }
  .ui-search-clear:hover { color: white; background: rgba(255,255,255,.08); }
  .ui-search-clear svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
</style>
