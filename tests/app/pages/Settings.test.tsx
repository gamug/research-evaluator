import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Settings from '../../../src/pages/Settings';

// A plain stub instead of vi.fn(): with vi.fn() the rejection was reported as an unhandled error.
const service = vi.hoisted(() => ({
  saved: [] as string[],
  save: (() => Promise.resolve()) as () => Promise<void>,
  hasKey: (() => Promise.resolve(false)) as () => Promise<boolean>,
  checkStored: (() => Promise.resolve()) as () => Promise<void>,
  cap: 0.5,
  savedCaps: [] as number[],
  saveCap: (() => Promise.resolve()) as () => Promise<void>,
  persist: false,
  savedPersist: [] as boolean[],
  savePersist: (() => Promise.resolve()) as () => Promise<void>,
  language: 'en' as 'en' | 'es',
  savedLanguages: [] as string[],
  saveLanguage: (() => Promise.resolve()) as () => Promise<void>,
}));

vi.mock('../../../src/services/settings', () => ({
  saveApiKey: (key: string) => {
    service.saved.push(key);
    return service.save();
  },
  hasApiKey: () => service.hasKey(),
  checkStoredApiKey: () => service.checkStored(),
  getCostCap: () => Promise.resolve(service.cap),
  getPersistEvaluations: () => Promise.resolve(service.persist),
  setPersistEvaluations: (value: boolean) => {
    service.savedPersist.push(value);
    return service.savePersist();
  },
  getReportLanguage: () => Promise.resolve(service.language),
  setReportLanguage: (value: string) => {
    service.savedLanguages.push(value);
    return service.saveLanguage();
  },
  setCostCap: (value: number) => {
    service.savedCaps.push(value);
    return service.saveCap();
  },
}));

beforeEach(() => {
  service.saved.length = 0;
  service.save = () => Promise.resolve();
  service.hasKey = () => Promise.resolve(false);
  service.checkStored = () => Promise.resolve();
  service.cap = 0.5;
  service.savedCaps.length = 0;
  service.saveCap = () => Promise.resolve();
  service.language = 'en';
  service.persist = false;
  service.savedPersist.length = 0;
  service.savePersist = () => Promise.resolve();
  service.savedLanguages.length = 0;
  service.saveLanguage = () => Promise.resolve();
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

test('settings_shows_the_saved_cost_cap_and_saves_a_new_one', async () => {
  service.cap = 1.25;
  render(<Settings />);
  const field = (await screen.findByDisplayValue('1.25')) as HTMLInputElement;
  fireEvent.change(field, { target: { value: '2' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save cost cap' }));
  expect(await screen.findByText('The cost cap was saved.')).toBeTruthy();
  expect(service.savedCaps).toEqual([2]);
});

test('settings_refuses_a_negative_or_empty_cost_cap_without_saving', async () => {
  render(<Settings />);
  const field = await screen.findByDisplayValue('0.5');
  for (const value of ['-1', '']) {
    fireEvent.change(field, { target: { value } });
    fireEvent.click(screen.getByRole('button', { name: 'Save cost cap' }));
    expect((await screen.findByRole('alert')).textContent).toBe(
      'Enter an amount in dollars, zero or more.',
    );
  }
  expect(service.savedCaps).toEqual([]);
});

test('settings_shows_why_a_cost_cap_was_not_saved', async () => {
  service.saveCap = () =>
    Promise.reject(new Error('The cost cap must be a number from 0 to 1000 dollars.'));
  render(<Settings />);
  await screen.findByDisplayValue('0.5');
  fireEvent.click(screen.getByRole('button', { name: 'Save cost cap' }));
  expect((await screen.findByRole('alert')).textContent).toContain('from 0 to 1000');
});

test('settings_shows_the_saved_language_and_saves_a_change', async () => {
  service.language = 'es';
  render(<Settings />);
  const select = (await screen.findByLabelText('Language of the evaluation')) as HTMLSelectElement;
  await waitFor(() => expect(select.value).toBe('es'));
  fireEvent.change(select, { target: { value: 'en' } });
  expect(await screen.findByText('The report language was saved.')).toBeTruthy();
  expect(service.savedLanguages).toEqual(['en']);
});

test('settings_goes_back_to_the_saved_language_when_saving_fails', async () => {
  service.saveLanguage = () => Promise.reject(new Error('The language must be en or es.'));
  render(<Settings />);
  const select = (await screen.findByLabelText('Language of the evaluation')) as HTMLSelectElement;
  fireEvent.change(select, { target: { value: 'es' } });
  expect((await screen.findByRole('alert')).textContent).toBe('The language must be en or es.');
  expect(select.value).toBe('en');
});

test('toggle_updates_the_persistence_setting', async () => {
  render(<Settings />);
  const box = (await screen.findByLabelText(/Save finished evaluations/)) as HTMLInputElement;
  expect(box.checked).toBe(false);
  fireEvent.click(box);
  expect(await screen.findByText(/will be saved on this computer/)).toBeTruthy();
  expect(box.checked).toBe(true);
  fireEvent.click(box);
  expect(await screen.findByText('Evaluations are not saved.')).toBeTruthy();
  expect(service.savedPersist).toEqual([true, false]);
});

test('the_persistence_toggle_shows_the_saved_value_when_settings_open', async () => {
  service.persist = true;
  render(<Settings />);
  const box = (await screen.findByLabelText(/Save finished evaluations/)) as HTMLInputElement;
  await waitFor(() => expect(box.checked).toBe(true));
});

test('the_persistence_toggle_goes_back_when_saving_fails', async () => {
  service.savePersist = () => Promise.reject(new Error('The settings could not be written.'));
  render(<Settings />);
  const box = (await screen.findByLabelText(/Save finished evaluations/)) as HTMLInputElement;
  fireEvent.click(box);
  expect((await screen.findByRole('alert')).textContent).toBe('The settings could not be written.');
  expect(box.checked).toBe(false);
});
