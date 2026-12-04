import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import RevisionWorkspace from '../../../src/components/RevisionWorkspace';
import type { ProjectSummary, RevisionRow } from '../../../src/services/projects';

type IndexEvent = { revision_id: number; state: string; error: string | null };

const state = vi.hoisted(() => ({
  indexes: [] as { revision_id: number; state: string; error: string | null }[],
  indexFails: false,
  indexReads: 0,
  indexGate: null as null | Promise<void>,
  listener: null as null | ((event: IndexEvent) => void),
  unlistened: 0,
  requested: [] as number[],
  reportFails: false,
  retried: [] as number[],
  retryFails: false,
  retryGate: null as null | Promise<void>,
  picked: null as string | null,
  pickGate: null as null | Promise<void>,
  added: [] as [number, string][],
  addError: null as string | null,
}));

vi.mock('../../../src/services/projects', () => ({
  getRevision: (id: number) => {
    state.requested.push(id);
    if (state.reportFails) return Promise.reject(new Error('The revision could not be loaded.'));
    return Promise.resolve({
      overall: 3.25,
      steps: [],
      metrics: {
        pages: 1,
        sections: 6,
        words: 10,
        paragraphs: 1,
        tables: 0,
        figures: 0,
        citations: 0,
        references: 0,
        avg_paragraph_words: 10,
        headings: 6,
        approximate: false,
      },
      language: 'en',
    });
  },
  listIndexStates: () => {
    state.indexReads += 1;
    if (state.indexFails) return Promise.reject(new Error('The index state could not be loaded.'));
    // The answer is what was true when the read began, however late it is delivered.
    const snapshot = state.indexes;
    return state.indexGate ? state.indexGate.then(() => snapshot) : Promise.resolve(snapshot);
  },
  onIndexState: (callback: typeof state.listener) => {
    state.listener = callback;
    return Promise.resolve(() => {
      state.unlistened += 1;
    });
  },
  retryIndex: (id: number) => {
    state.retried.push(id);
    const outcome = state.retryFails
      ? Promise.reject(new Error('No text is held.'))
      : Promise.resolve();
    return state.retryGate ? state.retryGate.then(() => outcome) : outcome;
  },
  indexRevisionFromFile: (id: number, path: string) => {
    state.added.push([id, path]);
    return state.addError ? Promise.reject(new Error(state.addError)) : Promise.resolve();
  },
  // Used by the real RevisionActions in the header.
  renameRevision: () => Promise.resolve(),
  moveRevision: () => Promise.resolve(),
  deleteRevision: () => Promise.resolve(),
  createProject: () => Promise.resolve(99),
}));

vi.mock('../../../src/services/dialogs', () => ({
  pickDocument: () =>
    state.pickGate ? state.pickGate.then(() => state.picked) : Promise.resolve(state.picked),
}));

vi.mock('../../../src/components/ExportPanel', () => ({
  default: () => <div data-testid="export">Export the report</div>,
}));

vi.mock('../../../src/components/CompareView', () => ({
  default: ({ older, newer }: { older: number; newer: number }) => (
    <div data-testid="compare">
      Comparison of {older} and {newer}
    </div>
  ),
}));

vi.mock('../../../src/components/RevisionChat', async () => {
  const { useState } = await import('react');
  return {
    default: ({ revisionId, index }: { revisionId: number; index: { state: string } | null }) => {
      const [text, setText] = useState('');
      return (
        <div data-testid="chat">
          Chat of revision {revisionId}, index {index ? index.state : 'unknown'}
          <input
            aria-label="Your question"
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
        </div>
      );
    },
  };
});

const projects: ProjectSummary[] = [
  {
    id: 7,
    name: 'Thesis',
    created_at: '2026-01-01T00:00:00Z',
    revision_count: 3,
    last_revision_at: null,
    latest_overall: null,
  },
  {
    id: 8,
    name: 'Paper',
    created_at: '2026-01-01T00:00:00Z',
    revision_count: 1,
    last_revision_at: null,
    latest_overall: null,
  },
];

const make = (
  id: number,
  projectId: number | null,
  createdAt: string,
  label: string | null = null,
): RevisionRow => ({
  revision_id: id,
  project_id: projectId,
  created_at: createdAt,
  label,
  file_name: null,
  overall: 3,
});

