import { beforeEach, expect, test, vi } from 'vitest';
import { validateApiKey } from '../../../src/services/settings';

// A plain stub instead of vi.fn(): with vi.fn() a rejection was reported as an unhandled error.
const tauri = vi.hoisted(() => ({
  calls: [] as { command: string; args: unknown }[],
  answer: (() => Promise.resolve()) as () => Promise<void>,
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

test('validate_api_key_service_calls_the_command_with_the_key', async () => {
  await validateApiKey('sk-test');
  expect(tauri.calls).toEqual([{ command: 'validate_api_key', args: { key: 'sk-test' } }]);
});

test('validate_api_key_service_rejects_with_the_reason_text', async () => {
  tauri.answer = () => Promise.reject('The API key was rejected.');
  await expect(validateApiKey('sk-bad')).rejects.toThrow('The API key was rejected.');
});

test('validate_api_key_service_uses_a_fallback_for_an_unknown_failure', async () => {
  tauri.answer = () => Promise.reject({ code: 42 });
  await expect(validateApiKey('sk-bad')).rejects.toThrow('The key could not be validated.');
});
