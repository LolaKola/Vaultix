
<script lang="ts">
  import VaultAccess from "$lib/features/auth/VaultAccess.svelte";

  type Section = "overview" | "all" | "favorites" | "generator" | "security" | "settings";

  type VaultEntry = {
    id: number;
    title: string;
    username: string;
    website: string;
    category: string;
    initials: string;
    color: string;
    favorite: boolean;
    updated: string;
  };

  const navigation: {
    id: Section;
    label: string;
    icon: string;
  }[] = [
    { id: "overview", label: "Обзор", icon: "grid" },
    { id: "all", label: "Все записи", icon: "layers" },
    { id: "favorites", label: "Избранное", icon: "star" },
    { id: "generator", label: "Генератор паролей", icon: "key" },
    { id: "security", label: "Безопасность", icon: "shield" },
    { id: "settings", label: "Настройки", icon: "settings" }
  ];

  let activeSection = $state<Section>("overview");
  // До подключения Backend запускаем только визуальный экран доступа.
  let showVaultAccess = $state(true);
  let searchQuery = $state("");
  let selectedEntryId = $state<number>(1);

  let showCreateModal = $state(false);
  let showPassword = $state(false);
  let notification = $state("");

  let newTitle = $state("");
  let newUsername = $state("");
  let newWebsite = $state("");

  let entries = $state<VaultEntry[]>([
    {
      id: 1,
      title: "GitHub",
      username: "developer@example.com",
      website: "https://github.com",
      category: "Работа",
      initials: "GH",
      color: "#8b91a7",
      favorite: true,
      updated: "Сегодня"
    },
    {
      id: 2,
      title: "Google",
      username: "user@gmail.com",
      website: "https://google.com",
      category: "Личные",
      initials: "G",
      color: "#5798ff",
      favorite: true,
      updated: "Вчера"
    },
    {
      id: 3,
      title: "Discord",
      username: "vaultix_user",
      website: "https://discord.com",
      category: "Социальные",
      initials: "D",
      color: "#7189ed",
      favorite: false,
      updated: "12 дек."
    },
    {
      id: 4,
      title: "Steam",
      username: "vaultix_player",
      website: "https://store.steampowered.com",
      category: "Игры",
      initials: "S",
      color: "#72a5cf",
      favorite: false,
      updated: "10 дек."
    },
    {
      id: 5,
      title: "Microsoft",
      username: "user@outlook.com",
      website: "https://account.microsoft.com",
      category: "Личные",
      initials: "M",
      color: "#42a5e8",
      favorite: false,
      updated: "8 дек."
    }
  ]);

  let selectedEntry = $derived(
    entries.find((entry) => entry.id === selectedEntryId) ?? entries[0]
  );

  let filteredEntries = $derived.by(() => {
    const query = searchQuery.trim().toLowerCase();

    return entries.filter((entry) => {
      const matchesSearch =
        !query ||
        entry.title.toLowerCase().includes(query) ||
        entry.username.toLowerCase().includes(query) ||
        entry.website.toLowerCase().includes(query);

      const matchesSection =
        activeSection === "favorites"
          ? entry.favorite
          : true;

      return matchesSearch && matchesSection;
    });
  });

  let sectionTitle = $derived(
    navigation.find((item) => item.id === activeSection)?.label ?? "Обзор"
  );

  let favoriteCount = $derived(
    entries.filter((entry) => entry.favorite).length
  );

  function notify(message: string) {
    notification = message;

    window.setTimeout(() => {
      if (notification === message) {
        notification = "";
      }
    }, 2400);
  }

  function selectSection(section: Section) {
    activeSection = section;
    searchQuery = "";
    showPassword = false;
  }

  function toggleFavorite(id: number) {
    entries = entries.map((entry) =>
      entry.id === id
        ? { ...entry, favorite: !entry.favorite }
        : entry
    );
  }

  function createEntry(event: SubmitEvent) {
    event.preventDefault();

    if (!newTitle.trim() || !newUsername.trim()) {
      return;
    }

    const id = Math.max(0, ...entries.map((entry) => entry.id)) + 1;

    const entry: VaultEntry = {
      id,
      title: newTitle.trim(),
      username: newUsername.trim(),
      website: newWebsite.trim() || "Не указан",
      category: "Личные",
      initials: newTitle.trim().slice(0, 2).toUpperCase(),
      color: "#5798ff",
      favorite: false,
      updated: "Только что"
    };

    entries = [...entries, entry];
    selectedEntryId = id;

    newTitle = "";
    newUsername = "";
    newWebsite = "";

    showCreateModal = false;
    activeSection = "all";

    notify("Демонстрационная запись добавлена");
  }

  async function copyUsername() {
    if (!selectedEntry) return;

    try {
      await navigator.clipboard.writeText(selectedEntry.username);
      notify("Логин скопирован");
    } catch {
      notify("Не удалось получить доступ к буферу обмена");
    }
  }