const first = make(1, 7, '2026-01-10T10:00:00Z', 'first draft');
const second = make(2, 7, '2026-02-10T10:00:00Z');
const third = make(3, 7, '2026-03-10T10:00:00Z', 'third');
const other = make(4, 8, '2026-01-20T10:00:00Z', 'in paper');
const loose = make(5, null, '2026-04-01T10:00:00Z', 'loose');

const handlers = { onTab: vi.fn(), onChanged: vi.fn(), onDeleted: vi.fn() };

function show(
  row: RevisionRow,
  options: {
    tab?: 'report' | 'compare' | 'chat';
    exportable?: boolean;
    siblings?: RevisionRow[];
  } = {},
) {
  const props = {
    row,
    siblings: options.siblings ?? [first, second, third, other, loose],
    projects,
    tab: options.tab ?? 'report',
    exportable: options.exportable ?? false,
    ...handlers,
  };
  const view = render(<RevisionWorkspace {...props} />);
  return {
    ...view,
    again: (changes: Partial<typeof props>) =>
      view.rerender(<RevisionWorkspace {...props} {...changes} />),
  };
}

beforeEach(() => {
  Object.assign(state, {
    indexes: [],
    indexFails: false,
    indexReads: 0,
    indexGate: null,
    listener: null,
    unlistened: 0,
    requested: [],
    reportFails: false,
    retried: [],
    retryFails: false,
    retryGate: null,
    picked: null,
    pickGate: null,
    added: [],
    addError: null,
  });
  handlers.onTab.mockReset();
  handlers.onChanged.mockReset();
  handlers.onDeleted.mockReset();
});
afterEach(cleanup);

const emit = (revision_id: number, stateName: string, error: string | null = null) =>
  act(() => state.listener?.({ revision_id, state: stateName, error }));

test('the_report_tab_shows_the_stored_evaluation', async () => {
  show(first);
  expect(await screen.findByText('Evaluation results')).toBeTruthy();
  expect(state.requested).toEqual([1]);
  expect(screen.getByRole('tab', { name: 'Report' }).getAttribute('aria-selected')).toBe('true');
});

test('a_report_that_cannot_be_loaded_is_reported', async () => {
  state.reportFails = true;
  show(first);
  expect((await screen.findByRole('alert')).textContent).toContain(
    'The revision could not be loaded.',
  );
});

test('the_export_panel_is_shown_only_when_exportable', async () => {
  const view = show(first);
  await screen.findByText('Evaluation results');
  expect(screen.queryByTestId('export')).toBeNull();
  view.again({ exportable: true });
  expect(screen.getByTestId('export')).toBeTruthy();
});

test('the_header_shows_unfiled_or_the_project_name', async () => {
  const view = show(first);
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('first draft');
  expect(screen.getByText(/2026-01-10/)).toBeTruthy();
  expect(screen.getByText(/Thesis/)).toBeTruthy();
  view.unmount();
  show(loose);
  expect(screen.getByText(/Unfiled/)).toBeTruthy();
  expect(screen.queryByText(/Thesis/)).toBeNull();
});

test('an_unnamed_revision_is_called_by_its_number_in_the_header', async () => {
  show(second);
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Revision #2');
});

