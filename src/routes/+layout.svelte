<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  import "../styles/tokens.css";
  import "../styles/theme.css";
  import "../styles/global.css";
  import "../styles/auth.css";
  import "../styles/design-system.css";

  import { initializeTheme } from "$lib/stores/theme.svelte";

  let { children }: { children: Snippet } = $props();

  // Загружаем сохранённую тему до взаимодействия пользователя с интерфейсом.
  onMount(() => {
    initializeTheme();
  });
</script>

{@render children()}