</script>

<svelte:head>
  <title>Vaultix — Password Manager</title>
  <meta
    name="description"
    content="Vaultix — современное защищённое хранилище паролей."
  />
</svelte:head>

{#if showVaultAccess}
  <VaultAccess
    onPreview={() => {
      showVaultAccess = false;
    }}
  />
{:else}
  <div class="app-shell">
  <aside class="sidebar">
    <div class="brand">
      <div class="brand-symbol">
        <svg viewBox="0 0 32 32" fill="none">
          <path
            d="M16 3.5L27 8V15.5C27 22.2 22.3 27 16 29C9.7 27 5 22.2 5 15.5V8L16 3.5Z"
            stroke="currentColor"
            stroke-width="2"
          />
          <path
            d="M12.5 15V12.5C12.5 10.6 14 9 16 9C18 9 19.5 10.6 19.5 12.5V15"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
          />
          <rect
            x="10"
            y="14"
            width="12"
            height="9"
            rx="2"
            stroke="currentColor"
            stroke-width="2"
          />
          <circle cx="16" cy="18" r="1.3" fill="currentColor"/>
        </svg>
      </div>

      <div class="brand-copy">
        <span class="brand-name">vaultix</span>
        <span class="brand-caption">PASSWORD MANAGER</span>
      </div>

      <span class="brand-version">0.1</span>
    </div>

    <div class="sidebar-content">
      <div class="sidebar-label">РАБОЧЕЕ ПРОСТРАНСТВО</div>

      <nav class="navigation">
        {#each navigation as item}
          <button
            class:active={activeSection === item.id}
            class="nav-item"
            onclick={() => selectSection(item.id)}
          >
            <span class="nav-icon">
              {#if item.icon === "grid"}
                <svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/></svg>
              {:else if item.icon === "layers"}
                <svg viewBox="0 0 24 24"><path d="m12 3 9 5-9 5-9-5 9-5Z"/><path d="m3 12 9 5 9-5M3 16l9 5 9-5"/></svg>
              {:else if item.icon === "star"}
                <svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
              {:else if item.icon === "key"}
                <svg viewBox="0 0 24 24"><circle cx="8" cy="15" r="5"/><path d="m12 11 9-8M17 6l3 3M14 9l3 3"/></svg>
              {:else if item.icon === "shield"}
                <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/></svg>
              {:else}
                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1 1.4 1.1-1.4 2.4-1.7-.6a8 8 0 0 1-1.5.9L16 21h-3l-.4-1.9a8 8 0 0 1-1.5-.9l-1.7.6L8 16.4l1.4-1.3a8 8 0 0 1 0-1.8L8 12l1.4-2.4 1.7.6a8 8 0 0 1 1.5-.9L13 7h3l.4 1.9a8 8 0 0 1 1.5.9l1.7-.6L21 11.6l-1.4 1.3a8 8 0 0 1-.2 2.1Z" transform="translate(-1 -2) scale(1.05)"/></svg>
              {/if}
            </span>

            <span>{item.label}</span>

            {#if item.id === "all"}
              <span class="nav-count">{entries.length}</span>
            {:else if item.id === "favorites"}
              <span class="nav-count">{favoriteCount}</span>
            {/if}
          </button>
        {/each}
      </nav>

      <div class="sidebar-divider"></div>

      <div class="sidebar-label">КАТЕГОРИИ</div>

      <div class="category-list">
        <button class="category-item" onclick={() => { activeSection = "all"; searchQuery = "Работа"; }}>
          <span class="category-dot work"></span>
          Работа
          <span class="category-count">01</span>
        </button>

        <button class="category-item" onclick={() => { activeSection = "all"; searchQuery = "Личные"; }}>
          <span class="category-dot personal"></span>
          Личные
          <span class="category-count">02</span>
        </button>

        <button class="category-item" onclick={() => { activeSection = "all"; searchQuery = "Игры"; }}>
          <span class="category-dot games"></span>
          Игры
          <span class="category-count">01</span>
        </button>
      </div>
    </div>

    <div class="sidebar-bottom">
      <div class="vault-status">
        <div class="vault-status-icon">
          <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/></svg>
        </div>
        <div class="vault-status-copy">
          <strong>Демонстрационный режим</strong>
          <span>Настоящее хранилище не подключено</span>
        </div>
        <span class="status-indicator"></span>
      </div>

      <button class="profile-button" onclick={() => selectSection("settings")}>
        <div class="avatar">V</div>
        <div class="profile-copy">
          <strong>Vaultix User</strong>
          <span>Локальный профиль</span>
        </div>
        <svg class="profile-more" viewBox="0 0 24 24"><circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/></svg>
      </button>
    </div>
  </aside>

  <main class="main-area">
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

        <button
          class="icon-button notification-button"
          title="Уведомления"
          aria-label="Уведомления"
          onclick={() => notify("Новых уведомлений нет")}
        >
          <svg viewBox="0 0 24 24"><path d="M18 9a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9ZM10 21h4"/></svg>
          <i></i>
        </button>

        <button
          class="icon-button vault-lock-button"
          title="Вернуться к экрану доступа"
          aria-label="Заблокировать демонстрационный просмотр"
          onclick={() => {
            showVaultAccess = true;
            showCreateModal = false;
            activeSection = "overview";
            searchQuery = "";
            showPassword = false;
          }}
        >
          <svg viewBox="0 0 24 24">
            <rect x="4" y="10" width="16" height="11" rx="2"/>
            <path d="M8 10V7a4 4 0 0 1 8 0v3"/>
          </svg>
        </button>

        <div class="topbar-divider"></div>

        <div class="topbar-user">
          <div class="avatar small">V</div>
          <span>Мой аккаунт</span>
        </div>
      </div>
    </header>

    <div class="page-content">
      {#if activeSection === "overview" || activeSection === "all" || activeSection === "favorites"}
        <div class="page-heading">
          <div>
            <div class="eyebrow">
              <span class="eyebrow-dot"></span>
              ВАШЕ ПРОСТРАНСТВО
            </div>
            <h1>{activeSection === "favorites" ? "Избранное" : activeSection === "all" ? "Все записи" : "Ваше хранилище"}</h1>
            <p>Все ваши важные данные в одном защищённом месте.</p>
          </div>

          <button class="primary-button" onclick={() => showCreateModal = true}>
            <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
            Добавить запись
          </button>
        </div>

        <div class="demo-warning">
          <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/></svg>
          <span><strong>Демонстрационный режим.</strong> Все записи являются примерами и хранятся только в памяти интерфейса.</span>
          <button onclick={() => notify("Настоящее хранилище появится после интеграции Backend")}>Подробнее</button>
        </div>

        {#if activeSection === "overview"}
          <div class="stats-grid">
            <article class="stat-card">
              <div class="stat-top">
                <div class="stat-icon blue">
                  <svg viewBox="0 0 24 24"><rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 1 1 8 0v3M12 14v3"/></svg>
                </div>
                <span class="stat-trend">ХРАНИЛИЩЕ</span>
              </div>
              <strong class="stat-number">{entries.length.toString().padStart(2, "0")}</strong>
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
        {/if}

        <div class="workspace-grid">
          <section class="entries-panel">
            <div class="panel-heading">
              <div>
                <h2>{activeSection === "favorites" ? "Избранные записи" : "Ваши записи"}</h2>
                <p>Управляйте своими учётными данными</p>
              </div>

              <div class="panel-tools">
                <label class="search-box">
                  <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="m16 16 4 4"/></svg>
                  <input
                    bind:value={searchQuery}
                    placeholder="Поиск..."
                    aria-label="Поиск записей"
                  />
                  <kbd>⌘ K</kbd>
                </label>

                <button class="icon-button filter-button" title="Фильтр" onclick={() => notify("Фильтры появятся в следующем обновлении")}>
                  <svg viewBox="0 0 24 24"><path d="M4 7h16M7 12h10m-7 5h4"/></svg>
                </button>
              </div>
            </div>

            <div class="entries-table">
              <div class="table-header">
                <span>НАЗВАНИЕ</span>
                <span>КАТЕГОРИЯ</span>
                <span>ОБНОВЛЕНО</span>
                <span></span>
              </div>

              {#each filteredEntries as entry (entry.id)}
                <div
                  role="button"
                  tabindex="0"
                  class="entry-row"
                  class:selected={selectedEntryId === entry.id}
                  onclick={() => {
                    selectedEntryId = entry.id;
                    showPassword = false;
                  }}
                  onkeydown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      selectedEntryId = entry.id;
                      showPassword = false;
                    }
                  }}
                >
                  <span class="entry-name">
                    <span class="entry-logo" style:--entry-color={entry.color}>
                      {entry.initials}
                    </span>
                    <span class="entry-text">
                      <strong>{entry.title}</strong>
                      <small>{entry.username}</small>
                    </span>
                  </span>

                  <span class="entry-category">
                    <span
                      class="category-dot"
                      class:work={entry.category === "Работа"}
                      class:personal={entry.category === "Личные"}
                      class:games={entry.category === "Игры"}
                    ></span>
                    {entry.category}
                  </span>

                  <span class="entry-date">{entry.updated}</span>

                  <span class="entry-actions">
                    <button
                      class="mini-action"
                      class:favorite-active={entry.favorite}
                      title="Избранное"
                      aria-label="Переключить избранное"
                      onclick={(event) => {
                        event.stopPropagation();
                        toggleFavorite(entry.id);
                      }}
                    >
                      <svg viewBox="0 0 24 24">
                        <path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/>
                      </svg>
                    </button>
                  </span>
                </div>
              {/each}

              {#if filteredEntries.length === 0}
                <div class="empty-state">
                  <div class="empty-icon">
                    <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="m16 16 4 4"/></svg>
                  </div>
                  <strong>Ничего не найдено</strong>
                  <span>Попробуйте изменить поисковый запрос.</span>
                </div>
              {/if}
            </div>

            <div class="table-footer">
              <span>Показано <strong>{filteredEntries.length}</strong> из {entries.length} записей</span>
              <span class="sync-label"><span></span> Локальный предпросмотр</span>
            </div>
          </section>

          <aside class="details-panel">
            {#if selectedEntry}
              <div class="details-heading">
                <div>
                  <span class="section-overline">ПРЕДПРОСМОТР</span>
                  <h2>Детали записи</h2>
                </div>
                <button class="icon-button" title="Дополнительные действия" onclick={() => notify("Действия появятся после подключения Backend")}>
                  <svg viewBox="0 0 24 24"><circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/></svg>
                </button>
              </div>

              <div class="detail-identity">
                <div class="detail-logo" style:--entry-color={selectedEntry.color}>
                  {selectedEntry.initials}
                </div>
                <h3>{selectedEntry.title}</h3>
                <span>{selectedEntry.category}</span>
                <button
                  class="detail-favorite"
                  class:favorite-active={selectedEntry.favorite}
                  title="Добавить в избранное"
                  onclick={() => toggleFavorite(selectedEntry.id)}
                >
                  <svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
                </button>
              </div>

              <div class="detail-divider"></div>

              <div class="detail-field">
                <div class="field-heading">
                  <span>Имя пользователя</span>
                  <button onclick={copyUsername}>Копировать</button>
                </div>
                <div class="field-value">
                  <span>{selectedEntry.username}</span>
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
                  <span class="website-value">{selectedEntry.website}</span>
                  <svg viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/></svg>
                </div>
              </div>

              <div class="detail-meta">
                <span>Последнее изменение</span>
                <strong>{selectedEntry.updated}</strong>
              </div>

              <button class="detail-edit-button" onclick={() => notify("Редактирование подключим вместе с Backend")}>
                <svg viewBox="0 0 24 24"><path d="m15 5 4 4M4 20l4-.8L19 8a2.8 2.8 0 0 0-4-4L4 15l0 5Z"/></svg>
                Редактировать запись
              </button>
            {:else}
              <div class="empty-state">
                <strong>Выберите запись</strong>
              </div>
            {/if}
          </aside>
        </div>
      {:else if activeSection === "generator"}
        <div class="page-heading">
          <div>
            <div class="eyebrow"><span class="eyebrow-dot"></span> ИНСТРУМЕНТЫ</div>
            <h1>Генератор паролей</h1>
            <p>Инструмент создания надёжных паролей.</p>
          </div>
        </div>

        <section class="feature-card">
          <div class="feature-icon blue">
            <svg viewBox="0 0 24 24"><circle cx="8" cy="15" r="5"/><path d="m12 11 9-8M17 6l3 3M14 9l3 3"/></svg>
          </div>
          <h2>Генератор скоро появится</h2>
          <p>Подключим криптографически безопасную генерацию на стороне Rust Backend. Генерация настоящих паролей не должна зависеть от случайных чисел JavaScript.</p>
          <span class="feature-status">ЗАПЛАНИРОВАНО</span>
        </section>
      {:else if activeSection === "security"}
        <div class="page-heading">
          <div>
            <div class="eyebrow"><span class="eyebrow-dot"></span> ЗАЩИТА</div>
            <h1>Безопасность</h1>
            <p>Контроль состояния и защиты вашего хранилища.</p>
          </div>
        </div>

        <section class="feature-card">
          <div class="feature-icon green">
            <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/></svg>
          </div>
          <h2>Центр безопасности</h2>
          <p>Здесь появятся проверка надёжности паролей, мониторинг повторяющихся паролей, автоматическая блокировка и настройки защиты.</p>
          <span class="feature-status">ЗАПЛАНИРОВАНО</span>
        </section>
      {:else if activeSection === "settings"}
        <div class="page-heading">
          <div>
            <div class="eyebrow"><span class="eyebrow-dot"></span> ПРИЛОЖЕНИЕ</div>
            <h1>Настройки</h1>
            <p>Персонализация и конфигурация Vaultix.</p>
          </div>
        </div>

        <section class="settings-card">
          <div class="settings-group">
            <div class="settings-group-icon">
              <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1 1.4 1.1-1.4 2.4-1.7-.6a8 8 0 0 1-1.5.9L16 21h-3l-.4-1.9a8 8 0 0 1-1.5-.9l-1.7.6L8 16.4l1.4-1.3a8 8 0 0 1 0-1.8L8 12l1.4-2.4 1.7.6a8 8 0 0 1 1.5-.9L13 7h3l.4 1.9a8 8 0 0 1 1.5.9l1.7-.6L21 11.6l-1.4 1.3a8 8 0 0 1-.2 2.1Z" transform="translate(-1 -2) scale(1.05)"/></svg>
            </div>
            <div>
              <strong>Внешний вид</strong>
              <span>Тема и оформление приложения</span>
            </div>
            <span class="settings-value">Dark</span>
          </div>

          <div class="settings-group">
            <div class="settings-group-icon">
              <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/></svg>
            </div>
            <div>
              <strong>Безопасность</strong>
              <span>Параметры блокировки и защиты</span>
            </div>
            <span class="settings-value">Скоро</span>
          </div>

          <div class="settings-group">
            <div class="settings-group-icon">
              <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/></svg>
            </div>
            <div>
              <strong>О приложении</strong>
              <span>Vaultix Password Manager</span>
            </div>
            <span class="settings-value">v0.1.0</span>
          </div>
        </section>
      {/if}
    </div>
  </main>
</div>
{/if}

{#if showCreateModal}
  <div class="modal-backdrop" role="presentation" onclick={(event) => {
    if (event.target === event.currentTarget) showCreateModal = false;
  }}>
    <section class="create-modal" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-heading">
        <div>
          <span class="section-overline">НОВАЯ ЗАПИСЬ</span>
          <h2 id="modal-title">Добавить учётную запись</h2>
          <p>Создание демонстрационной записи.</p>
        </div>
        <button class="icon-button" title="Закрыть" onclick={() => showCreateModal = false}>
          <svg viewBox="0 0 24 24"><path d="m18 6-12 12M6 6l12 12"/></svg>
        </button>
      </div>

      <form onsubmit={createEntry}>
        <label class="form-label">
          Название
          <input bind:value={newTitle} placeholder="Например, GitHub" required maxlength="80"/>
        </label>

        <label class="form-label">
          Имя пользователя
          <input bind:value={newUsername} placeholder="user@example.com" required maxlength="160"/>
        </label>

        <label class="form-label">
          Веб-сайт
          <input bind:value={newWebsite} placeholder="https://example.com" maxlength="300"/>
        </label>

        <div class="modal-warning">
          <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/></svg>
          Данные останутся только в памяти интерфейса и будут потеряны после перезапуска.
        </div>

        <div class="modal-actions">
          <button type="button" class="secondary-button" onclick={() => showCreateModal = false}>
            Отмена
          </button>
          <button type="submit" class="primary-button">
            <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
            Добавить
          </button>
        </div>
      </form>
    </section>
  </div>
{/if}

{#if notification}
  <div class="toast">
    <svg viewBox="0 0 24 24"><path d="m5 12 4 4L19 6"/></svg>
    {notification}
  </div>
{/if}