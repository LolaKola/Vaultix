import { invoke } from "@tauri-apps/api/core";

import type {
  AppInfoDto,
  CategoryDto,
  ClipboardCopyResultDto,
  CreateCategoryRequestDto,
  DeleteCategoryRequestDto,
  RenameCategoryRequestDto,
  RenameTagRequestDto,
  DeleteTagRequestDto,
  TagCatalogDto,
  CreateTagCatalogRequestDto,
  UpdateTagCatalogRequestDto,
  CreateVaultRequestDto,
  CreateVaultBackupRequestDto,
  CredentialPayloadDto,
  CredentialRecordDto,
  CredentialSummaryDto,
  GeneratedPasswordDto,
  GeneratePasswordRequestDto,
  SearchCredentialsRequestDto,
  SecuritySettingsDto,
  UnlockVaultRequestDto,
  VaultRuntimeStatusDto
} from "$lib/types/ipc";

// Единая карта команд и типов возвращаемых значений.
type CommandResultMap = {
  get_app_info: AppInfoDto;
  get_vault_status: VaultRuntimeStatusDto;
  create_vault: VaultRuntimeStatusDto;
  unlock_vault: VaultRuntimeStatusDto;
  lock_vault: VaultRuntimeStatusDto;
  generate_password: GeneratedPasswordDto;
  create_credential: CredentialRecordDto;
  list_credentials: CredentialRecordDto[];
  list_credential_summaries: CredentialSummaryDto[];
  get_credential: CredentialRecordDto;
  update_credential: CredentialRecordDto;
  delete_credential: void;
  list_categories: CategoryDto[];
  create_category: CategoryDto;
  rename_category: CategoryDto;
  delete_category: void;
  list_tag_catalog: TagCatalogDto[];
  import_legacy_tag_catalog: number;
  create_tag_catalog: TagCatalogDto;
  update_tag_catalog: TagCatalogDto;
  delete_tag_catalog: number;
  rename_tag: number;
  delete_tag: number;
  get_security_settings: SecuritySettingsDto;
  save_security_settings: SecuritySettingsDto;
  record_user_activity: VaultRuntimeStatusDto;
  enforce_idle_lock: VaultRuntimeStatusDto;
  copy_sensitive_text: ClipboardCopyResultDto;
  copy_generated_password: ClipboardCopyResultDto;
  clear_sensitive_clipboard: boolean;
  show_main_window: void;
  create_vault_backup: ArrayBuffer;
  restore_vault_backup: void;
};

export class IpcError extends Error {
  readonly command: keyof CommandResultMap;

  constructor(
    command: keyof CommandResultMap,
    message: string
  ) {
    super(message);

    this.name = "IpcError";
    this.command = command;
  }
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string") {
    return error;
  }

  return "Неизвестная ошибка Rust IPC";
}

// Типизированная граница между Svelte и командами Tauri.
async function invokeCommand<K extends keyof CommandResultMap>(
  command: K,
  args?: Record<string, unknown>
): Promise<CommandResultMap[K]> {
  try {
    return await invoke<CommandResultMap[K]>(
      command,
      args
    );
  } catch (error: unknown) {
    throw new IpcError(
      command,
      getErrorMessage(error)
    );
  }
}

export function getAppInfo(): Promise<AppInfoDto> {
  return invokeCommand("get_app_info");
}

export function getVaultStatus(): Promise<VaultRuntimeStatusDto> {
  return invokeCommand("get_vault_status");
}

/// Создаём Vault. Пароль существует только на время IPC-вызова и обработки Backend.
export function createVault(
  masterPassword: string,
  confirmMasterPassword: string
): Promise<VaultRuntimeStatusDto> {
  const request: CreateVaultRequestDto = {
    masterPassword,
    confirmMasterPassword
  };

  return invokeCommand("create_vault", {
    request
  });
}

/// Разблокируем существующий Vault.
export function unlockVault(
  masterPassword: string
): Promise<VaultRuntimeStatusDto> {
  const request: UnlockVaultRequestDto = {
    masterPassword
  };

  return invokeCommand("unlock_vault", {
    request
  });
}

/// Блокируем Vault и очищаем ключ сессии на стороне Rust.
export function lockVault(): Promise<VaultRuntimeStatusDto> {
  return invokeCommand("lock_vault");
}

export function generatePassword(
  request: GeneratePasswordRequestDto
): Promise<GeneratedPasswordDto> {
  return invokeCommand("generate_password", {
    request
  });
}

/// Создаём запись. Все поля передаются только по локальному IPC.
export function createCredential(
  payload: CredentialPayloadDto
): Promise<CredentialRecordDto> {
  return invokeCommand("create_credential", { request: { payload } });
}

/// Получаем записи или выполняем поиск по расшифрованным полям на Backend.
export function listCredentials(query = ""): Promise<CredentialRecordDto[]> {
  const request: SearchCredentialsRequestDto = { query };
  return invokeCommand("list_credentials", { request });
}

/// Получаем только несекретные поля для списков и виджетов.
export function listCredentialSummaries(query = ""): Promise<CredentialSummaryDto[]> {
  const request: SearchCredentialsRequestDto = { query };
  return invokeCommand("list_credential_summaries", { request });
}

/// Получаем одну запись по случайному ID.
export function getCredential(id: string): Promise<CredentialRecordDto> {
  return invokeCommand("get_credential", { request: { id } });
}

/// Обновляем запись. Backend создаёт для новой версии свежий DEK.
export function updateCredential(
  id: string,
  payload: CredentialPayloadDto
): Promise<CredentialRecordDto> {
  return invokeCommand("update_credential", { request: { id, payload } });
}

