<script lang="ts">
  let {
    message = "",
    variant = "success"
  } = $props<{
    message?: string;
    variant?: "success" | "warning" | "error";
  }>();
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
</style>
