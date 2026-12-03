import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Settings from '../../../src/pages/Settings';

// A plain stub instead of vi.fn(): with vi.fn() the rejection was reported as an unhandled error.
const service = vi.hoisted(() => ({
  calls: [] as string[],
  answer: (() => Promise.resolve()) as () => Promise<void>,
}));

vi.mock('../../../src/services/settings', () => ({
  validateApiKey: (key: string) => {
    service.calls.push(key);
    return service.answer();
  },
}));

beforeEach(() => {
  service.calls.length = 0;
  service.answer = () => Promise.resolve();
});
afterEach(cleanup);

function submit(key: string) {
  fireEvent.change(screen.getByLabelText('DeepSeek API key'), { target: { value: key } });
  fireEvent.click(screen.getByRole('button', { name: 'Validate key' }));
}

test('settings_shows_success_for_a_valid_key', async () => {
  render(<Settings />);
  submit('sk-test');
  expect(await screen.findByText('The API key is valid.')).toBeTruthy();
  expect(service.calls).toEqual(['sk-test']);
});

test('settings_shows_the_reason_when_validation_fails', async () => {
  service.answer = () => Promise.reject(new Error('DeepSeek could not be reached right now.'));
  render(<Settings />);
  submit('sk-bad');
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toBe('DeepSeek could not be reached right now.');
});

test('settings_does_not_call_the_service_for_an_empty_key', () => {
  render(<Settings />);
  submit('   ');
  expect(service.calls).toEqual([]);
  expect(screen.getByRole('alert').textContent).toBe('Enter the API key first.');
});

test('settings_clears_the_result_when_the_key_is_edited', async () => {
  render(<Settings />);
  submit('sk-test');
  await screen.findByText('The API key is valid.');
  fireEvent.change(screen.getByLabelText('DeepSeek API key'), { target: { value: 'sk-other' } });
  expect(screen.queryByText('The API key is valid.')).toBeNull();
});

test('settings_ignores_a_result_that_arrives_after_the_key_was_edited', async () => {
  let finish: () => void = () => {};
  service.answer = () => new Promise<void>((resolve) => (finish = resolve));
  render(<Settings />);
  submit('sk-test');
  fireEvent.change(screen.getByLabelText('DeepSeek API key'), { target: { value: 'sk-other' } });
  finish();
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(screen.queryByText('The API key is valid.')).toBeNull();
});
