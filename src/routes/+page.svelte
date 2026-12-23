
<script lang="ts">
  import { onMount } from "svelte";
  import VaultAccess from "$lib/features/auth/VaultAccess.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Input from "$lib/components/ui/Input.svelte";
  import Dropdown from "$lib/components/ui/Dropdown.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Sidebar from "$lib/components/layout/Sidebar.svelte";
  import TopBar from "$lib/components/layout/TopBar.svelte";
  import DashboardStats from "$lib/components/layout/DashboardStats.svelte";
  import PasswordGenerator from "$lib/features/generator/PasswordGenerator.svelte";
  import VaultLayout from "$lib/components/layout/VaultLayout.svelte";
  import NotificationHost from "$lib/components/feedback/NotificationHost.svelte";
  import { APP_NAVIGATION, type AppSection } from "$lib/types/app";
  import { appState, notify } from "$lib/stores/app.svelte";
  import { vaultState, getFavoriteCount, addDemoEntry, toggleFavorite } from "$lib/stores/vault.svelte";
  import {
      getAppInfo,
      getVaultStatus,
      lockVault
  } from "$lib/services/commands";

  import type {
      VaultRuntimeStatusDto
  } from "$lib/types/ipc";
  import { settingsState } from "$lib/stores/settings.svelte";

  // Вспомогательные поля формы остаются локальными и не содержат секретов.
  let newTitle = $state("");
  let newUsername = $state("");
  let newWebsite = $state("");
  let newCategory = $state("Личные");

  const categoryOptions = [
    { value: "Работа", label: "Работа" },
    { value: "Личные", label: "Личные" },
    { value: "Игры", label: "Игры" },
    { value: "Социальные", label: "Социальные" }
  ];

  let favoriteCount = $derived(getFavoriteCount());

  // При запуске сверяем UI с реальным состоянием Rust Backend.
  onMount(() => {
    void Promise.all([getAppInfo(), getVaultStatus()])
      .then(([appInfo, vaultStatus]) => {
        appState.backend.appInfo = appInfo;
        appState.backend.vaultStatus = vaultStatus;
        appState.backend.error = null;
      })
      .catch((error: unknown) => {
        appState.backend.error =
          error instanceof Error ? error.message : "Не удалось связаться с Rust Backend";
        notify(appState.backend.error, "error");
      });
  });

  let selectedEntry = $derived(
    vaultState.entries.find((entry) => entry.id === vaultState.selectedEntryId) ?? vaultState.entries[0]
  );

  let sectionTitle = $derived(
    APP_NAVIGATION.find((item) => item.id === appState.activeSection)?.label ?? "Обзор"
  );

  // Все переходы проходят через один обработчик, включая выбор категории.
  function selectSection(section: AppSection, search = ""): void {
    appState.activeSection = section;
    vaultState.searchQuery = search;
  }

  // Получаем подтверждённый статус после успешного создания или открытия Vault.
  function handleVaultAuthenticated(
      status: VaultRuntimeStatusDto
  ): void {
      appState.backend.vaultStatus = status;
      appState.backend.error = null;
      appState.showVaultAccess = false;
      appState.showCreateModal = false;

      selectSection("overview");

      notify("Хранилище разблокировано");
  }

  // Сначала блокируем Rust-сессию, затем возвращаем пользователя на экран доступа.
  async function lockVaultAndShowAccess(): Promise<void> {
      try {
          const status = await lockVault();

          appState.backend.vaultStatus = status;
          appState.showVaultAccess = true;
          appState.showCreateModal = false;

          selectSection("overview");
      } catch (error: unknown) {
          const message = error instanceof Error
              ? error.message
              : "Не удалось заблокировать хранилище.";

          notify(message, "error");
      }
  }

  // Запись добавляется только в демонстрационное состояние в памяти.
  function createEntry(event: SubmitEvent): void {
    event.preventDefault();

    if (!newTitle.trim() || !newUsername.trim()) {
      notify("Заполните название и имя пользователя", "warning");
      return;
    }

    addDemoEntry({
      title: newTitle,
      username: newUsername,
      website: newWebsite,
      category: newCategory
    });

    newTitle = "";
    newUsername = "";
    newWebsite = "";
    newCategory = "Личные";

    appState.showCreateModal = false;
    selectSection("all");
    notify("Демонстрационная запись добавлена");
  }

  async function copyUsername(): Promise<void> {
    if (!selectedEntry) return;

    try {
      await navigator.clipboard.writeText(selectedEntry.username);
      notify("Логин скопирован");
    } catch {
      notify("Не удалось получить доступ к буферу обмена", "error");
    }
  }

  function handleEntryAction(action: string): void {
    if (!selectedEntry) return;

    if (action === "favorite") {
      toggleFavorite(selectedEntry.id);
    } else if (action === "copy") {
      void copyUsername();
    } else if (action === "edit") {
      notify("Редактирование подключим вместе с Backend", "warning");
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

{#if appState.showVaultAccess}
  <VaultAccess
      onPreview={() => {
          // Демонстрационный Dashboard остаётся доступен отдельно от реального Vault.
          appState.showVaultAccess = false;
      }}
      onAuthenticated={handleVaultAuthenticated}
  />
{:else}
  <div class="app-shell">
  <Sidebar
    activeSection={appState.activeSection}
    entries={vaultState.entries}
    {favoriteCount}
    onNavigate={selectSection}
  />

  <main class="main-area">
    <TopBar
      {sectionTitle}
      onNotify={() => notify("Новых уведомлений нет")}
      onLock={lockVaultAndShowAccess}
    />

    <div class="page-content">
      {#if appState.activeSection === "overview" || appState.activeSection === "all" || appState.activeSection === "favorites"}
        <div class="page-heading">
          <div>
            <div class="eyebrow">
              <span class="eyebrow-dot"></span>
              ВАШЕ ПРОСТРАНСТВО
            </div>
            <h1>{appState.activeSection === "favorites" ? "Избранное" : appState.activeSection === "all" ? "Все записи" : "Ваше хранилище"}</h1>
            <p>Все ваши важные данные в одном защищённом месте.</p>
          </div>

          <Button class="primary-button" onclick={() => appState.showCreateModal = true}>
            <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
            Добавить запись
          </Button>
        </div>

        <div class="demo-warning">
          <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/></svg>
          <span><strong>Демонстрационный режим.</strong> Все записи являются примерами и хранятся только в памяти интерфейса.</span>
          <button onclick={() => notify("Настоящее хранилище появится после интеграции Backend")}>Подробнее</button>
        </div>

        {#if appState.activeSection === "overview"}
          <DashboardStats
            totalEntries={vaultState.entries.length}
            {favoriteCount}
            onAddEntry={() => (appState.showCreateModal = true)}
            onOpenGenerator={() => selectSection("generator")}
          />
        {/if}

        <VaultLayout
          entries={vaultState.entries}
          bind:selectedEntryId={vaultState.selectedEntryId}
          bind:searchQuery={vaultState.searchQuery}
          favoritesOnly={appState.activeSection === "favorites"}
          onFavorite={toggleFavorite}
          onCopyUsername={copyUsername}
          onEdit={() => notify("Редактирование подключим вместе с Backend", "warning")}
          onAction={handleEntryAction}
          onFilter={() => notify("Фильтры появятся после подключения каталога фильтрации", "warning")}
        />
      {:else if appState.activeSection === "generator"}
        <PasswordGenerator />
      {:else if appState.activeSection === "security"}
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
      {:else if appState.activeSection === "settings"}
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
            <span class="settings-value">{settingsState.theme === "dark" ? "Тёмная" : settingsState.theme}</span>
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
            <span class="settings-value">{appState.backend.appInfo ? `v${appState.backend.appInfo.version}` : "v0.1.0"}</span>
          </div>
        </section>
      {/if}
    </div>
  </main>
</div>
{/if}

<Dialog bind:open={appState.showCreateModal} title="Добавить учётную запись" class="modal-backdrop">
  <section class="create-modal">
    <div class="modal-heading">
      <div>
        <span class="section-overline">НОВАЯ ЗАПИСЬ</span>
        <h2 id="modal-title">Добавить учётную запись</h2>
        <p>Создание демонстрационной записи.</p>
      </div>
      <IconButton class="icon-button" title="Закрыть" ariaLabel="Закрыть окно" onclick={() => appState.showCreateModal = false}>
        <svg viewBox="0 0 24 24"><path d="m18 6-12 12M6 6l12 12"/></svg>
      </IconButton>
    </div>

    <form onsubmit={createEntry}>
      <Input id="new-entry-title" name="title" autocomplete="off" bind:value={newTitle} label="Название" class="form-label" placeholder="Например, GitHub" required maxLength={80}/>
      <Input id="new-entry-username" name="username" autocomplete="username" bind:value={newUsername} label="Имя пользователя" class="form-label" placeholder="user@example.com" required maxLength={160}/>
      <Input id="new-entry-website" name="website" autocomplete="url" type="url" bind:value={newWebsite} label="Веб-сайт" class="form-label" placeholder="https://example.com" maxLength={300}/>
      <Dropdown id="new-entry-category" bind:value={newCategory} label="Категория" options={categoryOptions}/>

      <div class="modal-warning">
        <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/></svg>
        Данные останутся только в памяти интерфейса и будут потеряны после перезапуска.
      </div>

      <div class="modal-actions">
        <Button type="button" variant="secondary" class="secondary-button" onclick={() => appState.showCreateModal = false}>Отмена</Button>
        <Button type="submit" class="primary-button">
          <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
          Добавить
        </Button>
      </div>
    </form>
  </section>
</Dialog>

<NotificationHost />