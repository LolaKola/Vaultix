<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    open = $bindable(false),
    title,
    class: className = "",
    children,
    onclose
  } = $props<{
    open?: boolean;
    title: string;
    class?: string;
    children: Snippet;
    onclose?: () => void;
  }>();

  function closeDialog() {
    open = false;
    onclose?.();
  }

  function handleBackdropClick(event: MouseEvent) {
    // Закрываем окно только при нажатии на фон, а не на его содержимое.
    if (event.target === event.currentTarget) closeDialog();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      closeDialog();
    }
  }
</script>

{#if open}
  <dialog class={`ui-dialog ${className}`} open aria-label={title} onclick={handleBackdropClick} onkeydown={handleKeydown}>
    {@render children()}
  </dialog>
{/if}

<style>
  .ui-dialog {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 20px;
    overflow: auto;
    color: inherit;
    border: 0;
  }
  .ui-dialog:focus { outline: none; }
  .ui-dialog::backdrop { background: transparent; }
</style>
