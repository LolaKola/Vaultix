<script lang="ts">
  import type { Snippet } from "svelte";

  type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
  type ButtonSize = "sm" | "md" | "lg";

  let {
    variant = "primary",
    size = "md",
    type = "button",
    disabled = false,
    loading = false,
    block = false,
    class: className = "",
    children,
    onclick
  } = $props<{
    variant?: ButtonVariant;
    size?: ButtonSize;
    type?: "button" | "submit" | "reset";
    disabled?: boolean;
    loading?: boolean;
    block?: boolean;
    class?: string;
    children: Snippet;
    onclick?: (event: MouseEvent) => void;
  }>();
</script>

<button
  class={`ui-button variant-${variant} size-${size} ${block ? "is-block" : ""} ${className}`}
  {type}
  disabled={disabled || loading}
  aria-busy={loading}
  onclick={onclick}
>
  {#if loading}
    <span class="ui-button-spinner" aria-hidden="true"></span>
  {/if}
  <span class="ui-button-content">
    {@render children()}
  </span>
</button>

<style>
  .ui-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border: 1px solid transparent;
    border-radius: 9px;
    cursor: pointer;
    font: inherit;
    font-weight: 650;
    white-space: nowrap;
    transition: background 150ms ease, border-color 150ms ease, color 150ms ease, transform 150ms ease;
  }

  .ui-button:disabled {
    cursor: not-allowed;
    opacity: .55;
    transform: none;
  }

  .ui-button:focus-visible {
    outline: 2px solid var(--vx-accent);
    outline-offset: 3px;
  }

  .size-sm { min-height: 30px; padding: 0 10px; font-size: 10px; }
  .size-md { min-height: 38px; padding: 0 14px; font-size: 11px; }
  .size-lg { min-height: 44px; padding: 0 17px; font-size: 12px; }
  .is-block { display: flex; width: 100%; }

  .variant-primary {
    color: white;
    background: #347ee4;
    border-color: rgba(130,181,255,.2);
    box-shadow: 0 4px 15px rgba(40,111,216,.17);
  }
  .variant-primary:hover:not(:disabled) { background: #438df0; transform: translateY(-1px); }

  .variant-secondary {
    color: var(--vx-text-secondary);
    background: var(--vx-surface-raised);
    border-color: var(--vx-border);
  }
  .variant-secondary:hover:not(:disabled) { color: white; background: #303a49; }

  .variant-ghost { color: var(--vx-text-secondary); background: transparent; }
  .variant-ghost:hover:not(:disabled) { color: var(--vx-text); background: rgba(255,255,255,.055); }

  .variant-danger {
    color: #ffdce0;
    background: rgba(237,114,126,.12);
    border-color: rgba(237,114,126,.2);
  }
  .variant-danger:hover:not(:disabled) { background: rgba(237,114,126,.2); }

  .ui-button-content { display: inline-flex; align-items: center; justify-content: center; gap: inherit; }

  .ui-button-spinner {
    width: 13px;
    height: 13px;
    border: 2px solid currentColor;
    border-right-color: transparent;
    border-radius: 50%;
    animation: ui-spin .7s linear infinite;
  }

  @keyframes ui-spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) {
    .ui-button, .ui-button-spinner { transition: none; animation: none; }
  }
</style>
