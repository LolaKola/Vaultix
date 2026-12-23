<script lang="ts">
  type Props = {
    totalEntries: number;
    favoriteCount: number;
  };

  let { totalEntries, favoriteCount }: Props = $props();
</script>

<div class="stats-grid">
  <article class="stat-card">
    <div class="stat-top">
      <div class="stat-icon blue">
        <svg viewBox="0 0 24 24"><rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 1 1 8 0v3M12 14v3"/></svg>
      </div>
      <span class="stat-trend">ХРАНИЛИЩЕ</span>
    </div>
    <strong class="stat-number">{totalEntries.toString().padStart(2, "0")}</strong>
    <span class="stat-label">Всего записей</span>
    <div class="stat-footer">Сохранённые учётные записи</div>
  </article>

  <article class="stat-card">
    <div class="stat-top">
      <div class="stat-icon amber">
        <svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
      </div>
      <span class="stat-trend">ИЗБРАННОЕ</span>
    </div>
    <strong class="stat-number">{favoriteCount.toString().padStart(2, "0")}</strong>
    <span class="stat-label">Важные записи</span>
    <div class="stat-footer">Быстрый доступ к избранному</div>
  </article>

  <article class="stat-card">
    <div class="stat-top">
      <div class="stat-icon green">
        <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/></svg>
      </div>
      <span class="stat-trend">ЗАЩИТА</span>
    </div>
    <strong class="stat-number">—</strong>
    <span class="stat-label">Оценка защиты</span>
    <div class="stat-footer">Появится после реализации Security Engine</div>
  </article>
</div>