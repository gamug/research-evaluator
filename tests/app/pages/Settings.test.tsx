import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Settings from '../../../src/pages/Settings';

// A plain stub instead of vi.fn(): with vi.fn() the rejection was reported as an unhandled error.
const service = vi.hoisted(() => ({
  saved: [] as string[],
  save: (() => Promise.resolve()) as () => Promise<void>,
  hasKey: (() => Promise.resolve(false)) as () => Promise<boolean>,
  checkStored: (() => Promise.resolve()) as () => Promise<void>,
}));

vi.mock('../../../src/services/settings', () => ({
  saveApiKey: (key: string) => {
    service.saved.push(key);
    return service.save();
  },
  hasApiKey: () => service.hasKey(),
  checkStoredApiKey: () => service.checkStored(),
}));

beforeEach(() => {
  service.saved.length = 0;
  service.save = () => Promise.resolve();
  service.hasKey = () => Promise.resolve(false);
  service.checkStored = () => Promise.resolve();
});
afterEach(cleanup);

function submit(key: string) {
  fireEvent.change(screen.getByLabelText('DeepSeek API key'), { target: { value: key } });
  fireEvent.click(screen.getByRole('button', { name: 'Validate and save key' }));
}

test('settings_shows_success_for_a_valid_key', async () => {
  render(<Settings />);
  submit('sk-test');
  expect(await screen.findByText('The API key was validated and saved.')).toBeTruthy();
  expect(service.saved).toEqual(['sk-test']);
});

test('settings_shows_the_reason_when_validation_fails', async () => {
  service.save = () => Promise.reject(new Error('DeepSeek could not be reached right now.'));
  render(<Settings />);
  submit('sk-bad');
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toBe('DeepSeek could not be reached right now.');
});

test('settings_does_not_call_the_service_for_an_empty_key', () => {
  render(<Settings />);
  submit('   ');
  expect(service.saved).toEqual([]);
  expect(screen.getByRole('alert').textContent).toBe('Enter the API key first.');
});

test('settings_clears_the_result_when_the_key_is_edited', async () => {
  render(<Settings />);
  submit('sk-test');
  await screen.findByText('The API key was validated and saved.');
  fireEvent.change(screen.getByLabelText('DeepSeek API key'), { target: { value: 'sk-other' } });
  expect(screen.queryByText('The API key was validated and saved.')).toBeNull();
});

test('settings_tells_that_no_key_is_saved_on_first_run', async () => {
  render(<Settings />);
  expect(await screen.findByText('No API key is saved yet.')).toBeTruthy();
});

test('settings_shows_that_a_saved_key_still_works', async () => {
  service.hasKey = () => Promise.resolve(true);
  render(<Settings />);
  expect(await screen.findByText('An API key is saved and accepted by DeepSeek.')).toBeTruthy();
});

test('stored_key_rejected_by_deepseek_prompts_to_re_enter_it', async () => {
  service.hasKey = () => Promise.resolve(true);
  service.checkStored = () =>
    Promise.reject(new Error('The saved API key was rejected by DeepSeek. Enter it again.'));
  render(<Settings />);
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toBe('The saved API key was rejected by DeepSeek. Enter it again.');
});

test('settings_blocks_a_second_save_while_one_is_in_flight', async () => {
  let finish: () => void = () => {};
  service.save = () => new Promise<void>((resolve) => (finish = resolve));
  render(<Settings />);
  submit('sk-first');
  const input = screen.getByLabelText('DeepSeek API key') as HTMLInputElement;
  const button = screen.getByRole('button', { name: 'Validate and save key' }) as HTMLButtonElement;
  expect(input.disabled).toBe(true);
  expect(button.disabled).toBe(true);
  fireEvent.change(input, { target: { value: 'sk-second' } });
  expect(button.disabled).toBe(true);
  expect(service.saved).toEqual(['sk-first']);
  finish();
  await screen.findByText('The API key was validated and saved.');
  expect(button.disabled).toBe(false);
});

test('settings_keeps_the_empty_key_message_when_the_open_check_finishes_late', async () => {
  let answer: (saved: boolean) => void = () => {};
  service.hasKey = () => new Promise<boolean>((resolve) => (answer = resolve));
  render(<Settings />);
  // The field is untouched, so no change event invalidates the open check.
  fireEvent.click(screen.getByRole('button', { name: 'Validate and save key' }));
  answer(false);
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(screen.getByRole('alert').textContent).toBe('Enter the API key first.');
});
