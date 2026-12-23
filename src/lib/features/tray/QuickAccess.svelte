<script lang="ts">
  import { onMount } from "svelte";
  import { emit, listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import {
    createCredential,
    generatePassword,
    getSecuritySettings,
    getVaultStatus,
    lockVault,
    recordUserActivity,
    showMainWindow,
    unlockVault
  } from "$lib/services/commands";
  import type { CredentialPayloadDto, VaultRuntimeStatusDto } from "$lib/types/ipc";
  import { copySecretToClipboard } from "$lib/services/clipboard.service";

  let vaultUnlocked = $state(false);
  let isLoading = $state(true);
  let isSaving = $state(false);
  let isGenerating = $state(false);
  let masterPassword = $state("");
  let entryTitle = $state("");
  let entryUsername = $state("");
  let generatedPassword = $state("");
  let clipboardClearSeconds = $state(30);
  let message = $state("");
  let messageIsError = $state(false);
  let lastActivityAt = 0;

  onMount(() => {
    let disposed = false;
    let unlistenVaultLocked: (() => void) | undefined;
    let unlistenVaultUnlocked: (() => void) | undefined;

    // Компактное окно получает статус Vault и настройки из Rust Backend.
    void Promise.all([getVaultStatus(), getSecuritySettings()])
      .then(([status, settings]) => {
        if (!disposed) {
          vaultUnlocked = status.unlocked;
          clipboardClearSeconds = settings.clipboardClearSeconds;
        }
      })
      .catch((error: unknown) => {
        if (!disposed) {
          setMessage(error instanceof Error ? error.message : "Не удалось загрузить Vault", true);
        }
      })
      .finally(() => {
        if (!disposed) isLoading = false;
      });

    void listen<VaultRuntimeStatusDto>("vaultix://vault-unlocked", ({ payload }) => {
      vaultUnlocked = payload.unlocked;
      if (payload.unlocked) setMessage("Хранилище разблокировано", false);
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenVaultUnlocked = unlisten;
    });

    void listen("vaultix://vault-locked", () => {
      vaultUnlocked = false;
      masterPassword = "";
      generatedPassword = "";
      entryTitle = "";
      entryUsername = "";
      setMessage("Хранилище заблокировано", false);
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenVaultLocked = unlisten;
    });

    // Обновляем отметку активности только при взаимодействии с Quick Access.
    const onActivity = (): void => {
      if (!vaultUnlocked) return;
      const now = Date.now();
      if (now - lastActivityAt < 2_000) return;
      lastActivityAt = now;

      void recordUserActivity().then((status) => {
        if (!disposed && !status.unlocked) {
          vaultUnlocked = false;
          generatedPassword = "";
          setMessage("Сессия истекла. Разблокируйте Vault для сохранения.", true);
        }
      }).catch(() => {
        // Rust idle monitor остаётся источником истины, если heartbeat временно недоступен.
      });
    };

    window.addEventListener("pointerdown", onActivity, { passive: true });
    window.addEventListener("keydown", onActivity);

    return () => {
      disposed = true;
      unlistenVaultLocked?.();
      unlistenVaultUnlocked?.();
      window.removeEventListener("pointerdown", onActivity);
      window.removeEventListener("keydown", onActivity);
    };
  });

  function setMessage(value: string, isError: boolean): void {
    message = value;
    messageIsError = isError;
  }

  async function unlockFromPopup(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!masterPassword || isLoading) return;

    isLoading = true;
    setMessage("", false);
    try {
      const status = await unlockVault(masterPassword);
      vaultUnlocked = status.unlocked;
      masterPassword = "";
      await emit("vaultix://vault-unlocked", status);
      setMessage("Хранилище разблокировано", false);
    } catch (error: unknown) {
      masterPassword = "";
      setMessage(error instanceof Error ? error.message : "Не удалось разблокировать Vault", true);
    } finally {
      isLoading = false;
    }
  }

  async function generateQuickPassword(): Promise<void> {
    if (isGenerating) return;
    isGenerating = true;
    setMessage("", false);

    try {
      const result = await generatePassword({
        length: 24,
        uppercase: true,
        lowercase: true,
        numbers: true,
        symbols: true
      });
      generatedPassword = result.password;
      setMessage("Пароль создан локальным Rust Backend", false);
    } catch (error: unknown) {
      setMessage(error instanceof Error ? error.message : "Не удалось создать пароль", true);
    } finally {
      isGenerating = false;
    }
  }

  async function copyQuickPassword(): Promise<void> {
    if (!generatedPassword) return;

    try {
      const result = await copySecretToClipboard(
        generatedPassword,
        clipboardClearSeconds,
        true
      );
      setMessage(
        result.ownershipGuarded
          ? `Скопировано. Буфер очистится через ${result.clearAfterSeconds} сек.`
          : `Скопировано. Проверка очистки через ${result.clearAfterSeconds} сек.`,
        false
      );
    } catch (error: unknown) {
      setMessage(error instanceof Error ? error.message : "Не удалось скопировать пароль", true);
    }
  }

  async function saveQuickPassword(): Promise<void> {
    if (!vaultUnlocked) {
      setMessage("Сначала разблокируйте Vault", true);
      return;
    }
    if (!entryTitle.trim()) {
      setMessage("Укажите название записи", true);
      return;
    }
    if (!generatedPassword) {
      setMessage("Сначала сгенерируйте пароль", true);
      return;
    }
    if (isSaving) return;

    isSaving = true;
    setMessage("", false);
    const payload: CredentialPayloadDto = {
      recordType: "login",
      title: entryTitle.trim(),
      username: entryUsername.trim(),
      password: generatedPassword,
      website: "",
      notes: "",
      category: "Быстрый доступ",
      icon: "🔐",
      iconUrl: "",
      tags: [],
      titleStyle: {
        bold: false,
        italic: false,
        underline: false,
        glow: false,
        color: "#f4f7fb",
        background: "#1b2432"
      },
      favorite: false
    };

    try {
      await createCredential(payload);
      await emit("vaultix://credential-changed", { source: "quick-access" });
      entryTitle = "";
      entryUsername = "";
      generatedPassword = "";
      setMessage("Запись зашифрована и сохранена в Vault", false);
    } catch (error: unknown) {
      setMessage(error instanceof Error ? error.message : "Не удалось сохранить запись", true);
    } finally {
      isSaving = false;
    }
  }

  async function lockFromPopup(): Promise<void> {
    try {
      await lockVault();
      vaultUnlocked = false;
      masterPassword = "";
      generatedPassword = "";
      entryTitle = "";
      entryUsername = "";
      setMessage("Хранилище заблокировано", false);
    } catch (error: unknown) {
      setMessage(error instanceof Error ? error.message : "Не удалось заблокировать Vault", true);
    }
  }

  async function openMainWindow(): Promise<void> {
    try {
      await showMainWindow();
    } catch (error: unknown) {
      setMessage(error instanceof Error ? error.message : "Не удалось открыть основное окно", true);
    }
  }

  async function closeQuickAccess(): Promise<void> {
    try {
      await getCurrentWindow().hide();
    } catch (error: unknown) {
      setMessage(error instanceof Error ? error.message : "Не удалось скрыть окно", true);
    }
  }
