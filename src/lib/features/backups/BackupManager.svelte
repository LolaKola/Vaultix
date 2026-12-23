<script lang="ts">
  import { createVaultBackup, restoreVaultBackup } from "$lib/services/commands";
  import { notify } from "$lib/stores/app.svelte";

  type Props = {
    onRestoreComplete: () => void | Promise<void>;
  };

  let { onRestoreComplete }: Props = $props();

  const MAX_BACKUP_FILE_SIZE = 64 * 1024 * 1024 + 66;

  let backupPassword = $state("");
  let backupPasswordConfirm = $state("");
  let restorePassword = $state("");
  let selectedFile = $state<File | null>(null);
  let fileInput = $state<HTMLInputElement | null>(null);
  let isExporting = $state(false);
  let isRestoring = $state(false);

  async function exportBackup(): Promise<void> {
    if (isExporting) return;

    if (backupPassword.length < 12) {
      notify("Пароль резервной копии должен содержать не менее 12 символов", "warning");
      return;
    }
    if (backupPassword !== backupPasswordConfirm) {
      notify("Подтверждение пароля резервной копии не совпадает", "warning");
      return;
    }

    isExporting = true;
    try {
      const backup = await createVaultBackup(backupPassword);
      const blob = new Blob([backup], { type: "application/octet-stream" });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = `vaultix-backup-${new Date().toISOString().slice(0, 10)}.vxb`;
      link.click();
      window.setTimeout(() => URL.revokeObjectURL(url), 1000);
      notify("Зашифрованная резервная копия создана");
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось создать резервную копию", "error");
    } finally {
      backupPassword = "";
      backupPasswordConfirm = "";
      isExporting = false;
    }
  }

  function handleFileSelected(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    selectedFile = input.files?.[0] ?? null;
  }

  async function importBackup(): Promise<void> {
    if (isRestoring) return;
    if (!selectedFile) {
      notify("Сначала выберите файл .vxb", "warning");
      return;
    }
    if (selectedFile.size > MAX_BACKUP_FILE_SIZE) {
      notify("Файл превышает максимальный размер резервной копии 64 MiB", "error");
      return;
    }
    if (restorePassword.length < 12) {
      notify("Введите пароль резервной копии длиной не менее 12 символов", "warning");
      return;
    }
    if (!window.confirm("Текущая база Vaultix будет заменена данными выбранной резервной копии. Продолжить?")) {
      return;
    }

    isRestoring = true;
    try {
      const bytes = new Uint8Array(await selectedFile.arrayBuffer());
      await restoreVaultBackup(restorePassword, bytes);
      restorePassword = "";
      selectedFile = null;
      if (fileInput) fileInput.value = "";
      await onRestoreComplete();
      notify("Резервная копия восстановлена. Войдите с мастер-паролем из копии.");
    } catch (error: unknown) {
      notify(error instanceof Error ? error.message : "Не удалось восстановить резервную копию", "error");
    } finally {
      restorePassword = "";
      isRestoring = false;
    }
  }
</script>

