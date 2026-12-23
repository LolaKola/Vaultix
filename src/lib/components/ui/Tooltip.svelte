<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    text: string;
    children: Snippet;
    placement?: "top" | "bottom";
  };

  let { text, children, placement = "top" }: Props = $props();
</script>

<span class={`ui-tooltip-host ${placement === "bottom" ? "bottom" : ""}`}>
  {@render children()}
  <span class="ui-tooltip-content" role="tooltip">{text}</span>
</span>

<style>
  .ui-tooltip-host { position: relative; display: inline-flex; min-width: 0; }
  .ui-tooltip-content {
    position: absolute; z-index: 160; left: 50%; bottom: calc(100% + 7px);
    width: max-content; max-width: min(220px, calc(100vw - 24px)); padding: 6px 8px; white-space: normal;
    color: #e8edf5; background: #303a49; border: 1px solid var(--vx-border-strong);
    border-radius: 6px; box-shadow: 0 8px 20px rgba(0,0,0,.24);
    opacity: 0; pointer-events: none; transform: translate(-50%, 3px);
    font-size: 9px; line-height: 1.4; text-align: center;
    transition: opacity 120ms ease, transform 120ms ease;
  }
  .bottom .ui-tooltip-content { top: calc(100% + 7px); bottom: auto; transform: translate(-50%, -3px); }
  .ui-tooltip-host:hover .ui-tooltip-content,
  .ui-tooltip-host:focus-within .ui-tooltip-content { opacity: 1; transform: translate(-50%, 0); }
  @media (prefers-reduced-motion: reduce) { .ui-tooltip-content { transition: none; } }
</style>