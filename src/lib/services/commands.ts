import { invoke } from "@tauri-apps/api/core";

import type {
  AppInfoDto,
  CreateVaultRequestDto,
  GeneratedPasswordDto,
  GeneratePasswordRequestDto,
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