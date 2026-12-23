<script lang="ts">
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";

  type Props = {
    sectionTitle: string;
    onNotify: () => void;
    onLock: () => void;
  };

  let { sectionTitle, onNotify, onLock }: Props = $props();
</script>

<header class="topbar">
  <div class="breadcrumb">
    <span>Vaultix</span>
    <svg viewBox="0 0 24 24"><path d="m9 18 6-6-6-6"/></svg>
    <strong>{sectionTitle}</strong>
  </div>

  <div class="topbar-actions">
    <div class="demo-indicator">
      <span></span>
      DEMO PREVIEW
    </div>

    <Tooltip text="Уведомления" placement="bottom">
      <IconButton class="icon-button notification-button" title="Уведомления" ariaLabel="Уведомления" onclick={onNotify}>
        <svg viewBox="0 0 24 24"><path d="M18 9a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9ZM10 21h4"/></svg>
        <i></i>
      </IconButton>
    </Tooltip>

    <Tooltip text="Вернуться к экрану доступа">
      <IconButton class="icon-button vault-lock-button" title="Вернуться к экрану доступа" ariaLabel="Заблокировать демонстрационный просмотр" onclick={onLock}>
        <svg viewBox="0 0 24 24"><rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/></svg>
      </IconButton>
    </Tooltip>

    <div class="topbar-divider"></div>

    <div class="topbar-user">
      <div class="avatar small">V</div>
      <span>Мой аккаунт</span>
    </div>
  </div>
</header>