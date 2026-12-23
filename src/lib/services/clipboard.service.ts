import type { ClipboardCopyResultDto } from "$lib/types/ipc";
import {
  IpcError,
  clearSensitiveClipboard,
  copyGeneratedPassword,
  copySensitiveText
} from "$lib/services/commands";

type FallbackClipboardLease = {
  text: string;
  timer: number;
};

const fallbackLeases = new Set<FallbackClipboardLease>();

/// Используем нативную sequence-защиту Windows.
/// На платформах без системного provider используем compare-before-clear через Clipboard API.
export async function copySecretToClipboard(
  text: string,
  clearAfterSeconds: number,
  allowWhileVaultLocked = false
): Promise<ClipboardCopyResultDto> {
  try {
    return allowWhileVaultLocked
      ? await copyGeneratedPassword(text)
      : await copySensitiveText(text);
  } catch (error: unknown) {
    const nativeProviderUnavailable =
      error instanceof IpcError &&
      error.message.includes("NATIVE_CLIPBOARD_UNAVAILABLE");

    if (!nativeProviderUnavailable) {
      throw error;
    }

    if (!navigator.clipboard?.writeText || !navigator.clipboard?.readText) {
      throw new Error("Эта платформа не предоставляет доступ к защищённой очистке буфера обмена");
    }

    await navigator.clipboard.writeText(text);

    const lease: FallbackClipboardLease = {
      text,
      timer: 0
    };
    lease.timer = window.setTimeout(() => {
      void clearFallbackLease(lease);
    }, clearAfterSeconds * 1000);

    fallbackLeases.add(lease);

    return {
      clearAfterSeconds,
      ownershipGuarded: false
    };
  }
}

/// Не стираем новое содержимое пользователя: сравниваем текущее значение перед очисткой.
async function clearFallbackLease(lease: FallbackClipboardLease): Promise<void> {
  fallbackLeases.delete(lease);

  try {
    const currentText = await navigator.clipboard.readText();
    if (currentText === lease.text) {
      await navigator.clipboard.writeText("");
    }
  } catch {
    // При отказе доступа оставляем clipboard нетронутым, а не рискуем чужими данными.
  }
}

/// При ручной блокировке очищаем только clipboard-записи, которые ещё совпадают с нашими.
export async function clearSecretClipboardNow(): Promise<void> {
  const leases = [...fallbackLeases];
  fallbackLeases.clear();

  await Promise.all(
    leases.map(async (lease) => {
      window.clearTimeout(lease.timer);
      await clearFallbackLease(lease);
    })
  );

  try {
    await clearSensitiveClipboard();
  } catch {
    // Ошибка native clipboard не должна мешать блокировке самого Vault.
  }
}
