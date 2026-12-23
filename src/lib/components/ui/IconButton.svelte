<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    ariaLabel = title,
    type = "button",
    disabled = false,
    class: className = "",
    children,
    onclick
  } = $props<{
    title: string;
    ariaLabel?: string;
    type?: "button" | "submit" | "reset";
    disabled?: boolean;
    class?: string;
    children: Snippet;
    onclick?: (event: MouseEvent) => void;
  }>();
</script>

<button
  class={`ui-icon-button ${className}`}
  {type}
  {title}
  aria-label={ariaLabel}
  {disabled}
  {onclick}
>
  {@render children()}
</button>

<style>
  .ui-icon-button {
    display: inline-grid;
    place-items: center;
    flex: 0 0 auto;
    padding: 0;
    color: var(--vx-text-secondary);
    background: transparent;
    border: 1px solid transparent;
    border-radius: 9px;
    cursor: pointer;
    transition: background 150ms ease, color 150ms ease, border-color 150ms ease;
  }

  .ui-icon-button:hover:not(:disabled) {
    color: var(--vx-text);
    background: rgba(255,255,255,.055);
    border-color: var(--vx-border);
  }

  .ui-icon-button:disabled { opacity: .5; cursor: not-allowed; }
  .ui-icon-button:focus-visible { outline: 2px solid var(--vx-accent); outline-offset: 3px; }

  :global(.ui-icon-button svg) {
    width: 17px;
    height: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
