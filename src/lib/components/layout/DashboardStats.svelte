<script lang="ts">
  import type { VaultEntryViewModel } from "$lib/types/vault";
  import CredentialIcon from "$lib/components/vault/CredentialIcon.svelte";

  type Props = {
    entries: VaultEntryViewModel[];
    favoriteCount: number;
    onAddEntry: () => void;
    onOpenGenerator: () => void;
    onOpenVault: () => void;
    onOpenFavorites: () => void;
    onOpenEntry: (entryId: string) => void;
  };

  let { entries, favoriteCount, onAddEntry, onOpenGenerator, onOpenVault, onOpenFavorites, onOpenEntry }: Props = $props();
  const russianPluralRules = new Intl.PluralRules("ru");

  // Подбираем корректное окончание для количества записей.
  function entryWord(count: number): string {
    const form = russianPluralRules.select(count);
    return form === "one" ? "запись" : form === "few" ? "записи" : "записей";
  }

  // Подбираем корректное окончание для количества категорий.
  function categoryWord(count: number): string {
    const form = russianPluralRules.select(count);
    return form === "one" ? "категория" : form === "few" ? "категории" : "категорий";
  }

  // Распределение вычисляется по загруженным записям, без дополнительных запросов к backend.
  let categoryStats = $derived.by(() => {
    const counts = new Map<string, number>();
    for (const entry of entries) {
      const category = entry.category?.trim() || "Без категории";
      counts.set(category, (counts.get(category) ?? 0) + 1);
    }
    return Array.from(counts, ([name, count]) => ({
      name,
      count,
      share: entries.length > 0 ? Math.round((count / entries.length) * 100) : 0
    })).sort((left, right) => right.count - left.count || left.name.localeCompare(right.name, "ru"));
  });

  // В список активности попадают только заголовок, категория и готовая дата обновления.
  let recentEntries = $derived([...entries].sort((left, right) => right.updatedAt - left.updatedAt).slice(0, 5));
</script>

