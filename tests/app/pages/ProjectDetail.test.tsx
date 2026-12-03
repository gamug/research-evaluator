import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ProjectDetail from '../../../src/pages/ProjectDetail';

const state = vi.hoisted(() => ({
  points: [] as unknown[],
  fail: false,
  requested: [] as number[],
  compared: [] as number[][],
  deleted: [] as number[],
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
  projectTimeline: () => Promise.resolve(state.points),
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

beforeEach(() => {
  state.fail = false;
  state.requested = [];
  state.compared = [];
  state.deleted = [];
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
