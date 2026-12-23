
<script lang="ts">
  import { onMount } from "svelte";
  import { emit, listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import VaultAccess from "$lib/features/auth/VaultAccess.svelte";
  import QuickAccess from "$lib/features/tray/QuickAccess.svelte";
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
  import {
    vaultState,
    getFavoriteCount,
    setVaultEntries,
    upsertVaultEntry,
    removeVaultEntryFromState
  } from "$lib/stores/vault.svelte";
  import {
    getAppInfo,
    getVaultStatus,
    lockVault,
    getSecuritySettings,
    saveSecuritySettings,
    recordUserActivity,
    enforceIdleLock
  } from "$lib/services/commands";
  import { copySecretToClipboard, clearSecretClipboardNow } from "$lib/services/clipboard.service";
  import {
    loadVaultEntries,
    createVaultEntry,
    updateVaultEntry,
    removeVaultEntry
  } from "$lib/services/vault.service";
  import type {
    CredentialPayloadDto,
    CredentialRecordType,
    SecuritySettingsDto,
    VaultRuntimeStatusDto
  } from "$lib/types/ipc";
  import type { VaultEntryViewModel } from "$lib/types/vault";
  import { settingsState } from "$lib/stores/settings.svelte";

  // Поля формы живут только в памяти компонента и очищаются после сохранения.
  let newTitle = $state("");
  let newUsername = $state("");
  let newPassword = $state("");
  let newWebsite = $state("");
  let newNotes = $state("");
  let newCategory = $state("Личные");
  let newRecordType = $state<string>("login");
  let editingEntryId = $state<string | null>(null);
  let isSavingEntry = $state(false);
  let isSavingSecuritySettings = $state(false);
  let autoLockMinutesOption = $state("5");
  let clipboardClearSecondsOption = $state("30");
  let idleTimer: number | undefined;
  let lastActivitySentAt = 0;
  let resetIdleTimer: () => void = () => {};
  let isQuickAccessWindow = $state(false);

  const categoryOptions = [
    { value: "Работа", label: "Работа" },
    { value: "Личные", label: "Личные" },
    { value: "Игры", label: "Игры" },
    { value: "Социальные", label: "Социальные" }
  ];

  const recordTypeOptions = [
    { value: "login", label: "Учётная запись" },
    { value: "secure_note", label: "Защищённая заметка" },
    { value: "wifi", label: "Wi-Fi" },
    { value: "ssh_api_key", label: "SSH / API Key" },
    { value: "bank_card", label: "Банковская карта" },
    { value: "identity", label: "Личные данные" },
    { value: "license", label: "Лицензия / Software Key" },
    { value: "server", label: "Сервер / RDP" },
    { value: "passkey", label: "Passkey" }
  ];

  let favoriteCount = $derived(getFavoriteCount());
  let selectedEntry = $derived(
    vaultState.entries.find((entry) => entry.id === vaultState.selectedEntryId) ?? vaultState.entries[0]
  );

  let sectionTitle = $derived(
    APP_NAVIGATION.find((item) => item.id === appState.activeSection)?.label ?? "Обзор"
  );

  async function refreshEntries(): Promise<void> {
    const entries = await loadVaultEntries();
    setVaultEntries(entries);
  }

  // При запуске загружаем состояние Vault и настройки реальной безопасности.
  onMount(() => {
    // Tauri открывает тот же статический entrypoint для отдельного компактного окна.
    if (getCurrentWindow().label === "quick-access") {
      isQuickAccessWindow = true;
      return () => {};
    }

    let disposed = false;
    let unlistenFocus: (() => void) | undefined;
    let unlistenVaultLocked: (() => void) | undefined;
    let unlistenVaultUnlocked: (() => void) | undefined;
    let unlistenCredentialChanged: (() => void) | undefined;

    // Tray, Rust idle monitor и команда ручной блокировки синхронизируют состояние UI через событие.
    void listen("vaultix://vault-locked", () => {
      if (!appState.backend.vaultStatus?.unlocked) return;

      void getVaultStatus()
        .then((status) => finishVaultLock(status))
        .catch((error: unknown) => {
          notify(error instanceof Error ? error.message : "Не удалось обновить статус блокировки", "error");
        });
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenVaultLocked = unlisten;
    });

    // Quick Access может открыть Vault, пока главное окно находится в трее.
    void listen<VaultRuntimeStatusDto>("vaultix://vault-unlocked", ({ payload }) => {
      if (!payload.unlocked || appState.backend.vaultStatus?.unlocked) return;
      void handleVaultAuthenticated(payload);
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenVaultUnlocked = unlisten;
    });



    // Quick Access может сохранять записи, пока основное окно скрыто.
    void listen("vaultix://credential-changed", () => {
      if (!disposed && appState.backend.vaultStatus?.unlocked) {
        void refreshEntries().catch((error: unknown) => {
          notify(error instanceof Error ? error.message : "Не удалось обновить список записей", "error");
        });
      }
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenCredentialChanged = unlisten;
    });

    const scheduleIdleLock = (): void => {
      if (idleTimer !== undefined) {
        window.clearTimeout(idleTimer);
        idleTimer = undefined;
      }

      if (!appState.backend.vaultStatus?.unlocked || appState.showVaultAccess) return;

      idleTimer = window.setTimeout(() => {
        void enforceIdleLock()
          .then(async (status) => {
            if (disposed) return;
            appState.backend.vaultStatus = status;

            if (!status.unlocked) {
              await finishVaultLock(status);
            } else {
              scheduleIdleLock();
            }
          })
          .catch((error: unknown) => {
            notify(error instanceof Error ? error.message : "Не удалось проверить авто-блокировку", "error");
          });
      }, settingsState.autoLockMinutes * 60_000);
    };

    resetIdleTimer = scheduleIdleLock;

    const onActivity = (): void => {
      if (!appState.backend.vaultStatus?.unlocked || appState.showVaultAccess) return;

      scheduleIdleLock();

      // Не загружаем Backend частыми событиями мыши: одного heartbeat раз в 2 секунды достаточно.
      const now = Date.now();
      if (now - lastActivitySentAt < 2_000) return;
      lastActivitySentAt = now;

      void recordUserActivity()
        .then(async (status) => {
          if (disposed) return;
          appState.backend.vaultStatus = status;

          if (!status.unlocked) {
            await finishVaultLock(status);
          }
        })
        .catch((error: unknown) => {
          notify(error instanceof Error ? error.message : "Не удалось обновить активность Vault", "error");
        });
    };

    const activityEvents: Array<keyof WindowEventMap> = [
      "pointerdown",
      "pointermove",
      "keydown",
      "wheel",
      "touchstart"
    ];

    for (const eventName of activityEvents) {
      window.addEventListener(eventName, onActivity, { passive: true });
    }

    // Потеря фокуса сама по себе не блокирует Vault: сначала проверяем состояние minimized.
    void getCurrentWindow()
      .onFocusChanged(({ payload: focused }) => {
        if (focused) {
          onActivity();
          return;
        }

        window.setTimeout(() => {
          void getCurrentWindow()
            .isMinimized()
            .then((minimized) => {
              if (
                !disposed &&
                minimized &&
                settingsState.lockOnMinimize &&
                appState.backend.vaultStatus?.unlocked
              ) {
                void lockVaultAndShowAccess();
              }
            })
            .catch(() => {
              // Недоступность window state не должна блокировать работу приложения.
            });
        }, 120);
      })
      .then((unlisten) => {
        if (disposed) {
          unlisten();
        } else {
          unlistenFocus = unlisten;
        }
      })
      .catch((error: unknown) => {
        notify(error instanceof Error ? error.message : "Не удалось подключить контроль окна", "warning");
      });

    void Promise.all([getAppInfo(), getVaultStatus(), getSecuritySettings()])
      .then(async ([appInfo, vaultStatus, securitySettings]) => {
        if (disposed) return;

        appState.backend.appInfo = appInfo;
        appState.backend.vaultStatus = vaultStatus;
        appState.backend.error = null;
        applySecuritySettingsToUi(securitySettings);

        if (vaultStatus.unlocked) {
          await refreshEntries();
          scheduleIdleLock();
        } else {
          setVaultEntries([]);
        }
      })
      .catch((error: unknown) => {
        appState.backend.error =
          error instanceof Error ? error.message : "Не удалось связаться с Rust Backend";
        notify(appState.backend.error, "error");
      });

    return () => {
      disposed = true;
      if (idleTimer !== undefined) window.clearTimeout(idleTimer);
      idleTimer = undefined;
      resetIdleTimer = () => {};
      unlistenFocus?.();
      unlistenVaultLocked?.();
      unlistenVaultUnlocked?.();
      unlistenCredentialChanged?.();

      for (const eventName of activityEvents) {
        window.removeEventListener(eventName, onActivity);
      }
    };
  });

  function selectSection(section: AppSection, search = ""): void {
    appState.activeSection = section;
    vaultState.searchQuery = search;
  }

  function applySecuritySettingsToUi(settings: SecuritySettingsDto): void {
    settingsState.autoLockMinutes = settings.autoLockMinutes;
    settingsState.lockOnMinimize = settings.lockOnMinimize;
    settingsState.clipboardClearSeconds = settings.clipboardClearSeconds;
    autoLockMinutesOption = String(settings.autoLockMinutes);
    clipboardClearSecondsOption = String(settings.clipboardClearSeconds);
  }

  // Общая очистка UI после любой причины блокировки.
  async function finishVaultLock(status: VaultRuntimeStatusDto): Promise<void> {
    await clearSecretClipboardNow();
    appState.backend.vaultStatus = status;
    setVaultEntries([]);
    resetEntryForm();
    appState.showVaultAccess = true;
    appState.showCreateModal = false;
    if (idleTimer !== undefined) window.clearTimeout(idleTimer);
    idleTimer = undefined;
    selectSection("overview");
  }

  // После авторизации загружаем записи и запускаем локальный UI deadline.
  async function handleVaultAuthenticated(status: VaultRuntimeStatusDto): Promise<void> {
    appState.backend.vaultStatus = status;
    appState.backend.error = null;
    appState.showVaultAccess = false;
    appState.showCreateModal = false;
    // Синхронизируем состояние разблокировки со вторым окном, если оно открыто из трея.
    await emit("vaultix://vault-unlocked", status);

    try {
      await refreshEntries();
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось загрузить записи", "error");
    }
    selectSection("overview");
    resetIdleTimer();
    notify("Хранилище разблокировано");
  }

  async function lockVaultAndShowAccess(): Promise<void> {
    try {
      // Clipboard проверяет sequence number и не стирает данные, скопированные пользователем позже.
      await clearSecretClipboardNow();
      const status = await lockVault();
      await finishVaultLock(status);
    } catch (error: unknown) {
      const message = error instanceof Error
        ? error.message
        : "Не удалось заблокировать хранилище.";
      notify(message, "error");
    }
  }

  async function saveSecuritySettingsFromUi(): Promise<void> {
    if (isSavingSecuritySettings) return;
    isSavingSecuritySettings = true;

    try {
      const saved = await saveSecuritySettings({
        autoLockMinutes: Number(autoLockMinutesOption),
        lockOnMinimize: settingsState.lockOnMinimize,
        clipboardClearSeconds: Number(clipboardClearSecondsOption)
      });
      applySecuritySettingsToUi(saved);
      resetIdleTimer();
      notify("Настройки безопасности сохранены");
    } catch (error: unknown) {
      notify(
        error instanceof Error ? error.message : "Не удалось сохранить настройки безопасности",
        "error"
      );
    } finally {
      isSavingSecuritySettings = false;
    }
  }

  function resetEntryForm(): void {
    newTitle = "";
    newUsername = "";
    newPassword = "";
    newWebsite = "";
    newNotes = "";
    newCategory = "Личные";
    newRecordType = "login";
    editingEntryId = null;
  }

  function openCreateModal(): void {
    resetEntryForm();
    appState.showCreateModal = true;
  }

  function openEditModal(entry: VaultEntryViewModel): void {
    newTitle = entry.title;
    newUsername = entry.username;
    newPassword = entry.password;
    newWebsite = entry.website;
    newNotes = entry.notes;
    newCategory = entry.category || "Личные";
    newRecordType = entry.recordType;
    editingEntryId = entry.id;
    appState.showCreateModal = true;
  }

  function payloadFromEntry(
    entry: VaultEntryViewModel,
    favorite = entry.favorite
  ): CredentialPayloadDto {
    return {
      recordType: entry.recordType,
      title: entry.title,
      username: entry.username,
      password: entry.password,
      website: entry.website,
      notes: entry.notes,
      category: entry.category,
      favorite
    };
  }

  // Создание и обновление идут в Rust; UI не подменяет SQLite локальной демо-памятью.
  async function createEntry(event: SubmitEvent): Promise<void> {
    event.preventDefault();

    if (!appState.backend.vaultStatus?.unlocked) {
      notify("Сначала разблокируйте хранилище", "warning");
      return;
    }

    if (!newTitle.trim()) {
      notify("Укажите название записи", "warning");
      return;
    }

    if (newRecordType === "login" && !newPassword) {
      notify("Для учётной записи требуется пароль", "warning");
      return;
    }

    if (isSavingEntry) return;
    isSavingEntry = true;

    const payload: CredentialPayloadDto = {
      recordType: newRecordType as CredentialRecordType,
      title: newTitle.trim(),
      username: newUsername.trim(),
      password: newPassword,
      website: newWebsite.trim(),
      notes: newNotes,
      category: newCategory,
      favorite: editingEntryId
        ? (vaultState.entries.find((entry) => entry.id === editingEntryId)?.favorite ?? false)
        : false
    };

    const wasEditing = editingEntryId !== null;
    try {
      const entry = editingEntryId
        ? await updateVaultEntry(editingEntryId, payload)
        : await createVaultEntry(payload);

      upsertVaultEntry(entry);
      resetEntryForm();
      appState.showCreateModal = false;
      selectSection("all");
      notify(wasEditing ? "Запись обновлена" : "Запись сохранена в зашифрованном хранилище");
    } catch (error: unknown) {
      notify(
        error instanceof Error ? error.message : "Не удалось сохранить запись",
        "error"
      );
    } finally {
      isSavingEntry = false;
    }
  }

  async function handleFavorite(entryId: string): Promise<void> {
    const entry = vaultState.entries.find((candidate) => candidate.id === entryId);
    if (!entry) return;

    try {
      const updated = await updateVaultEntry(
        entry.id,
        payloadFromEntry(entry, !entry.favorite)
      );
      upsertVaultEntry(updated);
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось изменить избранное", "error");
    }
  }

  async function copyUsername(): Promise<void> {
    if (!selectedEntry || !selectedEntry.username) return;

    try {
      const result = await copySecretToClipboard(
        selectedEntry.username,
        settingsState.clipboardClearSeconds
      );
      notify(
        result.ownershipGuarded
          ? `Имя пользователя скопировано. Автоочистка через ${result.clearAfterSeconds} с.`
          : `Имя пользователя скопировано. Сработает проверка текущего текста через ${result.clearAfterSeconds} с.`,
        result.ownershipGuarded ? "success" : "warning"
      );
    } catch {
      notify("Не удалось получить доступ к буферу обмена", "error");
    }
  }

  async function copyPassword(): Promise<void> {
    if (!selectedEntry || !selectedEntry.password) return;

    try {
      const result = await copySecretToClipboard(
        selectedEntry.password,
        settingsState.clipboardClearSeconds
      );
      notify(
        result.ownershipGuarded
          ? `Пароль скопирован. Автоочистка через ${result.clearAfterSeconds} с.`
          : `Пароль скопирован. Сработает проверка текущего текста через ${result.clearAfterSeconds} с.`,
        result.ownershipGuarded ? "success" : "warning"
      );
    } catch {
      notify("Не удалось получить доступ к буферу обмена", "error");
    }
  }

  async function deleteSelectedEntry(): Promise<void> {
    if (!selectedEntry) return;
    const entryId = selectedEntry.id;

    if (!window.confirm("Удалить выбранную запись без возможности восстановления из приложения?")) {
      return;
    }

    try {
      await removeVaultEntry(entryId);
      removeVaultEntryFromState(entryId);
      notify("Запись удалена");
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось удалить запись", "error");
    }
  }

  function handleEntryAction(action: string): void {
    if (!selectedEntry) return;

    if (action === "favorite") {
      void handleFavorite(selectedEntry.id);
    } else if (action === "copy") {
      void copyUsername();
    } else if (action === "copyPassword") {
      void copyPassword();
    } else if (action === "edit") {
      openEditModal(selectedEntry);
    } else if (action === "delete") {
      void deleteSelectedEntry();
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

{#if isQuickAccessWindow}
  <QuickAccess />
{:else if appState.showVaultAccess}
  <VaultAccess onAuthenticated={handleVaultAuthenticated} />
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

          <Button class="primary-button" onclick={openCreateModal}>
            <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
            Добавить запись
          </Button>
        </div>

        {#if appState.activeSection === "overview"}
          <DashboardStats
            totalEntries={vaultState.entries.length}
            {favoriteCount}
            onAddEntry={openCreateModal}
            onOpenGenerator={() => selectSection("generator")}
          />
        {/if}

        <VaultLayout
          entries={vaultState.entries}
          bind:selectedEntryId={vaultState.selectedEntryId}
          bind:searchQuery={vaultState.searchQuery}
          favoritesOnly={appState.activeSection === "favorites"}
          onFavorite={handleFavorite}
          onCopyUsername={copyUsername}
          onCopyPassword={copyPassword}
          onEdit={() => selectedEntry && openEditModal(selectedEntry)}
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
            <p>Настройка времени сессии и очистки скопированных секретов.</p>
          </div>
        </div>

        <section class="security-settings-card">
          <div class="security-settings-heading">
            <div class="feature-icon green">
              <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/><path d="m9 12 2 2 4-4"/></svg>
            </div>
            <div>
              <h2>Автоматическая блокировка</h2>
              <p>Rust Backend независимо контролирует срок бездействия и очищает Master Key из памяти.</p>
            </div>
          </div>

          <div class="security-control-grid">
            <Dropdown
              id="security-auto-lock"
              bind:value={autoLockMinutesOption}
              label="Блокировать после бездействия"
              options={[
                { value: "1", label: "1 минута" },
                { value: "5", label: "5 минут" },
                { value: "10", label: "10 минут" },
                { value: "15", label: "15 минут" },
                { value: "30", label: "30 минут" },
                { value: "60", label: "1 час" },
                { value: "120", label: "2 часа" }
              ]}
            />

            <Dropdown
              id="security-clipboard-clear"
              bind:value={clipboardClearSecondsOption}
              label="Автоочистка буфера обмена"
              options={[
                { value: "5", label: "5 секунд" },
                { value: "15", label: "15 секунд" },
                { value: "30", label: "30 секунд" },
                { value: "60", label: "1 минута" },
                { value: "120", label: "2 минуты" },
                { value: "300", label: "5 минут" },
                { value: "600", label: "10 минут" }
              ]}
            />
          </div>

          <label class="security-toggle">
            <input type="checkbox" bind:checked={settingsState.lockOnMinimize}/>
            <span class="security-toggle-copy">
              <strong>Блокировать при сворачивании окна</strong>
              <span>При потере фокуса Vaultix проверит, действительно ли окно свёрнуто.</span>
            </span>
          </label>

          <div class="security-settings-footer">
            <div>
              <strong>Системная защита буфера</strong>
              <span>Windows очищает только если clipboard sequence number не изменился после копирования.</span>
            </div>
            <Button
              class="primary-button"
              disabled={isSavingSecuritySettings}
              onclick={saveSecuritySettingsFromUi}
            >
              {isSavingSecuritySettings ? "Сохранение..." : "Сохранить настройки"}
            </Button>
          </div>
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
            <button class="settings-link" type="button" onclick={() => selectSection("security")}>Настроить</button>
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

<Dialog bind:open={appState.showCreateModal} title={editingEntryId ? "Редактировать запись" : "Добавить запись"} onclose={resetEntryForm} class="modal-backdrop">
  <section class="create-modal">
    <div class="modal-heading">
      <div>
        <span class="section-overline">{editingEntryId ? "ИЗМЕНЕНИЕ ЗАПИСИ" : "НОВАЯ ЗАПИСЬ"}</span>
        <h2 id="modal-title">{editingEntryId ? "Редактировать запись" : "Добавить запись"}</h2>
        <p>Данные будут зашифрованы до сохранения в SQLite.</p>
      </div>
      <IconButton class="icon-button" title="Закрыть" ariaLabel="Закрыть окно" onclick={() => { appState.showCreateModal = false; resetEntryForm(); }}>
        <svg viewBox="0 0 24 24"><path d="m18 6-12 12M6 6l12 12"/></svg>
      </IconButton>
    </div>

    <form onsubmit={createEntry}>
      <Dropdown id="new-entry-type" bind:value={newRecordType} label="Тип записи" options={recordTypeOptions}/>
      <Input id="new-entry-title" name="title" autocomplete="off" bind:value={newTitle} label="Название" class="form-label" placeholder="Например, GitHub" required maxLength={160}/>
      <Input id="new-entry-username" name="username" autocomplete="username" bind:value={newUsername} label="Имя пользователя" class="form-label" placeholder="user@example.com" maxLength={512}/>
      <Input id="new-entry-password" name="password" type="password" autocomplete="new-password" bind:value={newPassword} label="Пароль / секретный ключ" class="form-label" placeholder="Введите секрет" maxLength={4096}/>
      <Input id="new-entry-website" name="website" autocomplete="url" type="text" bind:value={newWebsite} label="Веб-сайт / адрес" class="form-label" placeholder="https://example.com" maxLength={2048}/>
      <label class="form-label" for="new-entry-notes">Защищённая заметка</label>
      <textarea id="new-entry-notes" name="notes" bind:value={newNotes} maxlength="32768" rows="4" placeholder="Дополнительные данные, recovery codes, параметры доступа..."></textarea>
      <Dropdown id="new-entry-category" bind:value={newCategory} label="Категория" options={categoryOptions}/>

      <div class="modal-warning">
        <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/></svg>
        Каждая запись шифруется отдельным ключом. SQLite не хранит эти поля открытым текстом.
      </div>

      <div class="modal-actions">
        <Button type="button" variant="secondary" class="secondary-button" onclick={() => { appState.showCreateModal = false; resetEntryForm(); }}>Отмена</Button>
        <Button type="submit" class="primary-button" disabled={isSavingEntry}>
          <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
          {isSavingEntry ? "Сохранение..." : editingEntryId ? "Сохранить изменения" : "Добавить запись"}
        </Button>
      </div>
    </form>
  </section>
</Dialog>

<NotificationHost />

<style>
  .security-settings-card {
    display: flex;
    flex-direction: column;
    gap: 22px;
    padding: 22px;
    background: var(--vx-panel, #1a202a);
    border: 1px solid var(--vx-border);
    border-radius: 12px;
  }
  .security-settings-heading { display: flex; align-items: flex-start; gap: 14px; }
  .security-settings-heading h2 { margin: 0 0 5px; color: var(--vx-text); font-size: 15px; }
  .security-settings-heading p { margin: 0; color: var(--vx-text-muted); font-size: 11px; line-height: 1.6; }
  .security-control-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px; }
  .security-toggle { display: flex; align-items: flex-start; gap: 11px; padding: 14px; border: 1px solid var(--vx-border); border-radius: 9px; cursor: pointer; }
  .security-toggle input { margin-top: 3px; accent-color: var(--vx-accent); }
  .security-toggle-copy { display: flex; flex-direction: column; gap: 4px; }
  .security-toggle-copy strong { color: var(--vx-text); font-size: 11px; }
  .security-toggle-copy span { color: var(--vx-text-muted); font-size: 10px; line-height: 1.5; }
  .security-settings-footer { display: flex; align-items: center; justify-content: space-between; gap: 18px; padding-top: 16px; border-top: 1px solid var(--vx-border); }
  .security-settings-footer > div { display: flex; flex-direction: column; gap: 4px; }
  .security-settings-footer strong { color: var(--vx-text); font-size: 10px; }
  .security-settings-footer span { color: var(--vx-text-muted); font-size: 9px; line-height: 1.5; }
  .settings-link { padding: 6px 10px; color: var(--vx-accent); background: transparent; border: 1px solid var(--vx-border); border-radius: 7px; cursor: pointer; font: inherit; font-size: 10px; }
  .settings-link:hover { background: rgba(87,152,255,.08); }
  @media (max-width: 760px) {
    .security-control-grid { grid-template-columns: 1fr; }
    .security-settings-footer { align-items: flex-start; flex-direction: column; }
  }

  .create-modal textarea {
    width: 100%;
    min-height: 92px;
    resize: vertical;
    padding: 10px 11px;
    color: var(--vx-text);
    background: #121720;
    border: 1px solid var(--vx-border-strong);
    border-radius: 8px;
    outline: none;
    font: inherit;
    font-size: 11px;
  }
  .create-modal textarea:focus {
    border-color: var(--vx-accent);
    box-shadow: 0 0 0 3px rgba(87,152,255,.09);
  }
  .create-modal textarea::placeholder { color: var(--vx-text-muted); }
</style>