test('the_header_offers_the_revision_actions_and_compare_only_for_a_filed_revision', async () => {
  const view = show(first);
  expect(screen.getByRole('button', { name: 'Rename' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Compare with…' }));
  expect(handlers.onTab).toHaveBeenCalledWith('compare');
  view.unmount();
  show(loose);
  expect(screen.getByRole('button', { name: 'Move to project' })).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Compare with…' })).toBeNull();
});

test('an_unfiled_revision_explains_that_it_cannot_be_compared', async () => {
  show(loose, { tab: 'compare' });
  expect(
    within(screen.getByRole('tabpanel', { name: 'Compare' })).getByText(
      'Move this revision to a project to compare it.',
    ),
  ).toBeTruthy();
  expect(screen.queryByLabelText('Compare with')).toBeNull();
});

test('the_compare_picker_lists_only_revisions_of_the_same_project', async () => {
  show(second, { tab: 'compare' });
  const picker = screen.getByLabelText('Compare with') as HTMLSelectElement;
  const names = Array.from(picker.options).map((o) => o.text);
  // The revision itself, the other project's revision and the Unfiled one are not offered.
  expect(names).toEqual(['Choose a revision', 'first draft · 2026-01-10', 'third · 2026-03-10']);
});

test('choosing_a_sibling_shows_the_comparison_with_the_older_revision_first', async () => {
  show(second, { tab: 'compare' });
  const picker = screen.getByLabelText('Compare with');
  fireEvent.change(picker, { target: { value: '3' } });
  expect((await screen.findByTestId('compare')).textContent).toBe('Comparison of 2 and 3');
  fireEvent.change(picker, { target: { value: '1' } });
  expect((await screen.findByTestId('compare')).textContent).toBe('Comparison of 1 and 2');
});

test('the_chosen_comparison_is_dropped_when_another_revision_is_shown', async () => {
  const view = show(second, { tab: 'compare' });
  fireEvent.change(screen.getByLabelText('Compare with'), { target: { value: '3' } });
  await screen.findByTestId('compare');
  view.again({ row: third });
  expect(screen.queryByTestId('compare')).toBeNull();
  expect((screen.getByLabelText('Compare with') as HTMLSelectElement).value).toBe('');
});

test('a_project_with_no_other_revision_says_there_is_nothing_to_compare', async () => {
  show(other, { tab: 'compare' });
  expect(screen.getByText('This project has no other revision to compare with.')).toBeTruthy();
});

test('the_chat_stays_mounted_when_the_tab_changes', async () => {
  const view = show(first, { tab: 'chat' });
  fireEvent.change(screen.getByLabelText('Your question'), { target: { value: 'Why?' } });
  view.again({ tab: 'report' });
  expect(screen.queryByRole('tabpanel', { name: 'Chat' })).toBeNull();
  view.again({ tab: 'chat' });
  expect((screen.getByLabelText('Your question') as HTMLInputElement).value).toBe('Why?');
});

test('the_chat_of_the_revision_shown_gets_its_index_state', async () => {
  state.indexes = [{ revision_id: 1, state: 'ready', error: null }];
  show(first, { tab: 'chat' });
  expect(await screen.findByText(/index ready/)).toBeTruthy();
  expect(screen.getByText(/^Chat of revision 1,/)).toBeTruthy();
});

test('an_index_state_that_could_not_be_read_is_not_taken_for_no_text', async () => {
  state.indexFails = true;
  show(first, { tab: 'chat' });
  await waitFor(() => expect(state.indexReads).toBe(1));
  expect(screen.getByText('Chat of revision 1, index unknown', { exact: false })).toBeTruthy();
  expect(screen.queryByRole('alert')).toBeNull();
});

test('the_chat_is_a_new_one_for_another_revision', async () => {
  const view = show(first, { tab: 'chat' });
  fireEvent.change(screen.getByLabelText('Your question'), { target: { value: 'Why?' } });
  view.again({ row: second });
  expect((screen.getByLabelText('Your question') as HTMLInputElement).value).toBe('');
  expect(screen.getByText(/^Chat of revision 2,/)).toBeTruthy();
});

test('arrow_keys_move_between_tabs_and_focus_follows', async () => {
  const view = show(first);
  const report = screen.getByRole('tab', { name: 'Report' });
  report.focus();
  fireEvent.keyDown(report, { key: 'ArrowRight' });
  expect(handlers.onTab).toHaveBeenLastCalledWith('compare');
  view.again({ tab: 'compare' });
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: 'Compare' })),
  );
  fireEvent.keyDown(screen.getByRole('tab', { name: 'Compare' }), { key: 'ArrowRight' });
  expect(handlers.onTab).toHaveBeenLastCalledWith('chat');
  // The tabs wrap around.
  view.again({ tab: 'chat' });
  fireEvent.keyDown(screen.getByRole('tab', { name: 'Chat' }), { key: 'ArrowRight' });
  expect(handlers.onTab).toHaveBeenLastCalledWith('report');
  fireEvent.keyDown(screen.getByRole('tab', { name: 'Chat' }), { key: 'ArrowLeft' });
  expect(handlers.onTab).toHaveBeenLastCalledWith('compare');
  fireEvent.keyDown(screen.getByRole('tab', { name: 'Chat' }), { key: 'Home' });
  expect(handlers.onTab).toHaveBeenLastCalledWith('report');
  fireEvent.keyDown(screen.getByRole('tab', { name: 'Report' }), { key: 'End' });
  expect(handlers.onTab).toHaveBeenLastCalledWith('chat');
});

