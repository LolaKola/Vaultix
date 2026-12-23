<script lang="ts">
  import Toast from "$lib/components/feedback/Toast.svelte";
  import { appState, dismissNotification } from "$lib/stores/app.svelte";
</script>

<Toast
  message={appState.notification.message}
  variant={appState.notification.variant}
  onDismiss={dismissNotification}
/>