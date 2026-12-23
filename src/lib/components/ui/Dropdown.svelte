<script lang="ts">
  type DropdownOption = { value: string; label: string };
  type Props = {
    id?: string;
    value?: string;
    label: string;
    options: DropdownOption[];
    placeholder?: string;
    class?: string;
  };

  let {
    id: providedId,
    value = $bindable(""),
    label,
    options,
    placeholder = "Выберите значение",
    class: className = ""
  }: Props = $props();

  let open = $state(false);
  let selected = $derived(options.find((option) => option.value === value));
  const baseId = $derived(
    providedId ?? `ui-dropdown-${label.toLowerCase().replaceAll(" ", "-")}`
  );
  const triggerId = $derived(`${baseId}-trigger`);
  const menuId = $derived(`${baseId}-menu`);
</script>

<div class={`ui-dropdown-field ${className}`}>
  <label class="ui-dropdown-label" for={triggerId}>{label}</label>
  <div class="ui-dropdown">
    <button id={triggerId} type="button" class="ui-dropdown-trigger" aria-haspopup="menu" aria-expanded={open} aria-controls={menuId} onclick={() => open = !open}>
      <span>{selected?.label ?? placeholder}</span>
      <svg viewBox="0 0 24 24" class={open ? "expanded" : ""}><path d="m7 10 5 5 5-5"/></svg>
    </button>

    {#if open}
      <div class="ui-dropdown-menu" id={menuId} role="menu">
        {#each options as option (option.value)}
          <button
            type="button"
            role="menuitemradio"
            aria-checked={value === option.value}
            class={value === option.value ? "chosen" : ""}
            onclick={() => { value = option.value; open = false; }}
          >
            <span>{option.label}</span>
            {#if value === option.value}
              <svg viewBox="0 0 24 24"><path d="m5 12 4 4L19 6"/></svg>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .ui-dropdown-field { display: flex; flex-direction: column; gap: 8px; }
  .ui-dropdown-label { color: var(--vx-text-secondary); font-size: 10px; font-weight: 600; }
  .ui-dropdown { position: relative; width: 100%; }
  .ui-dropdown-trigger {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    width: 100%; height: 39px; padding: 0 11px; color: var(--vx-text);
    background: #121720; border: 1px solid var(--vx-border-strong); border-radius: 8px;
    cursor: pointer; text-align: left; font: inherit; font-size: 11px;
  }
  .ui-dropdown-trigger:hover, .ui-dropdown-trigger[aria-expanded="true"] { border-color: rgba(87,152,255,.55); }
  .ui-dropdown-trigger svg { width: 15px; height: 15px; fill: none; stroke: var(--vx-text-muted); stroke-width: 1.8; transition: transform 150ms ease; }
  .ui-dropdown-trigger svg.expanded { transform: rotate(180deg); }
  .ui-dropdown-menu {
    position: absolute; z-index: 30; top: calc(100% + 6px); right: 0; left: 0;
    display: flex; flex-direction: column; gap: 3px; padding: 5px;
    background: #222a36; border: 1px solid var(--vx-border-strong); border-radius: 9px;
    box-shadow: 0 14px 35px rgba(0,0,0,.32);
  }
  .ui-dropdown-menu button {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    min-height: 34px; padding: 0 9px; color: var(--vx-text-secondary);
    background: transparent; border-radius: 6px; cursor: pointer; text-align: left;
    font: inherit; font-size: 10px;
  }
  .ui-dropdown-menu button:hover, .ui-dropdown-menu button.chosen { color: white; background: rgba(87,152,255,.12); }
  .ui-dropdown-menu button svg { width: 14px; height: 14px; fill: none; stroke: #80b5ff; stroke-width: 2; }
</style>