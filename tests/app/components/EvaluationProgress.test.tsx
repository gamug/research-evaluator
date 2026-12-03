import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import EvaluationProgress from '../../../src/components/EvaluationProgress';

const mocks = vi.hoisted(() => ({
  handler: null as null | ((event: { payload: { step: string; status: string } }) => void),
  unlistened: 0,
  cancel: (() => Promise.resolve(true)) as () => Promise<boolean>,
  cancelCalls: 0,
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: (_name: string, handler: NonNullable<typeof mocks.handler>) => {
    mocks.handler = handler;
    return Promise.resolve(() => {
      mocks.unlistened++;
    });
  },
}));
vi.mock('../../../src/services/evaluation', () => ({
  cancelEvaluation: () => {
    mocks.cancelCalls++;
    return mocks.cancel();
  },
}));

beforeEach(() => {
  mocks.handler = null;
  mocks.unlistened = 0;
  mocks.cancelCalls = 0;
  mocks.cancel = () => Promise.resolve(true);
});
afterEach(cleanup);

async function ready() {
  render(<EvaluationProgress />);
  await waitFor(() => expect(mocks.handler).not.toBeNull());
}
const send = (step: string, status: string) =>
  act(() => mocks.handler?.({ payload: { step, status } }));
const row = (step: string) => document.querySelector(`[data-step="${step}"]`)?.textContent;

test('progress_lists_all_steps_with_their_status', async () => {
  await ready();
  expect(document.querySelectorAll('li')).toHaveLength(7);
  expect(row('problem')).toBe('ProblemWaiting');

  send('problem', 'pending');
  send('literature', 'pending');
  send('problem', 'running');
  expect(row('problem')).toBe('ProblemRunning');
  expect(row('literature')).toBe('Literature reviewPending');
  send('problem', 'done');
  send('literature', 'failed');
  send('consistency', 'cancelled');
  expect(row('problem')).toBe('ProblemDone');
  expect(row('literature')).toBe('Literature reviewFailed');
  expect(row('consistency')).toBe('ConsistencyCancelled');
});

test('events_for_an_unknown_step_are_ignored', async () => {
  await ready();
  send('mystery', 'running');
  expect(document.querySelectorAll('li')).toHaveLength(7);
});

test('cancel_button_calls_cancel_evaluation', async () => {
  await ready();
  send('problem', 'running');
  fireEvent.click(screen.getByRole('button', { name: 'Cancel evaluation' }));
  expect(mocks.cancelCalls).toBe(1);
  expect(await screen.findByRole('button', { name: 'Cancelling…' })).toHaveProperty(
    'disabled',
    true,
  );
});

test('the_cancel_button_is_only_shown_while_a_step_is_pending_or_running', async () => {
  await ready();
  expect(screen.queryByRole('button')).toBeNull();
  send('problem', 'running');
  expect(screen.getByRole('button', { name: 'Cancel evaluation' })).toBeTruthy();
  send('problem', 'done');
  expect(screen.queryByRole('button')).toBeNull();
});

test('a_failed_cancel_shows_why_and_allows_trying_again', async () => {
  mocks.cancel = () => Promise.reject(new Error('Consent is required: accept the notice.'));
  await ready();
  send('problem', 'running');
  fireEvent.click(screen.getByRole('button', { name: 'Cancel evaluation' }));
  expect((await screen.findByRole('alert')).textContent).toContain('Consent is required');
  expect(screen.getByRole('button', { name: 'Cancel evaluation' })).toHaveProperty(
    'disabled',
    false,
  );
});

test('the_listener_is_removed_when_the_component_goes', async () => {
  await ready();
  cleanup();
  await waitFor(() => expect(mocks.unlistened).toBe(1));
});
