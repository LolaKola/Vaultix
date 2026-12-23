import { invoke } from "@tauri-apps/api/core";
import type { AppInfoDto, VaultRuntimeStatusDto } from "$lib/types/ipc";

// Единый типизированный список команд. Новые команды добавляются сюда до вызова из UI.
type CommandResultMap = {
  get_app_info: AppInfoDto;
  get_vault_status: VaultRuntimeStatusDto;
};

export class IpcError extends Error {
  readonly command: keyof CommandResultMap;

  constructor(command: keyof CommandResultMap, message: string) {
    super(message);
    this.name = "IpcError";
    this.command = command;
  }
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Неизвестная ошибка Rust IPC";
}

// Типизированная граница между Svelte и командами Tauri.
async function invokeCommand<K extends keyof CommandResultMap>(
  command: K
): Promise<CommandResultMap[K]> {
  try {
    return await invoke<CommandResultMap[K]>(command);
  } catch (error: unknown) {
    throw new IpcError(command, getErrorMessage(error));
  }
}

export function getAppInfo(): Promise<AppInfoDto> {
  return invokeCommand("get_app_info");
}

export function getVaultStatus(): Promise<VaultRuntimeStatusDto> {
  return invokeCommand("get_vault_status");
}
