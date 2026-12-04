import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ProjectOverview from '../../../src/components/ProjectOverview';
import type { ProjectSummary, RevisionRow } from '../../../src/services/projects';

const state = vi.hoisted(() => ({
  indexes: [] as { revision_id: number; state: string; error: string | null }[],
  listener: null as
    null | ((event: { revision_id: number; state: string; error: string | null }) => void),
  retried: [] as number[],
}));

vi.mock('../../../src/services/projects', () => ({
  listIndexStates: () => Promise.resolve(state.indexes),
  onIndexState: (callback: typeof state.listener) => {
    state.listener = callback;
    return Promise.resolve(() => {});
  },
  retryIndex: (id: number) => {
    state.retried.push(id);
    return Promise.resolve();
  },
  indexRevisionFromFile: () => Promise.resolve(),
  renameProject: () => Promise.resolve(),
  cloneProject: () => Promise.resolve(100),
  deleteProject: () => Promise.resolve(),
}));

vi.mock('../../../src/services/dialogs', () => ({ pickDocument: () => Promise.resolve(null) }));

const project: ProjectSummary = {
  id: 7,
  name: 'Thesis',
  created_at: '2026-01-01T00:00:00Z',
  revision_count: 2,
  last_revision_at: null,
  latest_overall: null,
};

const row = (
  id: number,
  projectId: number | null,
  createdAt: string,
  label: string | null,
  overall: number | null = 3.25,
): RevisionRow => ({
  revision_id: id,
  project_id: projectId,
  created_at: createdAt,
  label,
  file_name: id === 1 ? 'thesis.docx' : null,
  overall,
});

// The list the sidebar holds is newest first.
const rows = [
  row(5, null, '2026-04-01T10:00:00Z', 'loose'),
  row(4, 8, '2026-03-20T10:00:00Z', 'in paper'),
  row(2, 7, '2026-02-10T10:00:00Z', null, null),
  row(1, 7, '2026-01-10T10:00:00Z', 'first draft'),
];

const handlers = {
  onOpenRevision: vi.fn(),
  onNewEvaluation: vi.fn(),
  onChanged: vi.fn(),
  onDeleted: vi.fn(),
  onCloned: vi.fn(),
};

const show = (list: RevisionRow[] = rows) =>
  render(<ProjectOverview project={project} rows={list} {...handlers} />);

beforeEach(() => {
  state.indexes = [];
  state.listener = null;
  state.retried = [];
  for (const mock of Object.values(handlers)) mock.mockReset();
});
afterEach(cleanup);

test('the_overview_lists_the_revisions_and_opening_one_calls_onOpenRevision', () => {
  show();
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Thesis');
  const list = screen.getByRole('list', { name: 'Revisions' });
  const names = within(list)
    .getAllByRole('listitem')
    .map((li) => li.textContent);
  expect(names).toHaveLength(2);
  fireEvent.click(within(list).getByRole('button', { name: 'first draft' }));
  expect(handlers.onOpenRevision).toHaveBeenCalledWith(1);
  fireEvent.click(within(list).getByRole('button', { name: 'Revision #2' }));
  expect(handlers.onOpenRevision).toHaveBeenLastCalledWith(2);
});

test('the_list_shows_the_newest_first_with_date_file_and_score', () => {
  show();
  const items = within(screen.getByRole('list', { name: 'Revisions' })).getAllByRole('listitem');
  expect(items[0]!.textContent).toContain('Revision #2');
  expect(items[0]!.textContent).toContain('2026-02-10');
  expect(items[0]!.textContent).toContain('no score');
  expect(items[1]!.textContent).toContain('first draft');
  expect(items[1]!.textContent).toContain('thesis.docx');
  expect(items[1]!.textContent).toContain('3.3 / 5');
});

test('revisions_of_other_projects_and_unfiled_ones_are_not_listed', () => {
  show();
  expect(screen.queryByText('in paper')).toBeNull();
  expect(screen.queryByText('loose')).toBeNull();
});

test('a_point_of_the_timeline_opens_that_revision', () => {
  show();
  fireEvent.click(screen.getByRole('button', { name: /^first draft, 2026-01-10/ }));
  expect(handlers.onOpenRevision).toHaveBeenCalledWith(1);
});

test('an_empty_project_says_no_revisions_yet_and_still_offers_new_revision', () => {
  show([]);
  expect(screen.getByText('No revisions yet.')).toBeTruthy();
  expect(screen.queryByRole('group', { name: 'Revision timeline' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'New revision' }));
  expect(handlers.onNewEvaluation).toHaveBeenCalledWith(7);
});

test('new_revision_calls_onNewEvaluation_with_the_project_id', () => {
  show();
  fireEvent.click(screen.getByRole('button', { name: 'New revision' }));
  expect(handlers.onNewEvaluation).toHaveBeenCalledTimes(1);
  expect(handlers.onNewEvaluation).toHaveBeenCalledWith(7);
});

test('each_row_shows_the_index_status_and_follows_the_worker', async () => {
  state.indexes = [{ revision_id: 1, state: 'pending', error: null }];
  show();
  const item = () =>
    within(screen.getByRole('list', { name: 'Revisions' })).getAllByRole('listitem')[1]!;
  await waitFor(() => expect(item().textContent).toContain('Indexing…'));
  act(() => state.listener?.({ revision_id: 1, state: 'ready', error: null }));
  expect(item().textContent).toContain('Ready for chat');
});

test('a_failed_index_offers_a_retry_that_names_its_revision', async () => {
  state.indexes = [{ revision_id: 1, state: 'failed', error: 'The model failed.' }];
  show();
  fireEvent.click(await screen.findByRole('button', { name: 'Retry (first draft)' }));
  await waitFor(() => expect(state.retried).toEqual([1]));
});

test('the_project_actions_are_in_the_header_and_report_through_the_handlers', async () => {
  show();
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));
  await waitFor(() => expect(handlers.onChanged).toHaveBeenCalledTimes(1));
});

test('the_header_says_how_many_revisions_and_when_the_last_one_was_made', () => {
  show();
  expect(screen.getByText(/2 revisions · last 2026-02-10/)).toBeTruthy();
});
