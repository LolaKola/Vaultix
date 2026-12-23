<script lang="ts">
    import type { Snippet } from "svelte";

    import "../styles/tokens.css";
    import "../styles/theme.css";
    import "../styles/global.css";

    import "../styles/auth.css";

    let { children }: { children: Snippet } = $props();
</script>

{@render children()}