import { invoke } from '@tauri-apps/api/core';

/** Validates the DeepSeek API key through the backend. Rejects with the reason to show. */
export async function validateApiKey(key: string): Promise<void> {
  try {
    await invoke<void>('validate_api_key', { key });
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The key could not be validated.');
  }
}
