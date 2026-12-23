<script lang="ts">
  import IconGlyph from "$lib/components/vault/IconGlyph.svelte";

  type Props = {
    icon: string;
    iconUrl: string;
    initials: string;
    color: string;
    iconColor?: string;
    class?: string;
  };

  let {
    icon,
    iconUrl,
    initials,
    color,
    iconColor = "#f4f7fb",
    class: className = ""
  }: Props = $props();

  let imageFailed = $state(false);
  let attemptedUrl = $state("");

  $effect(() => {
    // Повторно разрешаем загрузку при смене пользовательского URL иконки.
    if (attemptedUrl !== iconUrl) {
      attemptedUrl = iconUrl;
      imageFailed = false;
    }
  });
</script>

<div class={`credential-icon ${className}`} style:--entry-color={color} style:--icon-foreground={iconColor} aria-label="Иконка записи">
  {#if iconUrl && !imageFailed}
    <img
      src={iconUrl}
      alt=""
      referrerpolicy="no-referrer"
      onerror={() => imageFailed = true}
    />
  {:else}
    <IconGlyph icon={icon || initials} color={iconColor} size={22}/>
  {/if}
</div>

<style>
  .credential-icon {
    display: grid;
    width: 38px;
    height: 38px;
    flex: 0 0 38px;
    place-items: center;
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--entry-color) 30%, transparent);
    border-radius: 10px;
    color: var(--entry-color);
    background: color-mix(in srgb, var(--entry-color) 12%, transparent);
    font-size: 19px;
    font-weight: 750;
  }

  .credential-icon img {
    display: block;
    width: 100%;
    height: 100%;
    padding: 7px;
    object-fit: contain;
    background: #fff;
  }

  .credential-icon span {
    color: var(--icon-foreground, var(--entry-color));
    display: grid;
    width: 100%;
    height: 100%;
    place-items: center;
  }
</style>
