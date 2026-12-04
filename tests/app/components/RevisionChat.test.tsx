import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import RevisionChat from '../../../src/components/RevisionChat';
import { forgetChatConfirmation } from '../../../src/services/chatConsent';
import type { IndexState } from '../../../src/services/projects';

const mocks = vi.hoisted(() => ({
  asked: [] as [number, string, boolean][],
  history: [] as unknown[],
  historyError: null as string | null,
  historyGate: null as null | Promise<void>,
  cleared: [] as number[],
  clearError: null as string | null,
  reply: (() =>
    Promise.resolve({
      answer: 'By stratified random sampling.',
      sources: ['methodology', 'results'],
      excerpts_sent: 2,
    })) as () => Promise<unknown>,
}));

vi.mock('../../../src/services/projects', () => ({
  chatHistory: () => {
    const outcome = mocks.historyError
      ? Promise.reject(new Error(mocks.historyError))
      : Promise.resolve(mocks.history);
    return mocks.historyGate ? mocks.historyGate.then(() => outcome) : outcome;
  },
  clearChat: (id: number) => {
    mocks.cleared.push(id);
    return mocks.clearError ? Promise.reject(new Error(mocks.clearError)) : Promise.resolve(2);
  },
  askRevision: (id: number, question: string, confirmed: boolean) => {
    mocks.asked.push([id, question, confirmed]);
    return mocks.reply();
  },
}));

beforeEach(() => {
  forgetChatConfirmation();
  mocks.history = [];
  mocks.historyError = null;
  mocks.historyGate = null;
  mocks.cleared = [];
  mocks.clearError = null;
  mocks.asked = [];
  mocks.reply = () =>
    Promise.resolve({
      answer: 'By stratified random sampling.',
      sources: ['methodology', 'results'],
      excerpts_sent: 2,
    });
});
afterEach(cleanup);

/** Opens the chat and waits for the earlier messages to be read, as a person would. */
async function open(
  state: IndexState = 'ready',
  extra: Partial<{ error: string | null; onRetry: () => void; onAddText: () => void }> = {},
) {
  const view = renderChat(state, extra);
  await waitFor(() => expect(screen.queryByText('Loading earlier messages…')).toBeNull());
  return view;
}

function renderChat(
  state: IndexState,
  extra: Partial<{ error: string | null; onRetry: () => void; onAddText: () => void }> = {},
) {
  return render(
    <RevisionChat
      revisionId={4}
      subject="First draft"
      index={{ state, error: extra.error ?? null }}
      onRetry={extra.onRetry ?? (() => {})}
      onAddText={extra.onAddText ?? (() => {})}
    />,
  );
}
const box = () => screen.getByRole('textbox', { name: 'Question' }) as HTMLTextAreaElement;
const type = (text: string) => fireEvent.change(box(), { target: { value: text } });

