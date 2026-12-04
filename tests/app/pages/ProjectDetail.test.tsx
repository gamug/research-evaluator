import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ProjectDetail from '../../../src/pages/ProjectDetail';

const state = vi.hoisted(() => ({
  points: [] as unknown[],
  fail: false,
  requested: [] as number[],
  compared: [] as number[][],
  deleted: [] as number[],
  indexes: [] as { revision_id: number; state: string; error: string | null }[],
  retried: [] as number[],
  retryFails: false,
  listener: null as
    null | ((event: { revision_id: number; state: string; error: string | null }) => void),
  unlistened: 0,
  timelineReads: 0,
  indexFails: false,
  picked: null as string | null,
  pickGate: null as null | Promise<void>,
  added: [] as [number, string][],
  addError: null as string | null,
  indexGate: null as null | Promise<void>,
  retryGate: null as null | Promise<void>,
}));

vi.mock('../../../src/services/projects', () => ({
  listProjects: () =>
    state.fail
      ? Promise.reject(new Error('The projects could not be loaded.'))
      : Promise.resolve([
          {
            id: 7,
            name: 'Thesis',
            created_at: '2026-01-01T00:00:00Z',
            revision_count: 2,
            last_revision_at: null,
            latest_overall: null,
          },
        ]),
  projectTimeline: () => {
    state.timelineReads += 1;
    return Promise.resolve(state.points);
  },
  listIndexStates: () => {
    // The answer is what was true when the read began, however late it is delivered.
    if (state.indexFails) return Promise.reject(new Error('The index state could not be loaded.'));
    const snapshot = state.indexes;
    return state.indexGate ? state.indexGate.then(() => snapshot) : Promise.resolve(snapshot);
  },
  indexRevisionFromFile: (id: number, path: string) => {
    state.added.push([id, path]);
    return state.addError ? Promise.reject(new Error(state.addError)) : Promise.resolve();
  },
  retryIndex: (id: number) => {
    state.retried.push(id);
    const outcome = state.retryFails
      ? Promise.reject(new Error('No text is held.'))
      : Promise.resolve();
    return state.retryGate ? state.retryGate.then(() => outcome) : outcome;
  },
  onIndexState: (callback: typeof state.listener) => {
    state.listener = callback;
    return Promise.resolve(() => {
      state.unlistened += 1;
    });
  },
  deleteRevision: (id: number) => {
    state.deleted.push(id);
    state.points = (state.points as { revision_id: number }[]).filter((p) => p.revision_id !== id);
    return Promise.resolve();
  },
  compareRevisions: (a: number, b: number) => {
    state.compared.push([a, b]);
    return new Promise(() => {});
  },
  getRevision: (id: number) => {
    state.requested.push(id);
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
}));

vi.mock('../../../src/components/RevisionChat', () => ({
  default: ({ revisionId, index }: { revisionId: number; index: { state: string } | null }) => (
    <div data-testid="chat">
      Chat of revision {revisionId}, index {index ? index.state : 'unknown'}
    </div>
  ),
}));

vi.mock('../../../src/services/dialogs', () => ({
  pickDocument: () =>
    state.pickGate ? state.pickGate.then(() => state.picked) : Promise.resolve(state.picked),
}));

beforeEach(() => {
  state.picked = null;
  state.pickGate = null;
  state.added = [];
  state.addError = null;
  state.fail = false;
  state.requested = [];
  state.compared = [];
  state.deleted = [];
  state.indexes = [];
  state.retried = [];
  state.retryFails = false;
  state.listener = null;
  state.unlistened = 0;
  state.timelineReads = 0;
  state.indexFails = false;
  state.indexGate = null;
  state.retryGate = null;
  state.points = [
    {
      revision_id: 1,
      created_at: '2026-01-10T10:00:00Z',
      label: 'first draft',
      file_name: 'thesis.docx',
      overall: 3.25,
    },
    {
      revision_id: 2,
      created_at: '2026-02-10T10:00:00Z',
      label: null,
      file_name: null,
      overall: null,
    },
  ];
});
afterEach(cleanup);

test('opening_a_project_shows_its_revisions', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  expect(await screen.findByRole('heading', { name: 'Thesis' })).toBeTruthy();
  const items = screen.getAllByRole('listitem');
  expect(items).toHaveLength(2);
  expect(items[0]?.textContent).toContain('first draft');
  expect(items[0]?.textContent).toContain('2026-01-10 · thesis.docx');
  expect(items[0]?.textContent).toContain('3.3 / 5');
  expect(items[1]?.textContent).toContain('Revision #2');
  expect(items[1]?.textContent).toContain('no score');
});