test('only_the_chosen_tab_is_in_the_tab_order', () => {
  show(first, { tab: 'compare' });
  expect(screen.getByRole('tab', { name: 'Compare' }).getAttribute('tabindex')).toBe('0');
  expect(screen.getByRole('tab', { name: 'Report' }).getAttribute('tabindex')).toBe('-1');
  expect(screen.getByRole('tab', { name: 'Chat' }).getAttribute('tabindex')).toBe('-1');
});

// ---- the index state of the revision shown (moved from the project page) ----

test('the_status_follows_the_event', async () => {
  state.indexes = [{ revision_id: 1, state: 'pending', error: null }];
  show(first);
  await screen.findByText('Indexing…');
  emit(1, 'indexing');
  expect(screen.getByText('Indexing…')).toBeTruthy();
  emit(1, 'ready');
  expect(screen.getByText('Ready for chat')).toBeTruthy();
  expect(screen.queryByText('Indexing…')).toBeNull();
});

test('an_event_for_another_revision_does_not_change_this_one', async () => {
  state.indexes = [
    { revision_id: 1, state: 'ready', error: null },
    { revision_id: 2, state: 'pending', error: null },
  ];
  show(first);
  await screen.findByText('Ready for chat');
  emit(2, 'failed', 'The model failed.');
  expect(screen.getByText('Ready for chat')).toBeTruthy();
  expect(screen.queryByText('Indexing failed')).toBeNull();
});

test('a_failed_index_offers_retry', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  show(first);
  fireEvent.click(await screen.findByRole('button', { name: /^Retry/ }));
  await waitFor(() => expect(state.retried).toEqual([1]));
  emit(1, 'pending');
  expect(screen.queryByRole('button', { name: /^Retry/ })).toBeNull();
  expect(screen.getByText('Indexing…')).toBeTruthy();
});

test('a_retry_that_cannot_start_is_shown', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  state.retryFails = true;
  show(first);
  fireEvent.click(await screen.findByRole('button', { name: /^Retry/ }));
  expect((await screen.findByRole('alert')).textContent).toContain('No text is held.');
  expect(screen.getByRole('button', { name: /^Retry/ })).toBeTruthy();
});

test('retry_shows_indexing_at_once_and_goes_back_when_refused', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  state.retryFails = true;
  let release = () => {};
  state.retryGate = new Promise<void>((resolve) => {
    release = resolve;
  });
  show(first);
  fireEvent.click(await screen.findByRole('button', { name: /^Retry/ }));
  expect(screen.queryByRole('button', { name: /^Retry/ })).toBeNull();
  expect(screen.getByText('Indexing…')).toBeTruthy();
  await act(async () => {
    release();
    await Promise.resolve();
  });
  expect(await screen.findByRole('button', { name: /^Retry/ })).toBeTruthy();
  expect(screen.getByRole('alert').textContent).toContain('No text is held.');
  expect(state.retried).toEqual([1]);
});

test('an_event_that_arrives_during_a_reload_is_not_overwritten', async () => {
  state.indexes = [{ revision_id: 1, state: 'indexing', error: null }];
  show(first);
  await screen.findByText('Indexing…');
  let release = () => {};
  state.indexGate = new Promise<void>((resolve) => {
    release = resolve;
  });
  // A revision this list does not hold is announced, so the list is read again, slowly.
  emit(9, 'pending');
  // The worker finishes this revision while that read is out; the read itself saw `indexing`.
  emit(1, 'ready');
  expect(screen.getByText('Ready for chat')).toBeTruthy();
  await act(async () => {
    release();
    await Promise.resolve();
  });
  await waitFor(() => expect(state.indexReads).toBeGreaterThan(1));
  expect(screen.getByText('Ready for chat')).toBeTruthy();
  expect(screen.queryByText('Indexing…')).toBeNull();
});

test('a_revision_that_was_just_saved_is_read_again_when_its_first_event_arrives', async () => {
  show(first);
  await waitFor(() => expect(state.indexReads).toBe(1));
  state.indexes = [{ revision_id: 1, state: 'pending', error: null }];
  emit(1, 'pending');
  await screen.findByText('Indexing…');
  expect(state.indexReads).toBeGreaterThan(1);
});

