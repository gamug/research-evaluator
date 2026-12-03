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

/** The cost above which an evaluation asks for confirmation, in US dollars. */
export async function getCostCap(): Promise<number> {
  return invoke<number>('get_cost_cap');
}

/** Saves the cost cap. Rejects with the reason to show. */
export async function setCostCap(capUsd: number): Promise<void> {
  try {
    await invoke<void>('set_cost_cap', { capUsd });
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The cap could not be saved.');
  }
}

export type ReportLanguage = 'en' | 'es';

/** The language evaluations are written in. */
export async function getReportLanguage(): Promise<ReportLanguage> {
  return invoke<ReportLanguage>('get_report_language');
}

/** Saves the language evaluations are written in. Rejects with the reason to show. */
export async function setReportLanguage(language: ReportLanguage): Promise<void> {
  try {
    await invoke<void>('set_report_language', { language });
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The language could not be saved.');
  }
}

/** Whether finished evaluations are saved on this computer. Off by default. */
export async function getPersistEvaluations(): Promise<boolean> {
  return invoke<boolean>('get_persist_evaluations');
}

/** Turns saving finished evaluations on or off. Rejects with the reason to show. */
export async function setPersistEvaluations(enabled: boolean): Promise<void> {
  try {
    await invoke<void>('set_persist_evaluations', { enabled });
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The setting could not be saved.');
  }
}
