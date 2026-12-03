import { invoke } from '@tauri-apps/api/core';

/** Whether the user has accepted the first-run notice. */
export async function consentAccepted(): Promise<boolean> {
  try {
    return await invoke<boolean>('consent_accepted');
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The consent state could not be read.');
  }
}

/** Records that the user accepted the notice. */
export async function acceptConsent(): Promise<void> {
  try {
    await invoke<void>('accept_consent');
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The consent could not be saved.');
  }
}
