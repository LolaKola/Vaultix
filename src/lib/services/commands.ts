import { invoke } from "@tauri-apps/api/core";

import type {
  AppInfoDto,
  CreateVaultRequestDto,
  CredentialPayloadDto,
  CredentialRecordDto,
  GeneratedPasswordDto,
  GeneratePasswordRequestDto,
  SearchCredentialsRequestDto,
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
  get_credential: CredentialRecordDto;
  update_credential: CredentialRecordDto;
  delete_credential: void;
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
