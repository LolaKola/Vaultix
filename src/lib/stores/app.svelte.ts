import type { AppSection, ToastVariant } from "$lib/types/app";
import type { AppInfoDto, VaultRuntimeStatusDto } from "$lib/types/ipc";

// Общее состояние интерфейса. Модуль не хранит секреты или данные записей.
export const appState = $state({
  activeSection: "overview" as AppSection,
  showVaultAccess: true,
  showCreateModal: false,
  notification: {
    id: 0,
    message: "",
    variant: "success" as ToastVariant
  },
  backend: {
    appInfo: null as AppInfoDto | null,
    vaultStatus: null as VaultRuntimeStatusDto | null,
    error: null as string | null
  }
});

let notificationTimer: number | undefined;

// Показываем единое уведомление и автоматически скрываем только его актуальную версию.
export function notify(message: string, variant: ToastVariant = "success"): void {
  const nextId = appState.notification.id + 1;
  appState.notification = { id: nextId, message, variant };

  if (typeof window === "undefined") return;

  if (notificationTimer !== undefined) {
    window.clearTimeout(notificationTimer);
  }

  notificationTimer = window.setTimeout(() => {
    if (appState.notification.id === nextId) {
      appState.notification = {
        id: nextId,
        message: "",
        variant: "success"
      };
    }
    notificationTimer = undefined;
  }, 2600);
}

// Позволяем пользователю закрыть уведомление вручную.
export function dismissNotification(): void {
  if (typeof window !== "undefined" && notificationTimer !== undefined) {
    window.clearTimeout(notificationTimer);
  }

  notificationTimer = undefined;
  appState.notification = {
    id: appState.notification.id,
    message: "",
    variant: "success"
  };
}