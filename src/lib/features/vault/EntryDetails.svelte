<script lang="ts">
  import type { VaultEntryViewModel } from "$lib/types/vault";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";

  type Props = {
    entry: VaultEntryViewModel | undefined;
    onFavorite: (entryId: number) => void;
    onCopyUsername: () => void;
    onEdit: () => void;
    onAction: (action: string) => void;
  };

  let {
    entry,
    onFavorite,
    onCopyUsername,
    onEdit,
    onAction
  }: Props = $props();

  const menuItems = [
    { id: "copy", label: "Копировать имя пользователя" },
    { id: "favorite", label: "Переключить избранное" },
    { id: "edit", label: "Редактировать запись" }
  ];
</script>

<aside class="details-panel">
  {#if entry}
    <div class="details-heading">
      <div>
        <span class="section-overline">ПРЕДПРОСМОТР</span>
        <h2>Детали записи</h2>
      </div>
      <ContextMenu items={menuItems} onselect={onAction} title="Дополнительные действия"/>
    </div>

    <div class="detail-identity">
      <div class="detail-logo" style:--entry-color={entry.color}>{entry.initials}</div>
      <h3>{entry.title}</h3>
      <span>{entry.category}</span>
      <button
        class={`detail-favorite ${entry.favorite ? "favorite-active" : ""}`}
        title={entry.favorite ? "Убрать из избранного" : "Добавить в избранное"}
        aria-label={entry.favorite ? "Убрать из избранного" : "Добавить в избранное"}
        aria-pressed={entry.favorite}
        onclick={() => onFavorite(entry.id)}
      >
        <svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
      </button>
    </div>

    <div class="detail-divider"></div>

    <div class="detail-field">
      <div class="field-heading">
        <span>Имя пользователя</span>
        <button type="button" onclick={onCopyUsername}>Копировать</button>
      </div>
      <div class="field-value">
        <span>{entry.username}</span>
        <svg viewBox="0 0 24 24"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/></svg>
      </div>
    </div>

    <div class="detail-field">
      <div class="field-heading">
        <span>Пароль</span>
        <span class="demo-field-label">НЕ ПОДКЛЮЧЁН</span>
      </div>
      <div class="field-value password-value">
        <span>••••••••••••</span>
        <svg viewBox="0 0 24 24"><rect x="3" y="10" width="18" height="11" rx="2"/><path d="M7 10V7a5 5 0 0 1 10 0v3"/></svg>
      </div>
    </div>

    <div class="detail-field">
      <div class="field-heading">
        <span>Веб-сайт</span>
        <span>АДРЕС</span>
      </div>
      <div class="field-value">
        <span class="website-value">{entry.website}</span>
        <svg viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/></svg>
      </div>
    </div>

    <div class="detail-meta">
      <span>Последнее изменение</span>
      <strong>{entry.updated}</strong>
    </div>

    <button type="button" class="detail-edit-button" onclick={onEdit}>
      <svg viewBox="0 0 24 24"><path d="m15 5 4 4M4 20l4-.8L19 8a2.8 2.8 0 0 0-4-4L4 15l0 5Z"/></svg>
      Редактировать запись
    </button>
  {:else}
    <div class="empty-state"><strong>Выберите запись</strong></div>
  {/if}
</aside>