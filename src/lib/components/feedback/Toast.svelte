<script lang="ts">
  import type { ToastVariant } from "$lib/types/app";

  type Props = {
    message?: string;
    variant?: ToastVariant;
    onDismiss?: () => void;
  };

  let {
    message = "",
    variant = "success",
    onDismiss
  }: Props = $props();
</script>

{#if message}
  <div class={`toast ui-toast ${variant}`} role="status" aria-live="polite">
    {#if variant === "error"}
      <svg viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></svg>
    {:else if variant === "warning"}
      <svg viewBox="0 0 24 24"><path d="M12 3 2.8 20h18.4L12 3Z"/><path d="M12 9v5M12 17h.01"/></svg>
    {:else}
      <svg viewBox="0 0 24 24"><path d="m5 12 4 4L19 6"/></svg>
    {/if}
    <span>{message}</span>
    {#if onDismiss}
      <button type="button" class="ui-toast-dismiss" aria-label="Закрыть уведомление" onclick={onDismiss}>
        <svg viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></svg>
      </button>
    {/if}
  </div>
{/if}

<style>
  .ui-toast { display: flex; align-items: center; gap: 10px; }
  .ui-toast svg { width: 17px; height: 17px; flex: 0 0 auto; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .ui-toast.success svg { color: var(--vx-success); }
  .ui-toast.warning { color: #efd29d; background: #30291e; }
  .ui-toast.warning svg { color: var(--vx-warning); }
  .ui-toast.error { color: #ffdce0; background: #321f26; }
  .ui-toast.error svg { color: var(--vx-danger); }
  .ui-toast-dismiss { display: grid; place-items: center; width: 22px; height: 22px; margin-left: 4px; padding: 0; color: currentColor; background: transparent; border-radius: 5px; cursor: pointer; }
  .ui-toast-dismiss:hover { background: rgba(255,255,255,.08); }
  .ui-toast-dismiss svg { width: 13px; height: 13px; }
</style>