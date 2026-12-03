import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ProjectDetail from '../../../src/pages/ProjectDetail';

const state = vi.hoisted(() => ({
  points: [] as unknown[],
  fail: false,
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
}));

beforeEach(() => {
  state.fail = false;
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
