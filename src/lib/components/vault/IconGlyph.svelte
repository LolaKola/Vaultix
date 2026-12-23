<script lang="ts">
  import { getLucideIcon } from "$lib/features/vault/icon-catalog";

  type Props = {
    icon: string;
    color?: string;
    size?: number;
    class?: string;
  };

  let { icon, color = "currentColor", size = 22, class: className = "" }: Props = $props();
  let definition = $derived(getLucideIcon(icon));
</script>

{#if definition}
  <svg
    class={className}
    xmlns="http://www.w3.org/2000/svg"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke={color}
    stroke-width="1.8"
    stroke-linecap="round"
    stroke-linejoin="round"
    role="img"
    aria-label={definition.label}
  >
    {#each definition.paths as path (path)}
      <path d={path}/>
    {/each}
  </svg>
{:else}
  <span class={className} style:color={color} role="img" aria-label="Иконка">{icon}</span>
{/if}