test('a_project_without_revisions_says_so', async () => {
  state.points = [];
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  expect(await screen.findByText('No revisions yet.')).toBeTruthy();
});

test('new_revision_and_back_call_their_handlers', async () => {
  const onBack = vi.fn();
  const onNew = vi.fn();
  render(<ProjectDetail projectId={7} onBack={onBack} onNewRevision={onNew} />);
  fireEvent.click(await screen.findByRole('button', { name: 'New revision' }));
  expect(onNew).toHaveBeenCalledWith(7);
  fireEvent.click(screen.getByRole('button', { name: 'Back to projects' }));
  expect(onBack).toHaveBeenCalled();
});

test('a_load_failure_is_shown', async () => {
  state.fail = true;
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  expect((await screen.findByRole('alert')).textContent).toContain('could not be loaded');
});

test('an_unknown_project_is_reported', async () => {
  render(<ProjectDetail projectId={99} onBack={() => {}} onNewRevision={() => {}} />);
  expect(await screen.findByText('This project does not exist.')).toBeTruthy();
});

test('selecting_a_point_shows_its_evaluation', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  fireEvent.click(await screen.findByRole('button', { name: /^first draft,/ }));
  expect(await screen.findByText('Evaluation results')).toBeTruthy();
  expect(state.requested).toEqual([1]);
  // Choosing it again clears the evaluation.
  fireEvent.click(screen.getByRole('button', { name: /^first draft,/ }));
  expect(screen.queryByText('Evaluation results')).toBeNull();
});

test('selecting_two_points_enables_compare', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  const compare = await screen.findByRole('button', { name: 'Compare' });
  expect((compare as HTMLButtonElement).disabled).toBe(true);
  fireEvent.click(screen.getByRole('button', { name: /^first draft,/ }));
  expect((compare as HTMLButtonElement).disabled).toBe(true);
  fireEvent.click(screen.getByRole('button', { name: /^Revision #2,/ }));
  expect((compare as HTMLButtonElement).disabled).toBe(false);
  // Two chosen revisions show no single evaluation.
  expect(screen.queryByText('Evaluation results')).toBeNull();
});

test('compare_opens_the_view_with_the_older_revision_first', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  // Chosen newest first on purpose.
  fireEvent.click(await screen.findByRole('button', { name: /^Revision #2,/ }));
  fireEvent.click(screen.getByRole('button', { name: /^first draft,/ }));
  fireEvent.click(screen.getByRole('button', { name: 'Compare' }));
  expect(await screen.findByRole('heading', { name: 'Comparison' })).toBeTruthy();
  expect(state.compared).toEqual([[1, 2]]);
  fireEvent.click(screen.getByRole('button', { name: 'Close comparison' }));
  expect(screen.queryByRole('heading', { name: 'Comparison' })).toBeNull();
});

test('delete_asks_for_confirmation_with_the_date', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  expect(screen.queryByRole('button', { name: 'Delete revision' })).toBeNull();
  fireEvent.click(await screen.findByRole('button', { name: /^first draft,/ }));
  fireEvent.click(await screen.findByRole('button', { name: 'Delete revision' }));
  const dialog = screen.getByRole('alertdialog');
  expect(dialog.textContent).toContain('first draft');
  expect(dialog.textContent).toContain('2026-01-10');
  expect(state.deleted).toEqual([]);
});

test('confirming_removes_the_point', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  fireEvent.click(await screen.findByRole('button', { name: /^first draft,/ }));
  fireEvent.click(await screen.findByRole('button', { name: 'Delete revision' }));
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(screen.queryByRole('button', { name: /^first draft,/ })).toBeNull());
  expect(state.deleted).toEqual([1]);
  expect(screen.getByRole('button', { name: /^Revision #2,/ })).toBeTruthy();
  expect(screen.queryByRole('alertdialog')).toBeNull();
});

test('cancelling_changes_nothing', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  fireEvent.click(await screen.findByRole('button', { name: /^first draft,/ }));
  fireEvent.click(await screen.findByRole('button', { name: 'Delete revision' }));
  fireEvent.click(screen.getByRole('button', { name: 'Keep it' }));
  expect(state.deleted).toEqual([]);
  expect(screen.getByRole('button', { name: /^first draft,/ })).toBeTruthy();
  expect(screen.queryByRole('alertdialog')).toBeNull();
});

const open = async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await screen.findByRole('heading', { name: 'Thesis' });
  await waitFor(() => expect(state.listener).not.toBeNull());
};
const emit = (revision_id: number, stateName: string, error: string | null = null) =>
  act(() => state.listener?.({ revision_id, state: stateName, error }));
const row = (index: number) => screen.getAllByRole('listitem')[index]!;

test('the_status_follows_the_event', async () => {
  state.indexes = [{ revision_id: 1, state: 'pending', error: null }];
  await open();
  await waitFor(() => expect(row(0).textContent).toContain('Indexing…'));
  emit(1, 'indexing');
  expect(row(0).textContent).toContain('Indexing…');
  emit(1, 'ready');
  expect(row(0).textContent).toContain('Ready for chat');
  expect(row(0).textContent).not.toContain('Indexing…');
  // The other revision has no index and shows nothing.
  expect(row(1).textContent).not.toMatch(/Indexing|Ready for chat/);
});

test('a_failed_index_offers_retry', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  await open();
  const retry = await screen.findByRole('button', { name: /^Retry/ });
  fireEvent.click(retry);
  await waitFor(() => expect(state.retried).toEqual([1]));
  // The worker answers with the new state through the event.
  emit(1, 'pending');
  expect(screen.queryByRole('button', { name: /^Retry/ })).toBeNull();
  expect(row(0).textContent).toContain('Indexing…');
});

test('a_retry_that_cannot_start_is_shown', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  state.retryFails = true;
  await open();
  fireEvent.click(await screen.findByRole('button', { name: /^Retry/ }));
  expect((await screen.findByRole('alert')).textContent).toContain('No text is held.');
  // Still failed, still retryable.
  expect(screen.getByRole('button', { name: /^Retry/ })).toBeTruthy();
});