test('a_question_shows_the_answer_and_its_sections', async () => {
  await open();
  type('How was the sample selected?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  const log = screen.getByRole('log');
  expect(await within(log).findByText('By stratified random sampling.')).toBeTruthy();
  expect(within(log).getByText('How was the sample selected?')).toBeTruthy();
  expect(within(log).getByText('Sections used: Methodology, Results')).toBeTruthy();
  expect(mocks.asked.map(([id, question]) => [id, question])).toEqual([
    [4, 'How was the sample selected?'],
  ]);
  // The box is empty again, ready for the next question.
  expect(box().value).toBe('');
});

test('an_answer_that_used_no_section_shows_no_sections_line', async () => {
  mocks.reply = () =>
    Promise.resolve({
      answer: 'The document does not answer this.',
      sources: [],
      excerpts_sent: 0,
    });
  await open();
  type('Who won the world cup?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('The document does not answer this.');
  expect(screen.queryByText(/Sections used/)).toBeNull();
});

test('the_answer_is_shown_as_text_not_as_markup', async () => {
  mocks.reply = () =>
    Promise.resolve({
      answer: '<b>bold</b> <img src=x onerror=alert(1)>',
      sources: [],
      excerpts_sent: 1,
    });
  const { container } = await open();
  type('Anything?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('<b>bold</b> <img src=x onerror=alert(1)>');
  expect(container.querySelector('b')).toBeNull();
  expect(container.querySelector('img')).toBeNull();
});

test('enter_sends_and_shift_enter_adds_a_line', async () => {
  await open();
  type('First line');
  fireEvent.keyDown(box(), { key: 'Enter', shiftKey: true });
  expect(mocks.asked).toEqual([]);
  fireEvent.keyDown(box(), { key: 'Enter' });
  await waitFor(() => expect(mocks.asked.length).toBe(1));
  expect(mocks.asked[0]![1]).toBe('First line');
});

test('enter_while_composing_does_not_send', async () => {
  await open();
  type('Para');
  fireEvent.keyDown(box(), { key: 'Enter', isComposing: true });
  expect(mocks.asked).toEqual([]);
});

test('a_blank_question_is_not_sent', async () => {
  await open();
  type('   ');
  fireEvent.keyDown(box(), { key: 'Enter' });
  expect(mocks.asked).toEqual([]);
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
});

test('while_waiting_the_chat_is_busy_and_a_second_send_does_nothing', async () => {
  let finish: (value: unknown) => void = () => {};
  mocks.reply = () => new Promise((resolve) => (finish = resolve));
  await open();
  type('First?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  expect(await screen.findByText('Looking through the revision…')).toBeTruthy();
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
  type('Second?');
  fireEvent.keyDown(box(), { key: 'Enter' });
  expect(mocks.asked.length).toBe(1);
  finish({ answer: 'Done.', sources: [], excerpts_sent: 1 });
  await screen.findByText('Done.');
  expect(screen.queryByText('Looking through the revision…')).toBeNull();
});

test('an_error_is_shown_and_the_question_can_be_asked_again', async () => {
  mocks.reply = () => Promise.reject(new Error('The service is unavailable.'));
  await open();
  type('Will this fail?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  expect((await screen.findByRole('alert')).textContent).toContain('unavailable');
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
  type('Another?');
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(false);
});

test('the_input_is_disabled_with_the_reason_while_indexing', async () => {
  for (const state of ['pending', 'indexing'] as const) {
    cleanup();
    open(state);
    expect(box().disabled).toBe(true);
    expect(screen.getByText(/the chat opens when the text is ready/i)).toBeTruthy();
    expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
  }
});

test('a_failed_index_says_why_and_links_to_retry', async () => {
  const onRetry = vi.fn();
  await open('failed', { error: 'The model file is missing.', onRetry });
  expect(box().disabled).toBe(true);
  expect(screen.getByText('Indexing failed')).toBeTruthy();
  expect(screen.getAllByText('The model file is missing.').length).toBeGreaterThan(0);
  fireEvent.click(screen.getByRole('button', { name: /retry/i }));
  expect(onRetry).toHaveBeenCalledTimes(1);
});

test('the_tab_for_a_revision_without_text_explains_how_to_add_it', async () => {
  const onAddText = vi.fn();
  await open('none', { onAddText });
  expect(box().disabled).toBe(true);
  expect(screen.getByText(/No text stored/)).toBeTruthy();
  expect(screen.getByText(/saved before its text was kept/i)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: /add text from the file/i }));
  expect(onAddText).toHaveBeenCalledTimes(1);
});

test('a_ready_revision_has_no_explanation_and_an_enabled_box', async () => {
  await open('ready');
  expect(box().disabled).toBe(false);
  expect(screen.queryByText(/No text stored/)).toBeNull();
  expect(screen.queryByText(/Indexing/)).toBeNull();
});

test('the_conversation_is_kept_when_the_index_state_changes_to_ready_again', async () => {
  const { rerender } = await open('ready');
  type('Q1?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('By stratified random sampling.');
  rerender(
    <RevisionChat
      revisionId={4}
      subject="First draft"
      index={{ state: 'indexing', error: null }}
      onRetry={() => {}}
      onAddText={() => {}}
    />,
  );
  expect(screen.getByText('Q1?')).toBeTruthy();
});

test('an_index_state_that_could_not_be_read_is_not_shown_as_no_text', () => {
  render(
    <RevisionChat
      revisionId={4}
      subject="First draft"
      index={null}
      onRetry={() => {}}
      onAddText={() => {}}
    />,
  );
  expect(screen.getByText(/could not be read/)).toBeTruthy();
  expect(screen.queryByText(/No text stored/)).toBeNull();
  expect(screen.queryByRole('button', { name: /add text/i })).toBeNull();
  expect(box().disabled).toBe(true);
});

test('the_keys_are_explained_in_text_the_box_points_to', async () => {
  await open();
  const hint = screen.getByText('Enter sends. Shift+Enter adds a line.');
  expect(box().getAttribute('aria-describedby')).toBe(hint.id);
  expect(hint.id).not.toBe('');
});

const NEEDS_CONFIRMATION =
  'Confirmation is required: answering sends 2 excerpts of the revision and your question to DeepSeek.';
/** Refuses until the question comes with a confirmation, as the backend does for excerpts. */
const refuseUntilConfirmed = () => {
  mocks.reply = () => {
    const [, , confirmed] = mocks.asked[mocks.asked.length - 1]!;
    return confirmed
      ? Promise.resolve({ answer: 'By sampling.', sources: ['methodology'], excerpts_sent: 2 })
      : Promise.reject(new Error(NEEDS_CONFIRMATION));
  };
};
const ask = (text: string) => {
  type(text);
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
};
const notice = () => screen.findByRole('alertdialog');

test('the_first_question_asks_for_confirmation_once', async () => {
  refuseUntilConfirmed();
  await open();
  ask('How was the sample selected?');
  const dialog = await notice();
  expect(within(dialog).getByText(/DeepSeek/, { selector: 'p' })).toBeTruthy();
  expect(within(dialog).getByText(/never the whole file/)).toBeTruthy();
  // It says how far the agreement goes: every revision, until the application is closed.
  expect(
    within(dialog).getByText(/until\s+you close the application, questions about any revision/),
  ).toBeTruthy();
  expect(within(dialog).getByText(/How was the sample selected\?/)).toBeTruthy();
  // Nothing was confirmed yet: the only call was the one that found excerpts.
  expect(mocks.asked.map((a) => a[2])).toEqual([false]);
  fireEvent.click(within(dialog).getByRole('button', { name: 'Send to DeepSeek' }));
  expect(await screen.findByText('By sampling.')).toBeTruthy();
  expect(mocks.asked.map((a) => [a[1], a[2]])).toEqual([
    ['How was the sample selected?', false],
    ['How was the sample selected?', true],
  ]);
  // The second question goes straight away: it is asked once.
  ask('And the test?');
  await waitFor(() => expect(mocks.asked.length).toBe(3));
  expect(mocks.asked[2]!.slice(1)).toEqual(['And the test?', true]);
  expect(screen.queryByRole('alertdialog')).toBeNull();
});

test('cancelling_sends_nothing', async () => {
  refuseUntilConfirmed();
  await open();
  ask('How was the sample selected?');
  const dialog = await notice();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(mocks.asked.map((a) => a[2])).toEqual([false]);
  // The question is back in the box, and is not in the conversation as if it had been asked.
  expect(box().value).toBe('How was the sample selected?');
  expect(within(screen.getByRole('log')).queryByText('How was the sample selected?')).toBeNull();
});

test('the_notice_has_the_safe_choice_focused_and_escape_cancels', async () => {
  refuseUntilConfirmed();
  await open();
  ask('Q?');
  const dialog = await notice();
  // The focus is set by an effect after the notice appears, so wait for it.
  await waitFor(() =>
    expect(document.activeElement).toBe(within(dialog).getByRole('button', { name: 'Cancel' })),
  );
  fireEvent.keyDown(dialog, { key: 'Escape' });
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(mocks.asked.map((a) => a[2])).toEqual([false]);
});

test('a_question_the_document_does_not_answer_needs_no_notice', async () => {
  mocks.reply = () =>
    Promise.resolve({
      answer: 'The document does not answer this.',
      sources: [],
      excerpts_sent: 0,
    });
  await open();
  ask('Who won the world cup?');
  await screen.findByText('The document does not answer this.');
  expect(screen.queryByRole('alertdialog')).toBeNull();
});

test('the_box_is_not_used_while_the_notice_is_open', async () => {
  refuseUntilConfirmed();
  await open();
  ask('Q?');
  await notice();
  type('Another');
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
  fireEvent.keyDown(box(), { key: 'Enter' });
  expect(mocks.asked.length).toBe(1);
});

test('an_error_shows_the_reason_and_retry_resends_the_question', async () => {
  let attempts = 0;
  mocks.reply = () =>
    ++attempts === 1
      ? Promise.reject(new Error('Add your DeepSeek key in Settings first.'))
      : Promise.resolve({ answer: 'Second time.', sources: [], excerpts_sent: 1 });
  await open();
  ask('Will this work?');
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toContain('DeepSeek key');
  fireEvent.click(
    within(alert.parentElement as HTMLElement).getByRole('button', { name: 'Retry' }),
  );
  expect(await screen.findByText('Second time.')).toBeTruthy();
  expect(mocks.asked.map((a) => a[1])).toEqual(['Will this work?', 'Will this work?']);
  expect(screen.queryByRole('alert')).toBeNull();
  // Resent, not asked twice in the conversation.
  expect(within(screen.getByRole('log')).getAllByText('Will this work?')).toHaveLength(1);
});

test('a_new_question_after_an_error_clears_the_retry', async () => {
  let attempts = 0;
  mocks.reply = () =>
    ++attempts === 1
      ? Promise.reject(new Error('The service is unavailable.'))
      : Promise.resolve({ answer: 'Fine.', sources: [], excerpts_sent: 1 });
  await open();
  ask('First?');
  await screen.findByRole('alert');
  ask('Second?');
  await screen.findByText('Fine.');
  expect(screen.queryByRole('alert')).toBeNull();
  expect(screen.queryByRole('button', { name: 'Retry' })).toBeNull();
});

test('a_retry_that_fails_again_shows_the_new_reason', async () => {
  let attempts = 0;
  mocks.reply = () => Promise.reject(new Error(`Failure number ${++attempts}.`));
  await open();
  ask('Q?');
  await screen.findByText('Failure number 1.');
  fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
  expect(await screen.findByText('Failure number 2.')).toBeTruthy();
});

test('the_confirmation_lasts_for_the_session_not_for_one_revision', async () => {
  refuseUntilConfirmed();
  const first = await open();
  ask('Q1?');
  fireEvent.click(within(await notice()).getByRole('button', { name: 'Send to DeepSeek' }));
  await screen.findByText('By sampling.');
  first.unmount();
  render(
    <RevisionChat
      revisionId={9}
      subject="Other"
      index={{ state: 'ready', error: null }}
      onRetry={() => {}}
      onAddText={() => {}}
    />,
  );
  await waitFor(() => expect(box().disabled).toBe(false));
  mocks.asked = [];
  ask('Q2?');
  await screen.findByText('By sampling.');
  expect(mocks.asked).toEqual([[9, 'Q2?', true]]);
  expect(screen.queryByRole('alertdialog')).toBeNull();
});

test('focus_goes_back_to_the_box_when_the_notice_closes', async () => {
  refuseUntilConfirmed();
  await open();
  ask('Q?');
  fireEvent.click(within(await notice()).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(document.activeElement).toBe(box()));
  ask('Q?');
  fireEvent.click(within(await notice()).getByRole('button', { name: 'Send to DeepSeek' }));
  await screen.findByText('By sampling.');
  await waitFor(() => expect(document.activeElement).toBe(box()));
});

const stored = (
  id: number,
  role: 'user' | 'assistant',
  content: string,
  sources: string[] = [],
) => ({
  id,
  role,
  content,
  sources,
  created_at: '2026-03-01T10:00:00Z',
});
const earlierChat = () => [
  stored(1, 'user', 'How was the sample selected?'),
  stored(2, 'assistant', 'By stratified sampling.', ['methodology']),
  stored(3, 'user', 'And the test?'),
  stored(4, 'assistant', 'A paired t-test.', ['methodology', 'results']),
];

test('earlier_messages_are_shown_when_the_revision_opens', async () => {
  mocks.history = earlierChat();
  await open();
  const log = screen.getByRole('log');
  expect(within(log).getByText('How was the sample selected?')).toBeTruthy();
  expect(within(log).getByText('By stratified sampling.')).toBeTruthy();
  expect(within(log).getByText('Sections used: Methodology')).toBeTruthy();
  expect(within(log).getByText('Sections used: Methodology, Results')).toBeTruthy();
  // In the order they were asked.
  const order = within(log)
    .getAllByText(/sample selected|stratified|And the test|paired/)
    .map((node) => node.textContent);
  expect(order).toEqual([
    'How was the sample selected?',
    'By stratified sampling.',
    'And the test?',
    'A paired t-test.',
  ]);
  // The invitation to ask is for an empty chat only.
  expect(screen.queryByText(/Ask about this revision\./)).toBeNull();
});

test('a_new_question_follows_the_earlier_messages', async () => {
  mocks.history = earlierChat();
  await open();
  type('One more?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('By stratified random sampling.');
  const texts = within(screen.getByRole('log'))
    .getAllByText(/./, { selector: 'span.whitespace-pre-wrap' })
    .map((node) => node.textContent);
  expect(texts).toEqual([
    'How was the sample selected?',
    'By stratified sampling.',
    'And the test?',
    'A paired t-test.',
    'One more?',
    'By stratified random sampling.',
  ]);
});

test('the_box_waits_for_the_earlier_messages', async () => {
  let release: () => void = () => {};
  mocks.historyGate = new Promise((resolve) => (release = resolve));
  mocks.history = earlierChat();
  renderChat('ready');
  expect(screen.getByText('Loading earlier messages…')).toBeTruthy();
  expect(box().disabled).toBe(true);
  release();
  await waitFor(() => expect(box().disabled).toBe(false));
  expect(screen.getByText('A paired t-test.')).toBeTruthy();
});

test('the_earlier_messages_are_shown_even_when_the_revision_cannot_be_asked_about_now', async () => {
  mocks.history = earlierChat();
  await open('failed', { error: 'The model file is missing.' });
  expect(screen.getByText('A paired t-test.')).toBeTruthy();
  expect(box().disabled).toBe(true);
});

test('a_history_that_cannot_be_read_says_so_and_can_be_read_again', async () => {
  mocks.historyError = 'The earlier messages could not be read.';
  await open();
  expect((await screen.findByRole('alert')).textContent).toContain('could not be read');
  expect(box().disabled).toBe(true);
  mocks.historyError = null;
  mocks.history = earlierChat();
  fireEvent.click(screen.getByRole('button', { name: 'Load again' }));
  expect(await screen.findByText('A paired t-test.')).toBeTruthy();
  expect(screen.queryByRole('alert')).toBeNull();
  await waitFor(() => expect(box().disabled).toBe(false));
});

test('there_is_nothing_to_clear_in_an_empty_chat', async () => {
  await open();
  expect(screen.queryByRole('button', { name: 'Clear chat' })).toBeNull();
});

test('clear_chat_asks_first', async () => {
  mocks.history = earlierChat();
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  const dialog = await screen.findByRole('alertdialog');
  expect(within(dialog).getByText(/cannot be undone/i)).toBeTruthy();
  expect(mocks.cleared).toEqual([]);
  // The safe choice has the focus.
  expect(document.activeElement).toBe(
    within(dialog).getByRole('button', { name: 'Keep the chat' }),
  );
});

test('clearing_empties_the_list', async () => {
  mocks.history = earlierChat();
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  fireEvent.click(
    within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Clear the chat' }),
  );
  await waitFor(() => expect(mocks.cleared).toEqual([4]));
  await waitFor(() => expect(screen.queryByText('A paired t-test.')).toBeNull());
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(screen.queryByRole('button', { name: 'Clear chat' })).toBeNull();
  expect(screen.getByText(/Ask about this revision\./)).toBeTruthy();
  expect(document.activeElement).toBe(box());
});

test('cancelling_keeps_the_messages', async () => {
  mocks.history = earlierChat();
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  fireEvent.click(
    within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Keep the chat' }),
  );
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(mocks.cleared).toEqual([]);
  expect(screen.getByText('A paired t-test.')).toBeTruthy();
  // Escape does the same.
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  fireEvent.keyDown(await screen.findByRole('alertdialog'), { key: 'Escape' });
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(mocks.cleared).toEqual([]);
});

test('a_clear_that_is_refused_shows_the_reason_and_keeps_the_messages', async () => {
  mocks.history = earlierChat();
  mocks.clearError = 'A question about this revision is being answered.';
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  fireEvent.click(
    within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Clear the chat' }),
  );
  expect((await screen.findByRole('alert')).textContent).toContain('being answered');
  expect(screen.getByText('A paired t-test.')).toBeTruthy();
});

test('the_chat_cannot_be_cleared_while_a_question_is_being_answered', async () => {
  mocks.history = earlierChat();
  mocks.reply = () => new Promise(() => {});
  await open();
  type('Slow?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('Looking through the revision…');
  expect((screen.getByRole('button', { name: 'Clear chat' }) as HTMLButtonElement).disabled).toBe(
    true,
  );
});

test('an_answer_that_could_not_be_saved_says_so', async () => {
  mocks.reply = () =>
    Promise.resolve({ answer: 'Paid for.', sources: [], excerpts_sent: 1, saved: false });
  await open();
  type('Q?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('Paid for.');
  expect(screen.getByText(/could not be saved/i)).toBeTruthy();
});

test('a_saved_answer_has_no_such_note', async () => {
  mocks.reply = () =>
    Promise.resolve({ answer: 'Kept.', sources: [], excerpts_sent: 1, saved: true });
  await open();
  type('Q?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('Kept.');
  expect(screen.queryByText(/could not be saved/i)).toBeNull();
});

test('the_loading_notice_is_not_inside_the_live_log_so_it_is_read_once', async () => {
  let release: () => void = () => {};
  mocks.historyGate = new Promise((resolve) => (release = resolve));
  renderChat('ready');
  const status = screen.getByText('Loading earlier messages…');
  expect(screen.getByRole('log').contains(status)).toBe(false);
  expect(screen.getByRole('log').getAttribute('aria-busy')).toBe('true');
  release();
  await waitFor(() => expect(screen.queryByText('Loading earlier messages…')).toBeNull());
  expect(screen.getByRole('log').getAttribute('aria-busy')).toBe('false');
});

test('focus_does_not_fall_to_the_page_when_the_box_is_off_and_the_chat_is_cleared', async () => {
  mocks.history = earlierChat();
  await open('failed', { error: 'The model file is missing.' });
  expect(box().disabled).toBe(true);
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  fireEvent.click(
    within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Clear the chat' }),
  );
  await waitFor(() => expect(mocks.cleared).toEqual([4]));
  // The box cannot take the focus, so the conversation does.
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('log')));
});

test('keeping_the_chat_with_the_box_off_gives_the_focus_to_the_conversation', async () => {
  mocks.history = earlierChat();
  await open('failed', { error: 'The model file is missing.' });
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  fireEvent.click(
    within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Keep the chat' }),
  );
  expect(document.activeElement).toBe(screen.getByRole('log'));
});
