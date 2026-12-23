
<script lang="ts">
  import { onMount } from "svelte";
  import { emit, listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import VaultAccess from "$lib/features/auth/VaultAccess.svelte";
  import QuickAccess from "$lib/features/tray/QuickAccess.svelte";
  import IconPicker from "$lib/features/vault/IconPicker.svelte";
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
    listCategories,
    createCategory,
    renameCategory,
    deleteCategory,
    renameTag,
    deleteTag,
    listTagCatalog,
    importLegacyTagCatalog,
    createTagCatalog,
    updateTagCatalog,
    deleteTagCatalog,
    generatePassword,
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
    CategoryDto,
    TagCatalogDto,
    CredentialPayloadDto,
    CredentialRecordType,
    SecuritySettingsDto,
    VaultRuntimeStatusDto
  } from "$lib/types/ipc";
  import type { VaultEntryViewModel } from "$lib/types/vault";
  import { settingsState } from "$lib/stores/settings.svelte";

  // Черновик формы остаётся в памяти окна при закрытии диалога.
  // После сохранения или блокировки Vault пароль и остальные поля очищаются.
  let newTitle = $state("");
  let newUsername = $state("");
  let newPassword = $state("");
  let newWebsite = $state("");
  let newNotes = $state("");
  let newCategory = $state("Личные");
  let newRecordType = $state<string>("login");
  let newIcon = $state("🌐");
  let newIconUrl = $state("");
  let iconColor = $state("#f4f7fb");
  let newTags = $state("");
  let tagTextColor = $state("#e6efff");
  let tagBackgroundColor = $state("#263b5b");
  let tagBorderColor = $state("#4c78b8");
  let titleBold = $state(false);
  let titleItalic = $state(false);
  let titleUnderline = $state(false);
  let titleGlow = $state(false);
  let titleColor = $state("#f4f7fb");
  let titleBackground = $state("#1b2432");
  let editingEntryId = $state<string | null>(null);
  let isSavingEntry = $state(false);
  let isGeneratingEntryPassword = $state(false);
  let isSavingCategory = $state(false);
  let newCategoryName = $state("");
  let showCreateCategoryModal = $state(false);
  let customCategories = $state<CategoryDto[]>([]);
  let tagCatalog = $state<TagCatalogDto[]>([]);
  let legacyTagsImported = $state(false);
  let tagCatalogSearch = $state("");
  let tagCatalogSort = $state<"name-asc" | "name-desc" | "updated-desc" | "updated-asc">("name-asc");
  let selectedCatalogTagIds = $state<string[]>([]);
  let showTagCatalog = $state(false);
  let newCatalogTagName = $state("");
  let newCatalogTagTextColor = $state("#e6efff");
  let newCatalogTagBackgroundColor = $state("#263b5b");
  let newCatalogTagBorderColor = $state("#4c78b8");
  let isSavingCatalogTag = $state(false);
  let editingCatalogTagId = $state("");
  let isSavingSecuritySettings = $state(false);
  let autoLockMinutesOption = $state("5");
  let clipboardClearSecondsOption = $state("30");
  let idleTimer: number | undefined;
  let lastActivitySentAt = 0;
  let resetIdleTimer: () => void = () => {};
  let isQuickAccessWindow = $state(false);

  const builtInCategories = ["Работа", "Личные", "Игры", "Социальные"];
  const iconOptions = [
    "🌐", "🔐", "🔑", "💼", "🎮", "💳", "📧", "☁️",
    "🏦", "🛒", "📱", "🖥️", "📡", "🗝️", "📁", "📝",
    "🛡️", "⭐", "🏠", "🚀", "🔧", "🎵", "📷", "🧩"
  ];

  let categories = $derived.by(() => {
    const known = new Set([
      ...builtInCategories,
      ...customCategories.map((category) => category.name)
    ]);
    const previouslySaved = Array.from(
      new Set(vaultState.entries.map((entry) => entry.category).filter(Boolean))
    ).filter((name) => !known.has(name));

    return [
      ...builtInCategories.map((name) => ({ id: name, label: name })),
      ...customCategories.map((category) => ({ id: category.name, label: category.name, categoryId: category.id })),
      ...previouslySaved.map((name) => ({ id: name, label: name }))
    ];
  });
  let categoryOptions = $derived(
    categories.map((category) => ({ value: category.id, label: category.label }))
  );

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
  let visibleTagCatalog = $derived.by(() => {
    const query = tagCatalogSearch.trim().toLocaleLowerCase();
    const filtered = tagCatalog.filter((tag) => tag.name.toLocaleLowerCase().includes(query));
    return filtered.sort((left, right) => {
      if (tagCatalogSort === "name-desc") return right.name.localeCompare(left.name, "ru");
      if (tagCatalogSort === "updated-desc") return right.updatedAt - left.updatedAt;
      if (tagCatalogSort === "updated-asc") return left.updatedAt - right.updatedAt;
      return left.name.localeCompare(right.name, "ru");
    });
  });
  let allVisibleCatalogTagsSelected = $derived(
    visibleTagCatalog.length > 0
      && visibleTagCatalog.every((tag) => selectedCatalogTagIds.includes(tag.id))
  );

  async function refreshEntries(): Promise<void> {
    const entries = await loadVaultEntries();
    setVaultEntries(entries);
  }

  async function refreshCategories(): Promise<void> {
    customCategories = await listCategories();
  }

  async function refreshTagCatalog(): Promise<void> {
    if (!legacyTagsImported) {
      const importedCount = await importLegacyTagCatalog();
      legacyTagsImported = true;
      if (importedCount > 0) {
        notify(`Импортировано старых тегов: ${importedCount}`);
      }
    }
    tagCatalog = await listTagCatalog();
  }

  async function saveCatalogTag(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (isSavingCatalogTag) return;
    isSavingCatalogTag = true;
    try {
      if (editingCatalogTagId) {
        const existing = tagCatalog.find((tag) => tag.id === editingCatalogTagId);
        if (!existing) throw new Error("Тег больше не существует");
        await updateTagCatalog({
          id: existing.id,
          name: newCatalogTagName.trim(),
          textColor: newCatalogTagTextColor,
          backgroundColor: newCatalogTagBackgroundColor,
          borderColor: newCatalogTagBorderColor
        });
        notify("Тег и его оформление обновлены");
      } else {
        await createTagCatalog({
          name: newCatalogTagName.trim(),
          textColor: newCatalogTagTextColor,
          backgroundColor: newCatalogTagBackgroundColor,
          borderColor: newCatalogTagBorderColor
        });
        notify("Тег добавлен в глобальный каталог");
      }
      await Promise.all([refreshTagCatalog(), refreshEntries()]);
      resetCatalogTagForm();
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось сохранить тег", "error");
    } finally {
      isSavingCatalogTag = false;
    }
  }

  function editCatalogTag(tag: TagCatalogDto): void {
    editingCatalogTagId = tag.id;
    newCatalogTagName = tag.name;
    newCatalogTagTextColor = tag.textColor;
    newCatalogTagBackgroundColor = tag.backgroundColor;
    newCatalogTagBorderColor = tag.borderColor;
    showTagCatalog = true;
  }

  function resetCatalogTagForm(): void {
    editingCatalogTagId = "";
    newCatalogTagName = "";
    newCatalogTagTextColor = "#e6efff";
    newCatalogTagBackgroundColor = "#263b5b";
    newCatalogTagBorderColor = "#4c78b8";
  }

  async function removeCatalogTag(id: string): Promise<void> {
    if (!window.confirm("Удалить тег из каталога и всех связанных записей?")) return;
    try {
      const affected = await deleteTagCatalog(id);
      selectedCatalogTagIds = selectedCatalogTagIds.filter((selectedId) => selectedId !== id);
      await Promise.all([refreshTagCatalog(), refreshEntries()]);
      notify(`Тег удалён. Обновлено записей: ${affected}`);
      if (editingCatalogTagId === id) resetCatalogTagForm();
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось удалить тег", "error");
    }
  }

  function toggleCatalogTagSelection(id: string): void {
    selectedCatalogTagIds = selectedCatalogTagIds.includes(id)
      ? selectedCatalogTagIds.filter((selectedId) => selectedId !== id)
      : [...selectedCatalogTagIds, id];
  }

  function toggleVisibleCatalogTagSelection(): void {
    const visibleIds = visibleTagCatalog.map((tag) => tag.id);
    selectedCatalogTagIds = allVisibleCatalogTagsSelected
      ? selectedCatalogTagIds.filter((id) => !visibleIds.includes(id))
      : Array.from(new Set([...selectedCatalogTagIds, ...visibleIds]));
  }

  async function removeSelectedCatalogTags(): Promise<void> {
    const ids = selectedCatalogTagIds.filter((id) => tagCatalog.some((tag) => tag.id === id));
    if (ids.length === 0 || !window.confirm(`Удалить выбранные теги (${ids.length}) и убрать их из связанных записей?`)) return;
    try {
      let affectedEntries = 0;
      for (const id of ids) {
        affectedEntries += await deleteTagCatalog(id);
      }
      selectedCatalogTagIds = [];
      await Promise.all([refreshTagCatalog(), refreshEntries()]);
      notify(`Удалено тегов: ${ids.length}. Обновлений записей: ${affectedEntries}`);
      if (ids.includes(editingCatalogTagId)) resetCatalogTagForm();
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось удалить выбранные теги", "error");
      await Promise.all([refreshTagCatalog(), refreshEntries()]);
    }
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
          await Promise.all([refreshEntries(), refreshCategories(), refreshTagCatalog()]);
          scheduleIdleLock();
        } else {
          setVaultEntries([]);
          customCategories = [];
          tagCatalog = [];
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
    customCategories = [];
    tagCatalog = [];
    legacyTagsImported = false;
    selectedCatalogTagIds = [];
    resetCatalogTagForm();
    resetEntryForm();
    appState.showVaultAccess = true;
    appState.showCreateModal = false;
    showCreateCategoryModal = false;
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
      await Promise.all([refreshEntries(), refreshCategories(), refreshTagCatalog()]);
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось загрузить записи и категории", "error");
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
    newIcon = "🌐";
    newIconUrl = "";
    iconColor = "#f4f7fb";
    newTags = "";
    tagTextColor = "#e6efff";
    tagBackgroundColor = "#263b5b";
    tagBorderColor = "#4c78b8";
    titleBold = false;
    titleItalic = false;
    titleUnderline = false;
    titleGlow = false;
    titleColor = "#f4f7fb";
    titleBackground = "#1b2432";
    editingEntryId = null;
  }

  function openCreateModal(): void {
    // Закрытие диалога не сбрасывает черновик, поэтому повторный вызов просто открывает его.
    if (editingEntryId !== null) resetEntryForm();
    appState.showCreateModal = true;
  }

  function openEditModal(entry: VaultEntryViewModel): void {
    // Повторное открытие той же редактируемой записи восстанавливает черновик изменений.
    if (editingEntryId !== entry.id) {
      newTitle = entry.title;
      newUsername = entry.username;
      newPassword = entry.password;
      newWebsite = entry.website;
      newNotes = entry.notes;
      newCategory = entry.category || "Личные";
      newRecordType = entry.recordType;
      newIcon = entry.icon || "🌐";
      newIconUrl = entry.iconUrl || "";
      iconColor = entry.iconColor ?? "#f4f7fb";
      newTags = (entry.tags ?? []).map((tag) => tag.name).join(", ");
      const firstTag = entry.tags?.[0];
      tagTextColor = firstTag?.textColor ?? "#e6efff";
      tagBackgroundColor = firstTag?.backgroundColor ?? "#263b5b";
      tagBorderColor = firstTag?.borderColor ?? "#4c78b8";
      titleBold = entry.titleStyle?.bold ?? false;
      titleItalic = entry.titleStyle?.italic ?? false;
      titleUnderline = entry.titleStyle?.underline ?? false;
      titleGlow = entry.titleStyle?.glow ?? false;
      titleColor = entry.titleStyle?.color ?? "#f4f7fb";
      titleBackground = entry.titleStyle?.background ?? "#1b2432";
      editingEntryId = entry.id;
    }
    appState.showCreateModal = true;
  }

  function resolveCustomIconUrl(value: string): string | null {
    try {
      const parsed = new URL(value.trim());
      if (
        (parsed.protocol !== "https:" && parsed.protocol !== "http:") ||
        parsed.username ||
        parsed.password
      ) return null;
      return parsed.toString();
    } catch {
      return null;
    }
  }

  async function generateEntryPassword(): Promise<void> {
    if (isGeneratingEntryPassword) return;
    isGeneratingEntryPassword = true;
    try {
      const result = await generatePassword({
        length: 24,
        uppercase: true,
        lowercase: true,
        numbers: true,
        symbols: true
      });
      newPassword = result.password;
      notify("Пароль сгенерирован криптографическим генератором Rust");
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось сгенерировать пароль", "error");
    } finally {
      isGeneratingEntryPassword = false;
    }
  }

  async function renameExistingCategory(categoryId: string, currentName: string): Promise<void> {
    const requestedName = window.prompt(`Новое название категории «${currentName}»:`, currentName);
    if (requestedName === null || !requestedName.trim()) return;
    try {
      const updated = await renameCategory(categoryId, requestedName.trim());
      await Promise.all([refreshCategories(), refreshEntries()]);
      if (newCategory === currentName) newCategory = updated.name;
      notify(`Категория «${currentName}» переименована`);
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось переименовать категорию", "error");
    }
  }

  async function deleteExistingCategory(categoryId: string, currentName: string): Promise<void> {
    const destination = window.prompt(
      `Куда перенести записи из «${currentName}»? Введите название существующей категории:`,
      "Личные"
    );
    if (destination === null || !destination.trim()) return;
    if (!window.confirm(`Удалить категорию «${currentName}»? Все её записи будут перенесены в «${destination.trim()}».`)) return;
    try {
      await deleteCategory(categoryId, destination.trim());
      await Promise.all([refreshCategories(), refreshEntries()]);
      if (newCategory === currentName) newCategory = destination.trim();
      notify(`Категория «${currentName}» удалена, записи перенесены`);
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось удалить категорию", "error");
    }
  }

  async function saveNewCategory(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const name = newCategoryName.trim();
    if (!name) {
      notify("Введите название категории", "warning");
      return;
    }
    if (isSavingCategory) return;
    isSavingCategory = true;
    try {
      const category = await createCategory(name);
      customCategories = [...customCategories, category];
      newCategory = category.name;
      newCategoryName = "";
      showCreateCategoryModal = false;
      notify("Пользовательская категория сохранена в зашифрованном хранилище");
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось создать категорию", "error");
    } finally {
      isSavingCategory = false;
    }
  }

  async function handleRenameTag(id: string, name: string): Promise<void> {
    try {
      const catalogTag = tagCatalog.find((tag) => tag.id === id);
      if (catalogTag) {
        await updateTagCatalog({
          id,
          name,
          textColor: catalogTag.textColor,
          backgroundColor: catalogTag.backgroundColor,
          borderColor: catalogTag.borderColor
        });
        await Promise.all([refreshTagCatalog(), refreshEntries()]);
        notify("Тег переименован в каталоге и связанных записях");
        return;
      }
      const affected = await renameTag(id, name);
      await refreshEntries();
      notify(`Тег переименован в ${affected} записях`);
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось переименовать тег", "error");
    }
  }

  async function handleDeleteTag(id: string): Promise<void> {
    if (!id) return;
    try {
      const catalogTag = tagCatalog.some((tag) => tag.id === id);
      const affected = catalogTag
        ? await deleteTagCatalog(id)
        : await deleteTag(id);
      await Promise.all([refreshTagCatalog(), refreshEntries()]);
      notify(`Тег удалён из каталога и ${affected} записей`);
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось удалить тег", "error");
    }
  }

  function buildEntryTags(): CredentialPayloadDto["tags"] {
    const existing = vaultState.entries.find((entry) => entry.id === editingEntryId)?.tags ?? [];
    const names = Array.from(
      new Map(
        newTags.split(",")
          .map((name) => name.trim())
          .filter(Boolean)
          .map((name) => [name.toLocaleLowerCase(), name])
      ).values()
    );
    return names.map((name) => ({
      id: tagCatalog.find((tag) => tag.name.toLocaleLowerCase() === name.toLocaleLowerCase())?.id
        ?? existing.find((tag) => tag.name.toLocaleLowerCase() === name.toLocaleLowerCase())?.id
        ?? crypto.randomUUID(),
      name,
      textColor: tagCatalog.find((tag) => tag.name.toLocaleLowerCase() === name.toLocaleLowerCase())?.textColor ?? tagTextColor,
      backgroundColor: tagCatalog.find((tag) => tag.name.toLocaleLowerCase() === name.toLocaleLowerCase())?.backgroundColor ?? tagBackgroundColor,
      borderColor: tagCatalog.find((tag) => tag.name.toLocaleLowerCase() === name.toLocaleLowerCase())?.borderColor ?? tagBorderColor
    }));
  }

  function buildTitleStyle(): CredentialPayloadDto["titleStyle"] {
    return {
      bold: titleBold,
      italic: titleItalic,
      underline: titleUnderline,
      glow: titleGlow,
      color: titleColor,
      background: titleBackground
    };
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
      icon: entry.icon,
      iconUrl: entry.iconUrl,
      iconColor: entry.iconColor ?? "#f4f7fb",
      tags: entry.tags ?? [],
      titleStyle: entry.titleStyle ?? {
        bold: false,
        italic: false,
        underline: false,
        glow: false,
        color: "#f4f7fb",
        background: "#1b2432"
      },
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

    // Считаем уникальные имена, чтобы повтор одного тега не блокировал сохранение.
    const tagCount = new Set(
      newTags.split(",").map((name) => name.trim().toLocaleLowerCase()).filter(Boolean)
    ).size;
    if (tagCount > 8) {
      notify("К одной записи можно добавить не более 8 тегов", "warning");
      return;
    }

    if (isSavingEntry) return;

    const manualIconUrl = newIconUrl.trim();
    const resolvedIconUrl = manualIconUrl ? resolveCustomIconUrl(manualIconUrl) : null;
    if (manualIconUrl && !resolvedIconUrl) {
      notify("URL иконки должен быть корректным HTTP- или HTTPS-адресом", "warning");
      return;
    }

    isSavingEntry = true;

    const payload: CredentialPayloadDto = {
      recordType: newRecordType as CredentialRecordType,
      title: newTitle.trim(),
      username: newUsername.trim(),
      password: newPassword,
      website: newWebsite.trim(),
      notes: newNotes,
      category: newCategory,
      icon: newIcon,
      iconUrl: resolvedIconUrl ?? "",
      iconColor,
      tags: buildEntryTags(),
      titleStyle: buildTitleStyle(),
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
    {categories}
    onNavigate={selectSection}
    onAddCategory={() => showCreateCategoryModal = true}
    onRenameCategory={renameExistingCategory}
    onDeleteCategory={deleteExistingCategory}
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

        <section class="tag-catalog-panel">
          <div class="tag-catalog-heading">
            <div>
              <strong>Глобальный каталог тегов</strong>
              <span>{tagCatalog.length} тегов · теги можно создавать без привязки к записям</span>
            </div>
            <Button class="secondary-button" variant="secondary" onclick={() => showTagCatalog = !showTagCatalog}>
              {showTagCatalog ? "Скрыть" : "Управлять тегами"}
            </Button>
          </div>
          {#if showTagCatalog}
            <form class="tag-catalog-form" onsubmit={saveCatalogTag}>
              <Input id="catalog-tag-name" name="tagName" bind:value={newCatalogTagName} label="Название тега" placeholder="Например, Работа" required maxLength={32}/>
              <label>Текст <input type="color" bind:value={newCatalogTagTextColor}/></label>
              <label>Фон <input type="color" bind:value={newCatalogTagBackgroundColor}/></label>
              <label>Граница <input type="color" bind:value={newCatalogTagBorderColor}/></label>
              <Button class="primary-button" type="submit" disabled={isSavingCatalogTag || !newCatalogTagName.trim()}>
                {isSavingCatalogTag ? "Сохранение..." : editingCatalogTagId ? "Сохранить тег" : "Создать тег"}
              </Button>
              {#if editingCatalogTagId}
                <Button class="secondary-button" variant="secondary" type="button" onclick={resetCatalogTagForm}>Отмена</Button>
              {/if}
            </form>
            <div class="tag-catalog-tools">
              <input
                class="tag-catalog-search"
                type="search"
                bind:value={tagCatalogSearch}
                placeholder="Поиск по названию..."
                aria-label="Поиск тегов"
              />
              <select class="tag-catalog-sort" bind:value={tagCatalogSort} aria-label="Сортировка тегов">
                <option value="name-asc">Название: А—Я</option>
                <option value="name-desc">Название: Я—А</option>
                <option value="updated-desc">Сначала изменённые</option>
                <option value="updated-asc">Сначала старые</option>
              </select>
            </div>
            {#if visibleTagCatalog.length > 0}
              <div class="tag-catalog-selection">
                <label>
                  <input type="checkbox" checked={allVisibleCatalogTagsSelected} onchange={toggleVisibleCatalogTagSelection}/>
                  Выбрать видимые ({visibleTagCatalog.length})
                </label>
                <span>Выбрано: {selectedCatalogTagIds.length}</span>
                <button type="button" class="danger" disabled={selectedCatalogTagIds.length === 0} onclick={removeSelectedCatalogTags}>
                  Удалить выбранные
                </button>
              </div>
            {/if}
            <div class="tag-catalog-list">
              {#each visibleTagCatalog as tag (tag.id)}
                <div class="tag-catalog-item">
                  <input
                    type="checkbox"
                    checked={selectedCatalogTagIds.includes(tag.id)}
                    onchange={() => toggleCatalogTagSelection(tag.id)}
                    aria-label={`Выбрать тег ${tag.name}`}
                  />
                  <span class="tag-catalog-chip" style:color={tag.textColor} style:background-color={tag.backgroundColor} style:border-color={tag.borderColor}>{tag.name}</span>
                  <span class="tag-catalog-date">{new Date(tag.updatedAt * 1000).toLocaleDateString()}</span>
                  <button type="button" onclick={() => editCatalogTag(tag)}>Изменить</button>
                  <button type="button" class="danger" onclick={() => removeCatalogTag(tag.id)}>Удалить</button>
                </div>
              {/each}
              {#if tagCatalog.length === 0}
                <p class="tag-catalog-empty">Каталог пуст. Создайте первый тег — он сохранится даже без записей.</p>
              {:else if visibleTagCatalog.length === 0}
                <p class="tag-catalog-empty">По запросу «{tagCatalogSearch}» ничего не найдено.</p>
              {/if}
            </div>
          {/if}
        </section>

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
          onRenameTag={handleRenameTag}
          onDeleteTag={handleDeleteTag}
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

<Dialog bind:open={appState.showCreateModal} title={editingEntryId ? "Редактировать запись" : "Добавить запись"} class="modal-backdrop">
  <section class="create-modal">
    <div class="modal-heading">
      <div>
        <span class="section-overline">{editingEntryId ? "ИЗМЕНЕНИЕ ЗАПИСИ" : "НОВАЯ ЗАПИСЬ"}</span>
        <h2 id="modal-title">{editingEntryId ? "Редактировать запись" : "Добавить запись"}</h2>
        <p>Данные будут зашифрованы до сохранения в SQLite.</p>
      </div>
      <IconButton class="icon-button" title="Закрыть" ariaLabel="Закрыть окно" onclick={() => { appState.showCreateModal = false; }}>
        <svg viewBox="0 0 24 24"><path d="m18 6-12 12M6 6l12 12"/></svg>
      </IconButton>
    </div>

    <form onsubmit={createEntry}>
      <Dropdown id="new-entry-type" bind:value={newRecordType} label="Тип записи" options={recordTypeOptions}/>
      <Input id="new-entry-title" name="title" autocomplete="off" bind:value={newTitle} label="Название" class="form-label" placeholder="Например, GitHub" required maxLength={160}/>
      <Input id="new-entry-username" name="username" autocomplete="username" bind:value={newUsername} label="Имя пользователя" class="form-label" placeholder="user@example.com" maxLength={512}/>
      <div class="entry-password-field">
        <div class="entry-password-heading">
          <label for="new-entry-password">Пароль / секретный ключ</label>
          <button type="button" class="entry-generate-button" onclick={generateEntryPassword} disabled={isGeneratingEntryPassword}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.6 9A7 7 0 0 1 18 6l2 6M4 12l2 6a7 7 0 0 0 12.4-3"/></svg>
            {isGeneratingEntryPassword ? "Генерация..." : "Сгенерировать"}
          </button>
        </div>
        <input id="new-entry-password" name="password" type="password" autocomplete="new-password" bind:value={newPassword} maxlength="4096" placeholder="Введите секрет или сгенерируйте пароль"/>
      </div>
      <Input id="new-entry-website" name="website" autocomplete="url" type="text" bind:value={newWebsite} label="Веб-сайт / адрес" class="form-label" placeholder="https://example.com" maxLength={2048}/>
      <div class="entry-icon-picker">
        <span class="form-label">Иконка записи</span>
        <IconPicker value={newIcon} onChange={(icon) => newIcon = icon}/>
        <div class="icon-color-control">
          <label for="new-entry-icon-color">Цвет символа</label>
          <input id="new-entry-icon-color" type="color" bind:value={iconColor}/>
          <span class="icon-color-preview" style:color={iconColor}>{newIcon}</span>
        </div>
      </div>
      <Input id="new-entry-icon-url" name="iconUrl" autocomplete="url" type="url" bind:value={newIconUrl} label="URL собственной иконки (необязательно)" class="form-label" placeholder="https://example.com/icon.png" maxLength={2048}/>
      <p class="entry-icon-hint">Без собственного URL Vaultix попробует загрузить /favicon.ico с указанного сайта. Если файл недоступен, останется выбранный символ. Удалённый сайт получит обычный запрос на загрузку иконки; referrer не передаётся.</p>
      <label class="form-label" for="new-entry-notes">Защищённая заметка</label>
      <textarea id="new-entry-notes" name="notes" bind:value={newNotes} maxlength="32768" rows="4" placeholder="Дополнительные данные, recovery codes, параметры доступа..."></textarea>

      <section class="entry-customization">
        <div class="customization-heading">
          <strong>Теги записи</strong>
          <span>Добавляйте, переименовывайте или удаляйте теги через список. Максимум 8.</span>
        </div>
        <Input id="new-entry-tags" name="tags" autocomplete="off" bind:value={newTags} label="Теги через запятую" class="form-label" placeholder="Работа, Финансы, Важное" maxLength={260}/>
        <div class="customization-colors">
          <label>Текст <input type="color" bind:value={tagTextColor}/></label>
          <label>Фон <input type="color" bind:value={tagBackgroundColor}/></label>
          <label>Граница <input type="color" bind:value={tagBorderColor}/></label>
        </div>
        <div class="tag-preview">
          {#each buildEntryTags() as tag (tag.id)}
            <span style:color={tag.textColor} style:background-color={tag.backgroundColor} style:border-color={tag.borderColor}>{tag.name}</span>
          {/each}
        </div>
      </section>

      <section class="entry-customization">
        <div class="customization-heading">
          <strong>Оформление названия</strong>
          <span>Оформление сохраняется в зашифрованной записи.</span>
        </div>
        <div class="title-style-controls">
          <label><input type="checkbox" bind:checked={titleBold}/> Жирный</label>
          <label><input type="checkbox" bind:checked={titleItalic}/> Курсив</label>
          <label><input type="checkbox" bind:checked={titleUnderline}/> Подчёркивание</label>
          <label><input type="checkbox" bind:checked={titleGlow}/> Свечение</label>
          <label>Цвет текста <input type="color" bind:value={titleColor}/></label>
          <label>Подсветка <input type="color" bind:value={titleBackground}/></label>
        </div>
        <div class="title-style-preview" style:color={titleColor} style:background-color={titleBackground} style:font-weight={titleBold ? "700" : "500"} style:font-style={titleItalic ? "italic" : "normal"} style:text-decoration={titleUnderline ? "underline" : "none"} style:text-shadow={titleGlow ? `0 0 8px ${titleColor}, 0 0 16px ${titleColor}` : "none"}>
          {newTitle.trim() || "Предпросмотр названия"}
        </div>
      </section>

      <div class="entry-category-row">
        <Dropdown id="new-entry-category" bind:value={newCategory} label="Категория" options={categoryOptions}/>
        <button type="button" class="entry-category-add" title="Создать категорию" aria-label="Создать категорию" onclick={() => showCreateCategoryModal = true}>+</button>
      </div>

      <div class="modal-warning">
        <svg viewBox="0 0 24 24"><path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/></svg>
        Каждая запись шифруется отдельным ключом. SQLite не хранит эти поля открытым текстом.
      </div>

      <div class="modal-actions">
        <Button type="button" variant="secondary" class="secondary-button" onclick={() => { appState.showCreateModal = false; }}>Отмена</Button>
        <Button type="submit" class="primary-button" disabled={isSavingEntry}>
          <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
          {isSavingEntry ? "Сохранение..." : editingEntryId ? "Сохранить изменения" : "Добавить запись"}
        </Button>
      </div>
    </form>
  </section>
</Dialog>

<Dialog bind:open={showCreateCategoryModal} title="Новая категория" class="modal-backdrop">
  <section class="create-modal category-modal">
    <div class="modal-heading">
      <div>
        <span class="section-overline">ПОЛЬЗОВАТЕЛЬСКАЯ КАТЕГОРИЯ</span>
        <h2>Создать категорию</h2>
        <p>Название будет зашифровано перед сохранением в локальную базу.</p>
      </div>
      <IconButton class="icon-button" title="Закрыть" ariaLabel="Закрыть окно" onclick={() => showCreateCategoryModal = false}>
        <svg viewBox="0 0 24 24"><path d="m18 6-12 12M6 6l12 12"/></svg>
      </IconButton>
    </div>
    <form onsubmit={saveNewCategory}>
      <Input id="new-category-name" name="categoryName" autocomplete="off" bind:value={newCategoryName} label="Название категории" class="form-label" placeholder="Например, Финансы" required maxLength={40}/>
      <div class="modal-actions">
        <Button type="button" variant="secondary" class="secondary-button" onclick={() => showCreateCategoryModal = false}>Отмена</Button>
        <Button type="submit" class="primary-button" disabled={isSavingCategory}>{isSavingCategory ? "Сохранение..." : "Создать категорию"}</Button>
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



  .entry-password-field, .entry-icon-picker { display: flex; flex-direction: column; gap: 8px; }
  .entry-password-heading { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .entry-password-heading label, .entry-icon-picker > .form-label { color: var(--vx-text-secondary); font-size: 10px; font-weight: 600; }
  .entry-password-field > input {
    width: 100%; min-width: 0; height: 39px; padding: 0 11px;
    border: 1px solid var(--vx-border-strong); border-radius: 8px; outline: none;
    color: var(--vx-text); background: #121720; font: inherit; font-size: 11px;
  }
  .entry-password-field > input:focus { border-color: var(--vx-accent); box-shadow: 0 0 0 3px rgba(87,152,255,.09); }
  .entry-generate-button {
    display: inline-flex; align-items: center; gap: 5px; min-height: 27px; padding: 0 8px;
    border: 1px solid rgba(87,152,255,.35); border-radius: 6px;
    color: #9fc4ff; background: rgba(87,152,255,.08); cursor: pointer;
    font: inherit; font-size: 9px; font-weight: 650;
  }
  .entry-generate-button:hover:not(:disabled) { border-color: var(--vx-accent); background: rgba(87,152,255,.15); }
  .entry-generate-button:disabled { opacity: .55; cursor: wait; }
  .entry-generate-button svg { width: 13px; height: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .entry-icon-grid { display: grid; grid-template-columns: repeat(8,minmax(30px,1fr)); gap: 6px; }
  .entry-icon-grid button {
    display: grid; min-width: 0; aspect-ratio: 1; place-items: center; padding: 0;
    border: 1px solid var(--vx-border); border-radius: 7px; color: var(--vx-text);
    background: #121720; cursor: pointer; font-size: 18px;
  }
  .entry-icon-grid button:hover, .entry-icon-grid button.active { border-color: var(--vx-accent); background: rgba(87,152,255,.14); box-shadow: 0 0 0 1px rgba(87,152,255,.18); }
  .entry-icon-hint { margin: -2px 0 0; color: var(--vx-text-muted); font-size: 9px; line-height: 1.5; }
  @media (max-width: 560px) {
    .entry-icon-grid { grid-template-columns: repeat(6,minmax(30px,1fr)); }
    .entry-password-heading { align-items: flex-start; flex-direction: column; }
  }



  .entry-customization {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--vx-border);
    border-radius: 9px;
    background: rgba(18, 23, 32, .55);
  }
  .customization-heading { display: flex; flex-direction: column; gap: 3px; }
  .customization-heading strong { color: var(--vx-text); font-size: 11px; }
  .customization-heading span { color: var(--vx-text-muted); font-size: 9px; }
  .customization-colors, .title-style-controls { display: flex; flex-wrap: wrap; gap: 10px; }
  .customization-colors label, .title-style-controls label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--vx-text-secondary);
    font-size: 9px;
  }
  .customization-colors input, .title-style-controls input[type="color"] {
    width: 25px;
    height: 23px;
    padding: 1px;
    border: 1px solid var(--vx-border-strong);
    border-radius: 5px;
    background: #121720;
    cursor: pointer;
  }
  .title-style-controls input[type="checkbox"] { accent-color: var(--vx-accent); }
  .icon-color-control { display: flex; align-items: center; gap: 8px; color: var(--vx-text-secondary); font-size: 10px; }
  .icon-color-control input { width: 30px; height: 25px; padding: 1px; border: 1px solid var(--vx-border-strong); border-radius: 5px; background: #121720; cursor: pointer; }
  .icon-color-preview { display: grid; width: 30px; height: 30px; place-items: center; border: 1px solid var(--vx-border); border-radius: 7px; background: rgba(255,255,255,.04); font-size: 18px; }
  .tag-preview { display: flex; flex-wrap: wrap; gap: 5px; }
  .tag-preview span { padding: 3px 7px; border: 1px solid; border-radius: 999px; font-size: 9px; }
  .title-style-preview { width: fit-content; max-width: 100%; padding: 7px 10px; border-radius: 6px; overflow-wrap: anywhere; font-size: 12px; }

  .entry-category-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 36px;
    align-items: end;
    gap: 8px;
  }

  .entry-category-add {
    display: grid;
    width: 36px;
    height: 39px;
    place-items: center;
    border: 1px solid var(--vx-border-strong);
    border-radius: 8px;
    color: var(--vx-text-secondary);
    background: #121720;
    cursor: pointer;
    font: inherit;
    font-size: 20px;
  }

  .entry-category-add:hover {
    color: var(--vx-text);
    border-color: var(--vx-accent);
    background: rgba(87, 152, 255, .1);
  }

  .tag-catalog-panel { margin: 0 0 18px; padding: 14px; border: 1px solid var(--vx-border); border-radius: 10px; background: var(--vx-panel, #1a202a); }
  .tag-catalog-heading { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .tag-catalog-heading > div { display: flex; flex-direction: column; gap: 4px; }
  .tag-catalog-heading strong { color: var(--vx-text); font-size: 12px; }
  .tag-catalog-heading span, .tag-catalog-date, .tag-catalog-empty { color: var(--vx-text-muted); font-size: 10px; }
  .tag-catalog-form { display: flex; align-items: end; flex-wrap: wrap; gap: 10px; margin-top: 14px; }
  .tag-catalog-form > label { display: flex; align-items: center; gap: 6px; color: var(--vx-text-secondary); font-size: 10px; }
  .tag-catalog-form input[type="color"] { width: 30px; height: 28px; padding: 1px; border: 1px solid var(--vx-border); border-radius: 5px; background: transparent; }
  .tag-catalog-tools, .tag-catalog-selection { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .tag-catalog-search, .tag-catalog-sort { min-height: 34px; padding: 0 9px; border: 1px solid var(--vx-border); border-radius: 7px; color: var(--vx-text); background: #121720; font: inherit; font-size: 10px; }
  .tag-catalog-search { flex: 1 1 180px; }
  .tag-catalog-sort { flex: 0 1 190px; }
  .tag-catalog-selection { justify-content: flex-start; color: var(--vx-text-muted); font-size: 10px; }
  .tag-catalog-selection label { display: inline-flex; align-items: center; gap: 6px; }
  .tag-catalog-selection input, .tag-catalog-item > input { accent-color: var(--vx-accent); }
  .tag-catalog-selection button { padding: 5px 8px; border: 1px solid var(--vx-border); border-radius: 6px; color: #ef7777; background: transparent; cursor: pointer; font: inherit; font-size: 10px; }
  .tag-catalog-selection button:disabled { opacity: .45; cursor: not-allowed; }
  .tag-catalog-list { display: flex; flex-direction: column; gap: 7px; margin-top: 12px; }
  .tag-catalog-item { display: flex; align-items: center; gap: 9px; padding: 7px 0; border-top: 1px solid var(--vx-border); }
  .tag-catalog-item > input { flex: 0 0 auto; }
  .tag-catalog-chip { padding: 3px 8px; border: 1px solid; border-radius: 999px; font-size: 10px; }
  .tag-catalog-date { margin-right: auto; }
  .tag-catalog-item button { padding: 5px 8px; border: 1px solid var(--vx-border); border-radius: 6px; color: var(--vx-text-secondary); background: transparent; cursor: pointer; font: inherit; font-size: 10px; }
  .tag-catalog-item button.danger { color: #ef7777; }
  .tag-catalog-empty { margin: 4px 0; }
  @media (max-width: 640px) { .tag-catalog-heading { align-items: flex-start; flex-direction: column; } .tag-catalog-item { flex-wrap: wrap; } }
</style>