test('a_failed_index_read_does_not_hide_the_revision', async () => {
  state.indexFails = true;
  show(first);
  expect(await screen.findByText('Evaluation results')).toBeTruthy();
  expect(screen.queryByRole('alert')).toBeNull();
  expect(screen.queryByText(/Indexing|Ready for chat/)).toBeNull();
});

const ADD = /^Add text from the file…/;

test('the_action_appears_only_for_a_revision_without_text', async () => {
  state.indexes = [
    { revision_id: 1, state: 'ready', error: null },
    { revision_id: 2, state: 'none', error: null },
  ];
  const view = show(first);
  await screen.findByText('Ready for chat');
  expect(screen.queryByRole('button', { name: ADD })).toBeNull();
  view.unmount();
  show(second);
  expect(await screen.findByRole('button', { name: ADD })).toBeTruthy();
});

test('choosing_the_file_sends_it_and_shows_indexing_at_once', async () => {
  state.indexes = [{ revision_id: 2, state: 'none', error: null }];
  state.picked = 'C:\\Docs\\thesis.docx';
  show(second);
  fireEvent.click(await screen.findByRole('button', { name: ADD }));
  await waitFor(() => expect(state.added).toEqual([[2, 'C:\\Docs\\thesis.docx']]));
  await screen.findByText('Indexing…');
  expect(screen.queryByRole('button', { name: ADD })).toBeNull();
});

test('a_cancelled_picker_changes_nothing', async () => {
  show(second);
  fireEvent.click(await screen.findByRole('button', { name: ADD }));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(state.added).toEqual([]);
  expect(screen.queryByRole('alert')).toBeNull();
  expect(screen.getByRole('button', { name: ADD })).toBeTruthy();
});

test('a_refused_file_shows_the_reason_and_the_action_comes_back', async () => {
  state.picked = 'C:\\Docs\\other.docx';
  state.addError = 'This file is not the one this revision was made from.';
  show(second);
  fireEvent.click(await screen.findByRole('button', { name: ADD }));
  expect((await screen.findByRole('alert')).textContent).toContain('not the one');
  expect(screen.getByRole('button', { name: ADD })).toBeTruthy();
  expect(screen.queryByText('Indexing…')).toBeNull();
});

test('a_refusal_keeps_what_happened_while_the_picker_was_open', async () => {
  state.indexes = [{ revision_id: 2, state: 'none', error: null }];
  state.picked = 'C:\\Docs\\other.docx';
  state.addError = 'This file is not the one this revision was made from.';
  let close = () => {};
  state.pickGate = new Promise<void>((resolve) => {
    close = resolve;
  });
  show(second);
  fireEvent.click(await screen.findByRole('button', { name: ADD }));
  emit(2, 'failed', 'The model failed.');
  await act(async () => {
    close();
    await Promise.resolve();
  });
  expect((await screen.findByRole('alert')).textContent).toContain('not the one');
  expect(screen.getByText('Indexing failed')).toBeTruthy();
});

test('each_button_names_its_revision', async () => {
  state.indexes = [{ revision_id: 2, state: 'none', error: null }];
  show(second);
  expect(
    await screen.findByRole('button', { name: 'Add text from the file… (Revision #2)' }),
  ).toBeTruthy();
});

test('leaving_the_page_stops_listening', async () => {
  show(first);
  await waitFor(() => expect(state.listener).not.toBeNull());
  cleanup();
  await waitFor(() => expect(state.unlistened).toBe(1));
});

test('another_revision_of_another_project_reads_that_projects_index_states', async () => {
  const view = show(first);
  await waitFor(() => expect(state.indexReads).toBe(1));
  state.indexes = [{ revision_id: 4, state: 'ready', error: null }];
  view.again({ row: other });
  expect(await screen.findByText('Ready for chat')).toBeTruthy();
});

test('revisions_with_the_same_name_can_be_told_apart_in_the_picker', () => {
  const a = make(11, 7, '2026-05-01T10:00:00Z', 'draft');
  const b = make(12, 7, '2026-05-09T10:00:00Z', 'draft');
  show(first, { tab: 'compare', siblings: [first, a, b] });
  const picker = screen.getByLabelText('Compare with') as HTMLSelectElement;
  const names = Array.from(picker.options).map((o) => o.text);
  expect(names).toEqual(['Choose a revision', 'draft · 2026-05-01', 'draft · 2026-05-09']);
});