<section class="backup-manager" aria-labelledby="backup-manager-title">
  <div class="backup-heading">
    <div class="backup-icon">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 3v12m-5-5 5 5 5-5M4 17v3h16v-3" />
      </svg>
    </div>
    <div>
      <h2 id="backup-manager-title">Резервные копии</h2>
      <p>Экспортируйте зашифрованный файл или восстановите Vault из .vxb.</p>
    </div>
  </div>

  <div class="backup-grid">
    <form class="backup-card" onsubmit={(event) => { event.preventDefault(); void exportBackup(); }}>
      <div class="backup-card-title">
        <strong>Создать резервную копию</strong>
        <span>EXPORT</span>
      </div>
      <label>
        <span>Пароль резервной копии</span>
        <input type="password" bind:value={backupPassword} autocomplete="new-password" minlength="12" maxlength="1024" placeholder="От 12 символов" required />
      </label>
      <label>
        <span>Подтвердите пароль</span>
        <input type="password" bind:value={backupPasswordConfirm} autocomplete="new-password" minlength="12" maxlength="1024" placeholder="Повторите пароль" required />
      </label>
      <p class="backup-hint">Для экспорта Vault должен быть разблокирован. Пароль копии не заменяет мастер-пароль.</p>
      <button class="backup-primary" type="submit" disabled={isExporting}>
        {isExporting ? "Создание..." : "Скачать .vxb"}
      </button>
    </form>

    <form class="backup-card" onsubmit={(event) => { event.preventDefault(); void importBackup(); }}>
      <div class="backup-card-title">
        <strong>Восстановить Vault</strong>
        <span>IMPORT</span>
      </div>
      <label>
        <span>Файл резервной копии</span>
        <input bind:this={fileInput} type="file" accept=".vxb,application/octet-stream" onchange={handleFileSelected} required />
      </label>
      {#if selectedFile}
        <p class="selected-file">{selectedFile.name} · {(selectedFile.size / 1024 / 1024).toFixed(2)} MiB</p>
      {/if}
      <label>
        <span>Пароль резервной копии</span>
        <input type="password" bind:value={restorePassword} autocomplete="current-password" minlength="12" maxlength="1024" placeholder="Введите пароль .vxb" required />
      </label>
      <p class="backup-hint">Восстановление заменит текущую базу и заблокирует сессию. После этого используйте мастер-пароль из импортированной копии.</p>
      <button class="backup-secondary" type="submit" disabled={isRestoring || !selectedFile}>
        {isRestoring ? "Восстановление..." : "Восстановить копию"}
      </button>
    </form>
  </div>

  <p class="backup-security-note">
    Файл .vxb дополнительно защищён Argon2id и XChaCha20-Poly1305. Потерянный пароль резервной копии восстановить нельзя.
  </p>
</section>

<style>
  .backup-manager { display: flex; flex-direction: column; gap: 18px; margin-top: 20px; padding: 22px; border: 1px solid var(--vx-border); border-radius: 13px; background: var(--vx-surface, #151b26); }
  .backup-heading { display: flex; align-items: center; gap: 13px; }
  .backup-icon { display: grid; width: 42px; height: 42px; flex: 0 0 42px; place-items: center; border: 1px solid var(--vx-border); border-radius: 10px; color: var(--vx-accent); background: rgba(87, 152, 255, .08); }
  .backup-icon svg { width: 22px; height: 22px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .backup-heading h2 { margin: 0 0 4px; color: var(--vx-text); font-size: 15px; }
  .backup-heading p, .backup-hint, .backup-security-note, .selected-file { margin: 0; color: var(--vx-text-muted); font-size: 11px; line-height: 1.55; }
  .backup-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; }
  .backup-card { display: flex; min-width: 0; flex-direction: column; gap: 13px; padding: 16px; border: 1px solid var(--vx-border); border-radius: 10px; background: rgba(255, 255, 255, .015); }
  .backup-card-title { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .backup-card-title strong { color: var(--vx-text); font-size: 12px; }
  .backup-card-title span { color: var(--vx-text-muted); font-size: 9px; letter-spacing: .1em; }
  .backup-card label { display: flex; min-width: 0; flex-direction: column; gap: 6px; color: var(--vx-text-secondary); font-size: 10px; }
  .backup-card input { width: 100%; min-height: 36px; box-sizing: border-box; padding: 8px 10px; border: 1px solid var(--vx-border-strong); border-radius: 7px; outline: none; color: var(--vx-text); background: var(--vx-bg, #10151e); font: inherit; font-size: 11px; }
  .backup-card input:focus { border-color: var(--vx-accent); }
  .backup-card input[type="file"] { padding: 6px; }
  .backup-card button { min-height: 36px; margin-top: auto; padding: 8px 12px; border: 1px solid var(--vx-border-strong); border-radius: 7px; cursor: pointer; font: inherit; font-size: 11px; font-weight: 650; }
  .backup-primary { color: #fff; border-color: var(--vx-accent) !important; background: var(--vx-accent); }
  .backup-secondary { color: var(--vx-text); background: rgba(87, 152, 255, .09); }
  .backup-card button:disabled { cursor: not-allowed; opacity: .55; }
  .backup-security-note { padding-top: 13px; border-top: 1px solid var(--vx-border); }
  @media (max-width: 900px) { .backup-grid { grid-template-columns: 1fr; } }
</style>
