import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import RevisionChat from '../../../src/components/RevisionChat';
import type { IndexState } from '../../../src/services/projects';

const mocks = vi.hoisted(() => ({
  asked: [] as [number, string, boolean][],
  reply: (() =>
    Promise.resolve({
      answer: 'By stratified random sampling.',
      sources: ['methodology', 'results'],
      excerpts_sent: 2,
    })) as () => Promise<unknown>,
}));

vi.mock('../../../src/services/projects', () => ({
  askRevision: (id: number, question: string, confirmed: boolean) => {
    mocks.asked.push([id, question, confirmed]);
    return mocks.reply();
  },
}));

beforeEach(() => {
  mocks.asked = [];
  mocks.reply = () =>
    Promise.resolve({
      answer: 'By stratified random sampling.',
      sources: ['methodology', 'results'],
      excerpts_sent: 2,
    });
});
afterEach(cleanup);

function open(
  state: IndexState = 'ready',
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
  open();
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
  open();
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
  const { container } = open();
  type('Anything?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  await screen.findByText('<b>bold</b> <img src=x onerror=alert(1)>');
  expect(container.querySelector('b')).toBeNull();
  expect(container.querySelector('img')).toBeNull();
});

test('enter_sends_and_shift_enter_adds_a_line', async () => {
  open();
  type('First line');
  fireEvent.keyDown(box(), { key: 'Enter', shiftKey: true });
  expect(mocks.asked).toEqual([]);
  fireEvent.keyDown(box(), { key: 'Enter' });
  await waitFor(() => expect(mocks.asked.length).toBe(1));
  expect(mocks.asked[0]![1]).toBe('First line');
});

test('enter_while_composing_does_not_send', () => {
  open();
  type('Para');
  fireEvent.keyDown(box(), { key: 'Enter', isComposing: true });
  expect(mocks.asked).toEqual([]);
});

test('a_blank_question_is_not_sent', () => {
  open();
  type('   ');
  fireEvent.keyDown(box(), { key: 'Enter' });
  expect(mocks.asked).toEqual([]);
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
});

test('while_waiting_the_chat_is_busy_and_a_second_send_does_nothing', async () => {
  let finish: (value: unknown) => void = () => {};
  mocks.reply = () => new Promise((resolve) => (finish = resolve));
  open();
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
  open();
  type('Will this fail?');
  fireEvent.click(screen.getByRole('button', { name: 'Send' }));
  expect((await screen.findByRole('alert')).textContent).toContain('unavailable');
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
  type('Another?');
  expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(false);
});

test('the_input_is_disabled_with_the_reason_while_indexing', () => {
  for (const state of ['pending', 'indexing'] as const) {
    cleanup();
    open(state);
    expect(box().disabled).toBe(true);
    expect(screen.getByText(/the chat opens when the text is ready/i)).toBeTruthy();
    expect((screen.getByRole('button', { name: 'Send' }) as HTMLButtonElement).disabled).toBe(true);
  }
});

test('a_failed_index_says_why_and_links_to_retry', () => {
  const onRetry = vi.fn();
  open('failed', { error: 'The model file is missing.', onRetry });
  expect(box().disabled).toBe(true);
  expect(screen.getByText('Indexing failed')).toBeTruthy();
  expect(screen.getAllByText('The model file is missing.').length).toBeGreaterThan(0);
  fireEvent.click(screen.getByRole('button', { name: /retry/i }));
  expect(onRetry).toHaveBeenCalledTimes(1);
});

test('the_tab_for_a_revision_without_text_explains_how_to_add_it', () => {
  const onAddText = vi.fn();
  open('none', { onAddText });
  expect(box().disabled).toBe(true);
  expect(screen.getByText(/No text stored/)).toBeTruthy();
  expect(screen.getByText(/saved before its text was kept/i)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: /add text from the file/i }));
  expect(onAddText).toHaveBeenCalledTimes(1);
});

test('a_ready_revision_has_no_explanation_and_an_enabled_box', () => {
  open('ready');
  expect(box().disabled).toBe(false);
  expect(screen.queryByText(/No text stored/)).toBeNull();
  expect(screen.queryByText(/Indexing/)).toBeNull();
});

test('the_conversation_is_kept_when_the_index_state_changes_to_ready_again', async () => {
  const { rerender } = open('ready');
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

test('the_keys_are_explained_in_text_the_box_points_to', () => {
  open();
  const hint = screen.getByText('Enter sends. Shift+Enter adds a line.');
  expect(box().getAttribute('aria-describedby')).toBe(hint.id);
  expect(hint.id).not.toBe('');
});