<section class="dashboard-overview" aria-label="Обзор хранилища">
  <section class="dashboard-hero" aria-labelledby="dashboard-hero-title">
    <div class="dashboard-hero-copy">
      <span class="dashboard-hero-eyebrow"><span></span>ЛИЧНОЕ ПРОСТРАНСТВО VAULTIX</span>
      <h2 id="dashboard-hero-title">Ваши данные.<br /><span>Под вашим контролем.</span></h2>
      <p>Пароли, заметки и важные данные собраны в одном локальном хранилище. Управляйте ими в удобном для вас темпе.</p>
      <div class="dashboard-hero-actions">
        <button type="button" class="dashboard-action-primary" onclick={onAddEntry}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
          Новая запись
        </button>
        <button type="button" class="dashboard-action-secondary" onclick={onOpenGenerator}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="8" cy="15" r="5" /><path d="m12 11 9-8M17 6l3 3M14 9l3 3" /></svg>
          Создать пароль
        </button>
      </div>
    </div>
    <div class="dashboard-hero-visual" aria-hidden="true">
      <div class="dashboard-hero-orbit dashboard-hero-orbit-large"></div>
      <div class="dashboard-hero-orbit dashboard-hero-orbit-small"></div>
      <div class="dashboard-hero-emblem">
        <svg viewBox="0 0 72 72" fill="none">
          <path d="M36 7 58 16v16c0 15-9 25-22 32C23 57 14 47 14 32V16L36 7Z" stroke="currentColor" stroke-width="2.2" />
          <rect x="26" y="31" width="20" height="16" rx="4" stroke="currentColor" stroke-width="2.2" />
          <path d="M30 31v-5a6 6 0 0 1 12 0v5M36 37v4" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" />
        </svg>
      </div>
      <div class="dashboard-hero-visual-label">
        <span class="dashboard-local-indicator"></span>
        <span><strong>LOCAL FIRST</strong><small>Ваше хранилище на устройстве</small></span>
      </div>
      <span class="dashboard-hero-watermark">VAULTIX</span>
    </div>
  </section>

  <div class="dashboard-section-heading">
    <div>
      <span class="dashboard-overline">ВАШЕ ХРАНИЛИЩЕ</span>
      <h3>Сводка</h3>
      <p>Актуальные данные из текущего Vault.</p>
    </div>
    <span class="dashboard-local-chip"><span></span>Локальное хранилище</span>
  </div>

  <div class="dashboard-metrics">
    <button type="button" class="dashboard-metric-card metric-primary" onclick={onOpenVault}>
      <span class="dashboard-metric-top">
        <span class="dashboard-metric-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="10" width="16" height="11" rx="2" /><path d="M8 10V7a4 4 0 1 1 8 0v3M12 14v3" /></svg></span>
        <span class="dashboard-metric-caption">ВСЕ ЗАПИСИ</span>
        <svg class="dashboard-metric-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 17 17 7M8 7h9v9" /></svg>
      </span>
      <strong>{entries.length.toString().padStart(2, "0")}</strong>
      <span class="dashboard-metric-label">{entryWord(entries.length)} в хранилище</span>
    </button>

    <button type="button" class="dashboard-metric-card metric-favorite" onclick={onOpenFavorites}>
      <span class="dashboard-metric-top">
        <span class="dashboard-metric-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z" /></svg></span>
        <span class="dashboard-metric-caption">ИЗБРАННОЕ</span>
        <svg class="dashboard-metric-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 17 17 7M8 7h9v9" /></svg>
      </span>
      <strong>{favoriteCount.toString().padStart(2, "0")}</strong>
      <span class="dashboard-metric-label">{entryWord(favoriteCount)} для быстрого доступа</span>
    </button>

    <article class="dashboard-metric-card metric-categories">
      <span class="dashboard-metric-top">
        <span class="dashboard-metric-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="3" width="8" height="8" rx="2" /><rect x="13" y="3" width="8" height="8" rx="2" /><rect x="3" y="13" width="8" height="8" rx="2" /><rect x="13" y="13" width="8" height="8" rx="2" /></svg></span>
        <span class="dashboard-metric-caption">КАТЕГОРИИ</span>
      </span>
      <strong>{categoryStats.length.toString().padStart(2, "0")}</strong>
      <span class="dashboard-metric-label">{categoryWord(categoryStats.length)} с записями</span>
    </article>
  </div>

  <div class="dashboard-insights">
    <section class="dashboard-panel dashboard-recent-panel" aria-labelledby="dashboard-recent-title">
      <div class="dashboard-panel-heading">
        <div>
          <span class="dashboard-overline">АКТИВНОСТЬ</span>
          <h3 id="dashboard-recent-title">Последние изменения</h3>
          <p>Недавно обновлённые записи.</p>
        </div>
        <button type="button" class="dashboard-text-button" onclick={onOpenVault}>Все записи <span aria-hidden="true">↗</span></button>
      </div>
      {#if recentEntries.length > 0}
        <div class="dashboard-recent-list">
          {#each recentEntries as entry (entry.id)}
            <button type="button" class="dashboard-recent-entry" onclick={() => onOpenEntry(entry.id)}>
              <CredentialIcon class="dashboard-recent-icon" icon={entry.icon ?? ""} iconUrl={entry.displayIconUrl || entry.iconUrl || ""} initials={entry.initials} color={entry.color} iconColor={entry.iconColor ?? "#f4f7fb"} />
              <span class="dashboard-recent-copy">
                <strong>{entry.title || "Без названия"}</strong>
                <small>{entry.category || "Без категории"}</small>
              </span>
              <span class="dashboard-recent-date">{entry.updated}</span>
              <svg class="dashboard-recent-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="m9 18 6-6-6-6" /></svg>
            </button>
          {/each}
        </div>
      {:else}
        <div class="dashboard-empty-state">
          <span class="dashboard-empty-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg></span>
          <strong>Пока нет записей</strong>
          <span>Создайте первую запись — она появится в этом списке.</span>
          <button type="button" class="dashboard-text-button" onclick={onAddEntry}>Создать запись <span aria-hidden="true">↗</span></button>
        </div>
      {/if}
    </section>

    <section class="dashboard-panel dashboard-categories-panel" aria-labelledby="dashboard-categories-title">
      <div class="dashboard-panel-heading">
        <div>
          <span class="dashboard-overline">ОРГАНИЗАЦИЯ</span>
          <h3 id="dashboard-categories-title">Категории</h3>
          <p>Распределение записей в Vault.</p>
        </div>
        <span class="dashboard-category-total">{categoryStats.length}</span>
      </div>
      {#if categoryStats.length > 0}
        <div class="dashboard-category-list">
          {#each categoryStats as category (category.name)}
            <div class="dashboard-category-row">
              <div class="dashboard-category-label"><span>{category.name}</span><strong>{category.count}</strong></div>
              <div class="dashboard-category-track" role="progressbar" aria-label={category.name} aria-valuenow={category.share} aria-valuemin={0} aria-valuemax={100}>
                <span style:width={category.share + "%"}></span>
              </div>
            </div>
          {/each}
        </div>
        <button type="button" class="dashboard-text-button dashboard-category-action" onclick={onOpenVault}>Открыть хранилище <span aria-hidden="true">↗</span></button>
      {:else}
        <div class="dashboard-category-empty">Категории появятся здесь после добавления записей.</div>
      {/if}
    </section>
  </div>
</section>
