import { beforeEach, expect, test, vi } from 'vitest';
import { checkStoredApiKey, hasApiKey, saveApiKey } from '../../../src/services/settings';

const tauri = vi.hoisted(() => ({
  calls: [] as { command: string; args: unknown }[],
  answer: (() => Promise.resolve()) as () => Promise<unknown>,
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (command: string, args: unknown) => {
    tauri.calls.push({ command, args });
    return tauri.answer();
  },
}));

beforeEach(() => {
  tauri.calls.length = 0;
  tauri.answer = () => Promise.resolve();
});

test('save_api_key_service_calls_the_command_with_the_key', async () => {
  await saveApiKey('sk-test');
  expect(tauri.calls).toEqual([{ command: 'save_api_key', args: { key: 'sk-test' } }]);
});

test('save_api_key_service_rejects_with_the_reason_text', async () => {
  tauri.answer = () => Promise.reject('The API key was rejected.');
  await expect(saveApiKey('sk-bad')).rejects.toThrow('The API key was rejected.');
});

test('has_api_key_service_returns_a_boolean', async () => {
  tauri.answer = () => Promise.resolve(true);
  expect(await hasApiKey()).toBe(true);
  expect(tauri.calls[0]?.command).toBe('has_api_key');
  tauri.answer = () => Promise.resolve(false);
  expect(await hasApiKey()).toBe(false);
});

test('check_stored_api_key_service_rejects_with_the_reason_text', async () => {
  tauri.answer = () => Promise.reject('The saved API key was rejected. Enter it again.');
  await expect(checkStoredApiKey()).rejects.toThrow('Enter it again');
});
