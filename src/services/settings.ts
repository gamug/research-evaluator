import { invoke } from '@tauri-apps/api/core';

/** Validates the DeepSeek API key through the backend. Rejects with the reason to show. */
export async function validateApiKey(key: string): Promise<void> {
  try {
    await invoke<void>('validate_api_key', { key });
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The key could not be validated.');
  }
}

function reasonOf(reason: unknown): Error {
  return new Error(typeof reason === 'string' ? reason : 'The key could not be validated.');
}

/** Validates the key and stores it in the Windows Credential Manager. Rejects with the reason. */
export async function saveApiKey(key: string): Promise<void> {
  try {
    await invoke<void>('save_api_key', { key });
  } catch (reason) {
    throw reasonOf(reason);
  }
}

/** Whether a key is stored. The backend never returns the key itself. */
export async function hasApiKey(): Promise<boolean> {
  return invoke<boolean>('has_api_key');
}

/** Checks that the stored key is still accepted. Rejects with a reason such as "enter it again". */
export async function checkStoredApiKey(): Promise<void> {
  try {
    await invoke<void>('check_stored_api_key');
  } catch (reason) {
    throw reasonOf(reason);
  }
}