</script>

<svelte:head>
  <title>Vaultix — Quick Access</title>
</svelte:head>

<main class="quick-shell">
  <header class="quick-header">
    <div class="quick-brand">
      <span class="quick-brand-mark">V</span>
      <span class="quick-brand-copy"><strong>Vaultix</strong><small>Быстрый доступ</small></span>
    </div>
    <button type="button" class="quick-window-close" aria-label="Скрыть окно" onclick={closeQuickAccess}>×</button>
  </header>

  <div class="quick-status">
    <span class={{ "quick-status-dot": true, unlocked: vaultUnlocked }}></span>
    <span>{isLoading ? "Проверка хранилища..." : vaultUnlocked ? "Хранилище разблокировано" : "Хранилище заблокировано"}</span>
    {#if vaultUnlocked}
      <button type="button" class="quick-lock-button" onclick={lockFromPopup}>Заблокировать</button>
    {/if}
  </div>

  {#if !vaultUnlocked}
    <form class="quick-unlock" onsubmit={unlockFromPopup}>
      <label for="quick-master-password">Мастер-пароль</label>
      <div class="quick-unlock-row">
        <input id="quick-master-password" type="password" bind:value={masterPassword} autocomplete="current-password" placeholder="Введите мастер-пароль" required />
        <button type="submit" disabled={isLoading || !masterPassword}>Открыть</button>
      </div>
      <p>Генерация и копирование доступны без разблокировки. Сохранение требует активной сессии.</p>
    </form>
  {/if}

  <section class="quick-panel">
    <div class="quick-section-heading">
      <div><span>01 / GENERATOR</span><h1>Новый пароль</h1></div>
      <small>24 символа</small>
    </div>
    <input class="quick-password" type="text" value={generatedPassword} readonly autocomplete="off" spellcheck="false" placeholder="Нажмите «Создать пароль»" aria-label="Сгенерированный пароль" />
    <div class="quick-actions">
      <button type="button" class="quick-primary" onclick={generateQuickPassword} disabled={isGenerating}>{isGenerating ? "Создание..." : "Создать пароль"}</button>
      <button type="button" class="quick-secondary" onclick={copyQuickPassword} disabled={!generatedPassword}>Копировать</button>
    </div>
  </section>

  <section class="quick-panel quick-save">
    <div class="quick-section-heading">
      <div><span>02 / SAVE TO VAULT</span><h2>Сохранить запись</h2></div>
    </div>
    <label for="quick-entry-title">Название</label>
    <input id="quick-entry-title" class="quick-text-input" type="text" bind:value={entryTitle} maxlength="160" placeholder="Например, GitHub" disabled={!vaultUnlocked} />
    <label for="quick-entry-username">Логин (необязательно)</label>
    <input id="quick-entry-username" class="quick-text-input" type="text" bind:value={entryUsername} maxlength="512" placeholder="user@example.com" disabled={!vaultUnlocked} />
    <button type="button" class="quick-save-button" onclick={saveQuickPassword} disabled={!vaultUnlocked || !entryTitle.trim() || !generatedPassword || isSaving}>
      {isSaving ? "Сохранение..." : "Сохранить в зашифрованный Vault"}
    </button>
  </section>

  {#if message}
    <p class={{ "quick-feedback": true, error: messageIsError }} role="status">{message}</p>
  {/if}

  <div class="quick-hotkeys" aria-label="Глобальные сочетания клавиш">
    <span><kbd>Ctrl + Alt + Space</kbd> Быстрый доступ</span>
    <span><kbd>Ctrl + Alt + L</kbd> Заблокировать Vault</span>
    <span><kbd>Ctrl + Alt + O</kbd> Открыть главное окно</span>
  </div>

  <footer class="quick-footer">
    <span>Только локальное хранилище</span>
    <button type="button" onclick={openMainWindow}>Открыть Vaultix</button>
  </footer>
</main>

<style>
  :global(html), :global(body) { width: 100%; min-width: 0; min-height: 100%; margin: 0; overflow: hidden; background: #101722; }
  .quick-shell { box-sizing: border-box; display: flex; flex-direction: column; gap: 13px; width: 100%; height: 100vh; min-height: 100vh; overflow-y: auto; padding: 16px; color: #edf3fc; background: radial-gradient(circle at 90% 0%, rgba(51,112,211,.18), transparent 38%), #101722; font-family: Inter, "Segoe UI", sans-serif; font-size: 12px; }
  .quick-header, .quick-brand, .quick-status, .quick-actions, .quick-section-heading, .quick-footer, .quick-unlock-row { display: flex; align-items: center; }
  .quick-header, .quick-section-heading, .quick-footer { justify-content: space-between; }
  .quick-brand { gap: 10px; }
  .quick-brand-mark { display: grid; width: 34px; height: 34px; place-items: center; border-radius: 10px; color: white; background: linear-gradient(145deg,#387fe9,#2454a2); font-size: 17px; font-weight: 800; }
  .quick-brand-copy { display: flex; flex-direction: column; gap: 3px; }
  .quick-brand-copy strong { font-size: 14px; }
  .quick-brand-copy small { color: #8293aa; font-size: 10px; }
  .quick-window-close { width: 28px; height: 28px; border: 0; border-radius: 7px; color: #91a0b4; background: transparent; cursor: pointer; font-size: 20px; }
  .quick-window-close:hover { color: white; background: rgba(255,255,255,.08); }
  .quick-status { gap: 8px; min-height: 33px; padding: 0 10px; border: 1px solid #29384b; border-radius: 8px; color: #aab9cb; background: rgba(255,255,255,.025); font-size: 10px; }
  .quick-status-dot { width: 7px; height: 7px; border-radius: 50%; background: #dc9a4c; }
  .quick-status-dot.unlocked { background: #42c59b; box-shadow: 0 0 8px rgba(66,197,155,.4); }
  .quick-lock-button { margin-left: auto; padding: 4px 7px; border: 1px solid #3b4b61; border-radius: 6px; color: #aab9cb; background: transparent; cursor: pointer; font: inherit; font-size: 9px; }
  .quick-unlock, .quick-panel { display: flex; flex-direction: column; gap: 9px; padding: 14px; border: 1px solid #29384b; border-radius: 10px; background: rgba(25,35,49,.9); }
  .quick-unlock label, .quick-save label { color: #a5b5c9; font-size: 10px; }
  .quick-unlock-row { gap: 7px; }
  .quick-unlock input, .quick-text-input, .quick-password { box-sizing: border-box; min-width: 0; width: 100%; height: 34px; padding: 0 10px; border: 1px solid #35465d; border-radius: 7px; outline: none; color: #edf3fc; background: #121b28; font: inherit; font-size: 11px; }
  .quick-unlock input:focus, .quick-text-input:focus, .quick-password:focus { border-color: #5798ff; }
  .quick-unlock-row button { height: 34px; padding: 0 11px; border: 0; border-radius: 7px; color: white; background: #326fd0; cursor: pointer; font: inherit; font-size: 10px; }
  .quick-unlock button:disabled { opacity: .5; cursor: not-allowed; }
  .quick-unlock p { margin: 0; color: #7f90a6; font-size: 9px; line-height: 1.5; }
  .quick-section-heading { margin-bottom: 2px; }
  .quick-section-heading div { display: flex; flex-direction: column; gap: 4px; }
  .quick-section-heading div > span { color: #6e91c1; font-size: 8px; font-weight: 700; letter-spacing: 1px; }
  .quick-section-heading h1, .quick-section-heading h2 { margin: 0; color: #f0f4fb; font-size: 13px; }
  .quick-section-heading small { color: #8495ab; font-size: 9px; }
  .quick-password { height: 42px; font-family: Consolas, monospace; font-size: 12px; }
  .quick-password::placeholder, .quick-text-input::placeholder { color: #65758a; }
  .quick-actions { gap: 7px; }
  .quick-primary, .quick-secondary, .quick-save-button { min-height: 34px; padding: 0 12px; border-radius: 7px; cursor: pointer; font: inherit; font-size: 10px; font-weight: 650; }
  .quick-primary { flex: 1; border: 1px solid #417fd9; color: white; background: #326fd0; }
  .quick-secondary { border: 1px solid #3b4b61; color: #c6d3e3; background: #202d3f; }
  .quick-save-button { min-height: 38px; border: 1px solid #2f9b7e; color: white; background: #197b64; }
  .quick-actions button:disabled, .quick-save-button:disabled { opacity: .45; cursor: not-allowed; }
  .quick-feedback { margin: 0; color: #79d6b6; font-size: 10px; line-height: 1.5; }
  .quick-feedback.error { color: #f08b94; }
  .quick-hotkeys { display: grid; gap: 5px; padding: 9px 10px; border: 1px solid #25364a; border-radius: 8px; color: #8293a9; background: rgba(255,255,255,.02); font-size: 9px; }
  .quick-hotkeys span { display: flex; align-items: center; gap: 8px; }
  .quick-hotkeys kbd { min-width: 112px; padding: 3px 5px; border: 1px solid #3b4b61; border-radius: 5px; color: #c6d3e3; background: #202d3f; font: inherit; font-size: 8px; text-align: center; }
  .quick-footer { gap: 8px; margin-top: auto; padding-top: 10px; border-top: 1px solid #253346; color: #73859b; font-size: 9px; }
  .quick-footer button { padding: 5px 0; border: 0; color: #81adf2; background: transparent; cursor: pointer; font: inherit; font-size: 9px; }
</style>