/// Удаляем запись из локальной БД.
export function deleteCredential(id: string): Promise<void> {
  return invokeCommand("delete_credential", { request: { id } });
}


/// Загружаем имена пользовательских категорий после разблокировки Vault.
export function listCategories(): Promise<CategoryDto[]> {
  return invokeCommand("list_categories");
}

/// Создаём категорию; Rust шифрует её имя перед сохранением в SQLite.
export function createCategory(name: string): Promise<CategoryDto> {
  const request: CreateCategoryRequestDto = { name };
  return invokeCommand("create_category", { request });
}

/// Переименовываем категорию; Rust перешифровывает все её записи в одной транзакции.
export function renameCategory(id: string, name: string): Promise<CategoryDto> {
  const request: RenameCategoryRequestDto = { id, name };
  return invokeCommand("rename_category", { request });
}

/// Удаляем категорию только с обязательным переносом записей в существующую категорию.
export function deleteCategory(id: string, reassignTo: string): Promise<void> {
  const request: DeleteCategoryRequestDto = { id, reassignTo };
  return invokeCommand("delete_category", { request });
}

/// Переименовываем тег во всех записях, где он используется.
export function renameTag(id: string, name: string): Promise<number> {
  const request: RenameTagRequestDto = { id, name };
  return invokeCommand("rename_tag", { request });
}

/// Удаляем тег из всех связанных зашифрованных записей.
export function deleteTag(id: string): Promise<number> {
  const request: DeleteTagRequestDto = { id };
  return invokeCommand("delete_tag", { request });
}

/// Загружаем полный каталог тегов, включая теги без записей.
export function listTagCatalog(): Promise<TagCatalogDto[]> {
  return invokeCommand("list_tag_catalog");
}

/// Однократно переносим старые теги записей в независимый каталог.
export function importLegacyTagCatalog(): Promise<number> {
  return invokeCommand("import_legacy_tag_catalog");
}

/// Создаём тег независимо от записи.
export function createTagCatalog(request: CreateTagCatalogRequestDto): Promise<TagCatalogDto> {
  return invokeCommand("create_tag_catalog", { request });
}

/// Изменяем название и палитру глобального тега.
export function updateTagCatalog(request: UpdateTagCatalogRequestDto): Promise<TagCatalogDto> {
  return invokeCommand("update_tag_catalog", { request });
}

/// Удаляем тег и все его привязки.
export function deleteTagCatalog(id: string): Promise<number> {
  return invokeCommand("delete_tag_catalog", { request: { id } });
}

/// Загружаем настройки автоблокировки и срока очистки clipboard.
export function getSecuritySettings(): Promise<SecuritySettingsDto> {
  return invokeCommand("get_security_settings");
}

/// Сохраняем параметры защиты в SQLite.
export function saveSecuritySettings(
  settings: SecuritySettingsDto
): Promise<SecuritySettingsDto> {
  return invokeCommand("save_security_settings", { request: settings });
}

/// Обновляем серверную отметку активности, если сессия ещё не истекла.
export function recordUserActivity(): Promise<VaultRuntimeStatusDto> {
  return invokeCommand("record_user_activity");
}

/// Запрашиваем у Rust Backend проверку idle deadline.
export function enforceIdleLock(): Promise<VaultRuntimeStatusDto> {
  return invokeCommand("enforce_idle_lock");
}

/// Копируем секрет через системный clipboard provider.
export function copySensitiveText(
  text: string
): Promise<ClipboardCopyResultDto> {
  return invokeCommand("copy_sensitive_text", { request: { text } });
}

/// Очищаем только clipboard lease, который всё ещё принадлежит Vaultix.
export function clearSensitiveClipboard(): Promise<boolean> {
  return invokeCommand("clear_sensitive_clipboard");
}


/// Копируем только что созданный генератором пароль даже при заблокированном Vault.
export function copyGeneratedPassword(text: string): Promise<ClipboardCopyResultDto> {
  return invokeCommand("copy_generated_password", { request: { text } });
}

/// Создаём зашифрованный .vxb и получаем его без JSON-кодирования.
export function createVaultBackup(backupPassword: string): Promise<ArrayBuffer> {
  const request: CreateVaultBackupRequestDto = { backupPassword };
  return invokeCommand("create_vault_backup", { request });
}

/// Отправляем пароль и содержимое .vxb бинарным IPC payload.
export async function restoreVaultBackup(
  backupPassword: string,
  backupData: Uint8Array
): Promise<void> {
  const passwordBytes = new TextEncoder().encode(backupPassword);
  if (passwordBytes.length < 12 || passwordBytes.length > 1024) {
    throw new IpcError("restore_vault_backup", "Длина пароля резервной копии некорректна");
  }

  const payload = new Uint8Array(2 + passwordBytes.length + backupData.length);
  payload[0] = (passwordBytes.length >> 8) & 0xff;
  payload[1] = passwordBytes.length & 0xff;
  payload.set(passwordBytes, 2);
  payload.set(backupData, 2 + passwordBytes.length);

  try {
    await invoke<void>("restore_vault_backup", payload);
  } catch (error: unknown) {
    throw new IpcError("restore_vault_backup", getErrorMessage(error));
  } finally {
    // Обнуляем объединённый IPC буфер с копией парольной фразы.
    payload.fill(0);
    passwordBytes.fill(0);
  }
}

/// Показываем основное окно из компактного Quick Access.
export function showMainWindow(): Promise<void> {
  return invokeCommand("show_main_window");
}
