<script lang="ts">
  type ContextMenuItem = {
    id: string;
    label: string;
    disabled?: boolean;
    danger?: boolean;
  };

  type Props = {
    title?: string;
    items: ContextMenuItem[];
    onselect: (id: string) => void;
  };

  let {
    title = "Дополнительные действия",
    items,
    onselect
  }: Props = $props();

  let open = $state(false);

  function selectItem(id: string): void {
    open = false;
    onselect(id);
  }
</script>

<div class="ui-context-menu">
  <button type="button" class="icon-button ui-context-trigger" {title} aria-label={title} aria-haspopup="menu" aria-expanded={open} onclick={() => open = !open}>
    <svg viewBox="0 0 24 24"><circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/></svg>
  </button>

  {#if open}
    <div class="ui-context-menu-list" role="menu">
      {#each items as item (item.id)}
        <button type="button" role="menuitem" class={item.danger ? "danger" : ""} disabled={item.disabled ?? false} onclick={() => selectItem(item.id)}>
          {item.label}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .ui-context-menu { position: relative; display: inline-flex; }
  .ui-context-trigger { width: 34px; height: 34px; }
  .ui-context-trigger svg { width: 17px; height: 17px; fill: currentColor; stroke: none; }
  .ui-context-menu-list {
    position: absolute; z-index: 35; top: calc(100% + 5px); right: 0;
    display: flex; flex-direction: column; gap: 3px; min-width: 190px; padding: 5px;
    background: #222a36; border: 1px solid var(--vx-border-strong); border-radius: 9px;
    box-shadow: 0 14px 35px rgba(0,0,0,.34);
  }
  .ui-context-menu-list button {
    min-height: 34px; padding: 0 10px; color: var(--vx-text-secondary);
    background: transparent; border-radius: 6px; cursor: pointer; text-align: left;
    font: inherit; font-size: 10px;
  }
  .ui-context-menu-list button:hover:not(:disabled) { color: white; background: rgba(255,255,255,.06); }
  .ui-context-menu-list button.danger { color: #f08b94; }
  .ui-context-menu-list button:disabled { opacity: .45; cursor: not-allowed; }
</style>