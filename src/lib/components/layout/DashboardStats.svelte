<script lang="ts">
  type Props = {
    totalEntries: number;
    favoriteCount: number;
    onAddEntry: () => void;
    onOpenGenerator: () => void;
  };

  let {
    totalEntries,
    favoriteCount,
    onAddEntry,
    onOpenGenerator
  }: Props = $props();

  // Корректно склоняем слово «запись» по правилам русского языка.
  const russianPluralRules = new Intl.PluralRules("ru");
  let entriesLabel = $derived(
    russianPluralRules.select(totalEntries) === "one"
      ? "запись"
      : russianPluralRules.select(totalEntries) === "few"
        ? "записи"
        : "записей"
  );
</script>

<section class="dashboard-overview" aria-label="Обзор хранилища">
  <div class="dashboard-overview-heading">
    <div>
      <span class="dashboard-overline">ВАША СТАТИСТИКА</span>
      <h2>Краткий обзор</h2>
      <p>Основная информация о вашем хранилище.</p>
    </div>

    <span class="dashboard-preview-status">
      <span></span>
      ENCRYPTED VAULT
    </span>
  </div>

  <div class="stats-grid">
    <article class="stat-card stat-card-primary">
      <div class="stat-top">
        <div class="stat-icon blue">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <rect x="4" y="10" width="16" height="11" rx="2"/>
            <path d="M8 10V7a4 4 0 1 1 8 0v3M12 14v3"/>
          </svg>
        </div>
        <span class="stat-trend">ХРАНИЛИЩЕ</span>
      </div>

      <strong class="stat-number">{totalEntries.toString().padStart(2, "0")}</strong>
      <span class="stat-label">Всего записей</span>
      <div class="stat-footer">{entriesLabel} в демонстрационном хранилище</div>
    </article>

    <article class="stat-card">
      <div class="stat-top">
        <div class="stat-icon amber">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/>
          </svg>
        </div>
        <span class="stat-trend">ИЗБРАННОЕ</span>
      </div>

      <strong class="stat-number">{favoriteCount.toString().padStart(2, "0")}</strong>
      <span class="stat-label">Избранные записи</span>
      <div class="stat-footer">Быстрый доступ к важным аккаунтам</div>
    </article>

    <article class="stat-card">
      <div class="stat-top">
        <div class="stat-icon green">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
            <path d="m9 12 2 2 4-4"/>
          </svg>
        </div>
        <span class="stat-trend">ЗАЩИТА</span>
      </div>

      <strong class="stat-number stat-number-pending">—</strong>
      <span class="stat-label">Оценка безопасности</span>
      <div class="stat-footer">Ожидает реализации Security Engine</div>
    </article>
  </div>

  <div class="dashboard-quick-actions">
    <div class="quick-actions-copy">
      <span class="dashboard-overline">БЫСТРЫЙ ДОСТУП</span>
      <strong>Что хотите сделать?</strong>
    </div>

    <div class="quick-actions-buttons">
      <button
        type="button"
        class="quick-action-button quick-action-primary"
        onclick={onAddEntry}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 5v14M5 12h14"/>
        </svg>
        Новая запись
      </button>

      <button
        type="button"
        class="quick-action-button"
        onclick={onOpenGenerator}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="8" cy="15" r="5"/>
          <path d="m12 11 9-8M17 6l3 3M14 9l3 3"/>
        </svg>
        Генератор паролей
      </button>
    </div>
  </div>
</section>
