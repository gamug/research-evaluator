import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ConsentGate from '../../../src/components/ConsentGate';

const service = vi.hoisted(() => ({
  accepted: (() => Promise.resolve(false)) as () => Promise<boolean>,
  accept: (() => Promise.resolve()) as () => Promise<void>,
  acceptCalls: 0,
}));

vi.mock('../../../src/services/consent', () => ({
  consentAccepted: () => service.accepted(),
  acceptConsent: () => {
    service.acceptCalls++;
    return service.accept();
  },
}));

beforeEach(() => {
  service.accepted = () => Promise.resolve(false);
  service.accept = () => Promise.resolve();
  service.acceptCalls = 0;
});
afterEach(cleanup);

function renderGate() {
  render(
    <ConsentGate>
      <p>Evaluation screen</p>
    </ConsentGate>,
  );
}

test('evaluation_is_blocked_until_consent_is_accepted', async () => {
  renderGate();
  expect(await screen.findByRole('dialog')).toBeTruthy();
  expect(screen.queryByText('Evaluation screen')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'I understand and accept' }));
  expect(await screen.findByText('Evaluation screen')).toBeTruthy();
  expect(service.acceptCalls).toBe(1);
});

test('consent_notice_names_deepseek_and_says_document_text_is_sent', async () => {
  renderGate();
  const dialog = await screen.findByRole('dialog');
  expect(dialog.textContent).toContain('DeepSeek');
  expect(dialog.textContent).toContain('document text is sent');
});

test('consent_gate_shows_the_screen_when_consent_was_already_accepted', async () => {
  service.accepted = () => Promise.resolve(true);
  renderGate();
  expect(await screen.findByText('Evaluation screen')).toBeTruthy();
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('consent_gate_shows_nothing_while_it_checks', () => {
  service.accepted = () => new Promise<boolean>(() => {});
  renderGate();
  expect(screen.queryByText('Evaluation screen')).toBeNull();
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('consent_gate_stays_blocked_and_explains_when_saving_fails', async () => {
  service.accept = () => Promise.reject(new Error('The settings database failed.'));
  renderGate();
  fireEvent.click(await screen.findByRole('button', { name: 'I understand and accept' }));
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toBe('The settings database failed.');
  expect(screen.queryByText('Evaluation screen')).toBeNull();
});

test('consent_gate_stays_blocked_when_the_check_fails', async () => {
  service.accepted = () => Promise.reject(new Error('The settings database failed.'));
  renderGate();
  expect((await screen.findByRole('alert')).textContent).toBe('The settings database failed.');
  expect(screen.queryByText('Evaluation screen')).toBeNull();
});

test('consent_notice_says_that_checking_the_key_contacts_deepseek', async () => {
  renderGate();
  const dialog = await screen.findByRole('dialog');
  expect(dialog.textContent).toContain('API key is sent to DeepSeek');
  expect(dialog.textContent).toContain('no document text');
});

test('consent_dialog_moves_focus_to_the_accept_button', async () => {
  renderGate();
  const button = await screen.findByRole('button', { name: 'I understand and accept' });
  // Focus moves in a passive effect, which may run just after the button appears.
  await waitFor(() => expect(document.activeElement).toBe(button));
});
