import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Projects from '../../../src/pages/Projects';

type P = {
  id: number;
  name: string;
  created_at: string;
  revision_count: number;
  last_revision_at: string | null;
  latest_overall: number | null;
};

const state = vi.hoisted(() => ({
  projects: [] as unknown[],
  calls: [] as string[],
  createError: null as string | null,
}));

vi.mock('../../../src/services/projects', () => ({
  listProjects: () => Promise.resolve([...state.projects]),
  createProject: (name: string) => {
    state.calls.push(`create ${name}`);
    if (state.createError) return Promise.reject(new Error(state.createError));
    (state.projects as P[]).unshift({
      id: 99,
      name,
      created_at: '2026-03-01T00:00:00Z',
      revision_count: 0,
      last_revision_at: null,
      latest_overall: null,
    });
    return Promise.resolve(99);
  },
  renameProject: (id: number, name: string) => {
    state.calls.push(`rename ${id} ${name}`);
    const found = (state.projects as P[]).find((p) => p.id === id);
    if (found) found.name = name;
    return Promise.resolve();
  },
  deleteProject: (id: number) => {
    state.calls.push(`delete ${id}`);
    state.projects = (state.projects as P[]).filter((p) => p.id !== id);
    return Promise.resolve();
  },
}));

beforeEach(() => {
  state.calls = [];
  state.createError = null;
  state.projects = [
    {
      id: 7,
      name: 'Thesis',
      created_at: '2026-01-01T00:00:00Z',
      revision_count: 3,
      last_revision_at: '2026-02-01T10:00:00Z',
      latest_overall: 4.25,
    },
    {
      id: 8,
      name: 'Paper',
      created_at: '2026-01-02T00:00:00Z',
      revision_count: 0,
      last_revision_at: null,
      latest_overall: null,
    },
  ];
});
afterEach(cleanup);

test('the_page_lists_projects_with_count_and_latest_score', async () => {
  render(<Projects onOpen={() => {}} />);
  expect(await screen.findByText('Thesis')).toBeTruthy();
  expect(screen.getByText(/3 revisions · last 2026-02-01 · latest score 4\.3 \/ 5/)).toBeTruthy();
  expect(screen.getByText(/0 revisions · last no revisions yet/)).toBeTruthy();
});

test('creating_a_project_adds_it_to_the_list', async () => {
  render(<Projects onOpen={() => {}} />);
  await screen.findByText('Thesis');
  fireEvent.change(screen.getByLabelText('New project name'), { target: { value: 'Chapter 2' } });
  fireEvent.click(screen.getByRole('button', { name: 'Create project' }));
  expect(await screen.findByText('Chapter 2')).toBeTruthy();
  expect((screen.getByLabelText('New project name') as HTMLInputElement).value).toBe('');
});

test('a_refused_name_shows_why', async () => {
  state.createError = 'A project named "Thesis" already exists.';
  render(<Projects onOpen={() => {}} />);
  await screen.findByText('Thesis');
  fireEvent.change(screen.getByLabelText('New project name'), { target: { value: 'Thesis' } });
  fireEvent.click(screen.getByRole('button', { name: 'Create project' }));
  expect((await screen.findByRole('alert')).textContent).toContain('already exists');
  expect((screen.getByLabelText('New project name') as HTMLInputElement).value).toBe('Thesis');
});

test('deleting_asks_for_confirmation_first', async () => {
  render(<Projects onOpen={() => {}} />);
  await screen.findByText('Thesis');
  fireEvent.click(screen.getByRole('button', { name: 'Delete Thesis' }));
  expect(screen.getByRole('alertdialog').textContent).toContain('3 revisions');
  fireEvent.click(screen.getByRole('button', { name: 'Keep it' }));
  expect(state.calls).toEqual([]);
  expect(screen.getByText('Thesis')).toBeTruthy();

  fireEvent.click(screen.getByRole('button', { name: 'Delete Thesis' }));
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(screen.queryByText('Thesis')).toBeNull());
  expect(state.calls).toEqual(['delete 7']);
});

test('renaming_changes_the_name', async () => {
  render(<Projects onOpen={() => {}} />);
  await screen.findByText('Thesis');
  fireEvent.click(screen.getByRole('button', { name: 'Rename Thesis' }));
  fireEvent.change(screen.getByLabelText('New name for Thesis'), {
    target: { value: 'Thesis v2' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));
  expect(await screen.findByText('Thesis v2')).toBeTruthy();
  expect(state.calls).toEqual(['rename 7 Thesis v2']);
});
