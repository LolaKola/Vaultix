<script lang="ts">
  import type { VaultEntryViewModel } from "$lib/types/vault";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import CredentialIcon from "$lib/components/vault/CredentialIcon.svelte";

  type Props = {
    entry: VaultEntryViewModel | undefined;
    onFavorite: (entryId: string) => void;
    onCopyUsername: () => void;
    onCopyPassword: () => void;
    onEdit: () => void;
    onAction: (action: string) => void;
  };

  let {
    entry,
    onFavorite,
    onCopyUsername,
    onCopyPassword,
    onEdit,
    onAction
  }: Props = $props();

  let showPassword = $state(false);

  const menuItems = [
    { id: "copy", label: "Копировать имя пользователя" },
    { id: "copyPassword", label: "Копировать пароль" },
    { id: "favorite", label: "Переключить избранное" },
    { id: "edit", label: "Редактировать запись" },
    { id: "delete", label: "Удалить запись" }
  ];
</script>

<aside class="details-panel">
  {#if entry}
    <div class="details-heading">
      <div>
        <span class="section-overline">ЗАШИФРОВАННАЯ ЗАПИСЬ</span>
        <h2>Детали записи</h2>
      </div>
      <ContextMenu items={menuItems} onselect={onAction} title="Действия с записью"/>
    </div>

    <div class="detail-identity">
      <CredentialIcon class="detail-logo" icon={entry.icon ?? ""} iconUrl={entry.displayIconUrl || entry.iconUrl || ""} initials={entry.initials} color={entry.color} iconColor={entry.iconColor ?? "#f4f7fb"}/>
      <h3 class="entry-title" style:color={entry.titleStyle?.color === "#f4f7fb" ? "var(--vx-text)" : entry.titleStyle?.color ?? "var(--vx-text)"} style:background-color={entry.titleStyle?.background === "#1b2432" ? "transparent" : entry.titleStyle?.background ?? "transparent"} style:font-weight={entry.titleStyle?.bold ? "700" : "600"} style:font-style={entry.titleStyle?.italic ? "italic" : "normal"} style:text-decoration={entry.titleStyle?.underline ? "underline" : "none"} style:text-shadow={entry.titleStyle?.glow ? `0 0 9px ${entry.titleStyle.color}, 0 0 18px ${entry.titleStyle.color}` : "none"}>{entry.title}</h3>
      <span>{entry.category || "Без категории"}</span>
      {#if entry.tags?.length}
        <div class="detail-tags">
          {#each entry.tags as tag (tag.id)}
            <span style:color={tag.textColor} style:background-color={tag.backgroundColor} style:border-color={tag.borderColor}>{tag.name}</span>
          {/each}
        </div>
      {/if}
      <button
        class={entry.favorite ? "detail-favorite favorite-active" : "detail-favorite"}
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
        <span>{entry.username || "Не указано"}</span>
        <svg viewBox="0 0 24 24"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/></svg>
      </div>
    </div>

    <div class="detail-field">
      <div class="field-heading">
        <span>Пароль</span>
        <div class="field-actions">
          <button type="button" onclick={() => showPassword = !showPassword}>
            {showPassword ? "Скрыть" : "Показать"}
          </button>
          <button type="button" onclick={onCopyPassword}>Копировать</button>
        </div>
      </div>
      <div class="field-value password-value">
        <span>{showPassword ? (entry.password || "Не указан") : "••••••••••••"}</span>
        <svg viewBox="0 0 24 24"><rect x="3" y="10" width="18" height="11" rx="2"/><path d="M7 10V7a5 5 0 0 1 10 0v3"/></svg>
      </div>
    </div>

    <div class="detail-field">
      <div class="field-heading">
        <span>Веб-сайт / адрес</span>
        <span>АДРЕС</span>
      </div>
      <div class="field-value">
        <span class="website-value">{entry.website || "Не указан"}</span>
        <svg viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/></svg>
      </div>
    </div>

    {#if entry.notes}
      <div class="detail-field">
        <div class="field-heading"><span>Защищённая заметка</span></div>
        <div class="field-value notes-value"><span>{entry.notes}</span></div>
      </div>
    {/if}

    <div class="detail-meta">
      <span>Последнее изменение</span>
      <strong>{entry.updated}</strong>
    </div>

    <button type="button" class="detail-edit-button" onclick={onEdit}>
      <svg viewBox="0 0 24 24"><path d="m15 5 4 4M4 20l4-.8L19 8a2.8 2.8 0 0 0-4-4L4 15l0 5Z"/></svg>
      Редактировать запись
    </button>
  {:else}
    <div class="empty-state"><strong>Выберите запись</strong><span>Создайте первую запись в своём хранилище.</span></div>
  {/if}
</aside>

<style>
  .field-actions { display: inline-flex; align-items: center; gap: 10px; }
  .detail-tags { display: flex; flex-wrap: wrap; justify-content: center; gap: 5px; margin-top: 8px; }
  .detail-tags span { padding: 4px 8px; border: 1px solid; border-radius: 999px; font-size: 9px; }
  .notes-value { align-items: flex-start; min-height: 58px; }
  .notes-value span { white-space: pre-wrap; overflow-wrap: anywhere; }
</style>