test('nothing_else_is_disabled_while_indexing', async () => {
  state.indexes = [
    { revision_id: 1, state: 'indexing', error: null },
    { revision_id: 2, state: 'pending', error: null },
  ];
  await open();
  await waitFor(() => expect(row(0).textContent).toContain('Indexing…'));
  expect((screen.getByRole('button', { name: 'New revision' }) as HTMLButtonElement).disabled).toBe(
    false,
  );
  fireEvent.click(screen.getByRole('button', { name: /^first draft,/ }));
  fireEvent.click(screen.getByRole('button', { name: /^Revision #2,/ }));
  expect((screen.getByRole('button', { name: 'Compare' }) as HTMLButtonElement).disabled).toBe(
    false,
  );
  fireEvent.click(screen.getByRole('button', { name: /^Revision #2,/ }));
  expect(
    (screen.getByRole('button', { name: 'Delete revision' }) as HTMLButtonElement).disabled,
  ).toBe(false);
});

test('an_event_for_a_revision_not_in_the_list_reads_the_list_again', async () => {
  await open();
  const before = state.timelineReads;
  state.points = [
    ...(state.points as object[]),
    {
      revision_id: 3,
      created_at: '2026-03-10T10:00:00Z',
      label: 'third',
      file_name: null,
      overall: 4,
    },
  ];
  state.indexes = [{ revision_id: 3, state: 'pending', error: null }];
  emit(3, 'pending');
  await screen.findByRole('button', { name: /^third,/ });
  expect(state.timelineReads).toBeGreaterThan(before);
  await waitFor(() => expect(row(2).textContent).toContain('Indexing…'));
});

test('leaving_the_page_stops_listening', async () => {
  await open();
  cleanup();
  await waitFor(() => expect(state.unlistened).toBe(1));
});

test('an_event_that_arrives_during_a_reload_is_not_overwritten', async () => {
  state.indexes = [{ revision_id: 1, state: 'indexing', error: null }];
  await open();
  await waitFor(() => expect(row(0).textContent).toContain('Indexing…'));
  // A reload starts (an unknown revision was announced) and its read is slow.
  let release = () => {};
  state.indexGate = new Promise<void>((resolve) => {
    release = resolve;
  });
  emit(9, 'pending');
  // The worker finishes revision 1 while that read is still out; the read itself saw `indexing`.
  emit(1, 'ready');
  expect(row(0).textContent).toContain('Ready for chat');
  await act(async () => {
    release();
    await Promise.resolve();
  });
  await waitFor(() => expect(state.timelineReads).toBeGreaterThan(1));
  expect(row(0).textContent).toContain('Ready for chat');
  expect(row(0).textContent).not.toContain('Indexing…');
});

test('retry_shows_indexing_at_once_and_goes_back_when_refused', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  state.retryFails = true;
  let release = () => {};
  state.retryGate = new Promise<void>((resolve) => {
    release = resolve;
  });
  await open();
  fireEvent.click(await screen.findByRole('button', { name: /^Retry/ }));
  // Before the call answers: no second click is possible.
  expect(screen.queryByRole('button', { name: /^Retry/ })).toBeNull();
  expect(row(0).textContent).toContain('Indexing…');
  await act(async () => {
    release();
    await Promise.resolve();
  });
  // Refused: the failure and its button are back, with the reason.
  expect(await screen.findByRole('button', { name: /^Retry/ })).toBeTruthy();
  expect(screen.getByRole('alert').textContent).toContain('No text is held.');
  expect(state.retried).toEqual([1]);
});

test('a_failed_index_read_does_not_hide_the_project', async () => {
  state.indexFails = true;
  await open();
  expect(screen.getAllByRole('listitem')).toHaveLength(2);
  expect(screen.queryByRole('alert')).toBeNull();
  expect(row(0).textContent).not.toMatch(/Indexing|Ready for chat/);
});

const ADD = /^Add text from the file…/;

test('the_action_appears_only_for_a_revision_without_text', async () => {
  state.indexes = [
    { revision_id: 1, state: 'ready', error: null },
    { revision_id: 2, state: 'none', error: null },
  ];
  await open();
  await waitFor(() => expect(row(0).textContent).toContain('Ready for chat'));
  expect(row(0).textContent).not.toContain('Add text from the file…');
  expect(row(1).textContent).toContain('Add text from the file…');
  // A revision with no index row at all (listed by neither read) also offers it.
  cleanup();
  state.indexes = [];
  await open();
  expect(screen.getAllByRole('button', { name: ADD })).toHaveLength(2);
});

test('choosing_the_file_sends_it_and_shows_indexing_at_once', async () => {
  state.indexes = [{ revision_id: 2, state: 'none', error: null }];
  state.picked = 'C:\\Docs\\thesis.docx';
  await open();
  fireEvent.click(within(row(1)).getByRole('button', { name: ADD }));
  await waitFor(() => expect(state.added).toEqual([[2, 'C:\\Docs\\thesis.docx']]));
  await waitFor(() => expect(row(1).textContent).toContain('Indexing…'));
  expect(within(row(1)).queryByRole('button', { name: ADD })).toBeNull();
});

test('a_cancelled_picker_changes_nothing', async () => {
  state.picked = null;
  await open();
  fireEvent.click(within(row(1)).getByRole('button', { name: ADD }));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(state.added).toEqual([]);
  expect(screen.queryByRole('alert')).toBeNull();
  expect(within(row(1)).getByRole('button', { name: ADD })).toBeTruthy();
});

test('a_refused_file_shows_the_reason', async () => {
  state.picked = 'C:\\Docs\\other.docx';
  state.addError = 'This file is not the one this revision was made from.';
  await open();
  fireEvent.click(within(row(1)).getByRole('button', { name: ADD }));
  expect((await screen.findByRole('alert')).textContent).toContain(
    'This file is not the one this revision was made from.',
  );
  // Back to where it was, so another file can be tried.
  expect(within(row(1)).getByRole('button', { name: ADD })).toBeTruthy();
  expect(row(1).textContent).not.toContain('Indexing…');
});

test('each_button_names_its_revision', async () => {
  state.indexes = [
    { revision_id: 1, state: 'failed', error: 'The model failed.' },
    { revision_id: 2, state: 'none', error: null },
  ];
  await open();
  await screen.findByRole('button', { name: 'Retry (first draft)' });
  expect(
    screen.getByRole('button', { name: 'Add text from the file… (first draft)' }),
  ).toBeTruthy();
  expect(
    screen.getByRole('button', { name: 'Add text from the file… (Revision #2)' }),
  ).toBeTruthy();
});

test('a_refusal_keeps_what_happened_while_the_picker_was_open', async () => {
  state.indexes = [{ revision_id: 2, state: 'none', error: null }];
  state.picked = 'C:\\Docs\\other.docx';
  state.addError = 'This file is not the one this revision was made from.';
  let close = () => {};
  state.pickGate = new Promise<void>((resolve) => {
    close = resolve;
  });
  await open();
  fireEvent.click(within(row(1)).getByRole('button', { name: ADD }));
  // While the picker is open the worker reports a failure for this revision.
  emit(2, 'failed', 'The model failed.');
  await act(async () => {
    close();
    await Promise.resolve();
  });
  expect((await screen.findByRole('alert')).textContent).toContain('not the one');
  expect(row(1).textContent).toContain('Indexing failed');
});

const choose = async (name: RegExp) => fireEvent.click(await screen.findByRole('button', { name }));

test('one_revision_shows_the_evaluation_and_chat_tabs_starting_on_the_evaluation', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  expect(screen.queryByRole('tablist')).toBeNull();
  await choose(/^first draft,/);
  const tabs = await screen.findAllByRole('tab');
  expect(tabs.map((t) => t.textContent)).toEqual(['Evaluation', 'Chat']);
  expect(tabs[0]?.getAttribute('aria-selected')).toBe('true');
  expect(tabs[1]?.getAttribute('aria-selected')).toBe('false');
  expect(await screen.findByText('Evaluation results')).toBeTruthy();
  // The chat panel is kept, but it is hidden until its tab is chosen.
  expect(screen.queryByRole('tabpanel', { name: 'Chat' })).toBeNull();
  expect(screen.getByRole('tabpanel', { name: 'Evaluation' })).toBeTruthy();
});

test('the_chat_tab_shows_the_chat_of_that_revision_and_the_evaluation_comes_back', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await choose(/^first draft,/);
  await screen.findByText('Evaluation results');
  fireEvent.click(screen.getByRole('tab', { name: 'Chat' }));
  expect(
    within(screen.getByRole('tabpanel', { name: 'Chat' })).getByText(/^Chat of revision 1,/),
  ).toBeTruthy();
  expect(screen.getByRole('tab', { name: 'Chat' }).getAttribute('aria-selected')).toBe('true');
  expect(screen.queryByRole('tabpanel', { name: 'Evaluation' })).toBeNull();
  fireEvent.click(screen.getByRole('tab', { name: 'Evaluation' }));
  expect(await screen.findByText('Evaluation results')).toBeTruthy();
});

test('arrow_keys_move_between_the_tabs', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await choose(/^first draft,/);
  const evaluation = await screen.findByRole('tab', { name: 'Evaluation' });
  fireEvent.keyDown(evaluation, { key: 'ArrowRight' });
  expect(screen.getByRole('tab', { name: 'Chat' }).getAttribute('aria-selected')).toBe('true');
  fireEvent.keyDown(screen.getByRole('tab', { name: 'Chat' }), { key: 'ArrowLeft' });
  expect(screen.getByRole('tab', { name: 'Evaluation' }).getAttribute('aria-selected')).toBe(
    'true',
  );
});

test('two_revisions_show_no_tabs_and_another_revision_starts_on_the_evaluation', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await choose(/^first draft,/);
  fireEvent.click(await screen.findByRole('tab', { name: 'Chat' }));
  fireEvent.click(screen.getByRole('button', { name: /^Revision #2,/ }));
  expect(screen.queryByRole('tablist')).toBeNull();
  // Back to one revision: its evaluation first, not the chat of the one before.
  fireEvent.click(screen.getByRole('button', { name: /^first draft,/ }));
  expect(await screen.findByRole('tab', { name: 'Evaluation' })).toBeTruthy();
  expect(screen.getByRole('tab', { name: 'Evaluation' }).getAttribute('aria-selected')).toBe(
    'true',
  );
  expect(screen.queryByRole('tabpanel', { name: 'Chat' })).toBeNull();
});

test('the_chat_tab_belongs_to_the_revision_chosen', async () => {
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await choose(/^Revision #2,/);
  fireEvent.click(await screen.findByRole('tab', { name: 'Chat' }));
  expect(screen.getByText(/^Chat of revision 2,/)).toBeTruthy();
});

test('an_index_state_that_could_not_be_read_is_not_taken_for_no_text', async () => {
  state.indexFails = true;
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await choose(/^first draft,/);
  fireEvent.click(await screen.findByRole('tab', { name: 'Chat' }));
  expect(screen.getByText('Chat of revision 1, index unknown', { exact: false })).toBeTruthy();
});

test('a_read_index_state_reaches_the_chat', async () => {
  state.indexes = [{ revision_id: 1, state: 'ready', error: null }];
  render(<ProjectDetail projectId={7} onBack={() => {}} onNewRevision={() => {}} />);
  await choose(/^first draft,/);
  fireEvent.click(await screen.findByRole('tab', { name: 'Chat' }));
  expect(await screen.findByText(/index ready/)).toBeTruthy();
});
