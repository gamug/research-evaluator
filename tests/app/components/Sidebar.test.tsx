import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Sidebar from '../../../src/components/Sidebar';
import type { Selection } from '../../../src/lib/selection';
import type { ProjectSummary, RevisionRow } from '../../../src/services/projects';

const svc = vi.hoisted(() => ({ removeRevision: vi.fn(), removeProject: vi.fn() }));

vi.mock('../../../src/services/projects', () => ({
  renameRevision: () => Promise.resolve(),
  moveRevision: () => Promise.resolve(),
  deleteRevision: svc.removeRevision,
  createProject: () => Promise.resolve(99),
  renameProject: () => Promise.resolve(),
  cloneProject: () => Promise.resolve(100),
  deleteProject: svc.removeProject,
}));

const project = (id: number, name: string, createdAt: string, count = 0): ProjectSummary => ({
  id,
  name,
  created_at: createdAt,
  revision_count: count,
  last_revision_at: null,
  latest_overall: null,
});

const row = (
  id: number,
  projectId: number | null,
  createdAt: string,
  label: string | null,
  file: string | null = null,
  overall: number | null = 3.25,
): RevisionRow => ({
  revision_id: id,
  project_id: projectId,
  created_at: createdAt,
  label,
  file_name: file,
  overall,
});

const projects = [
  project(7, 'Thesis', '2026-01-01T00:00:00Z', 2),
  project(8, 'Journal paper', '2026-02-01T00:00:00Z', 1),
  project(9, 'Empty one', '2026-01-15T00:00:00Z', 0),
];

// The list the shell holds is newest first.
const rows = [
  row(5, null, '2026-04-01T10:00:00Z', 'loose notes', 'notes.docx'),
  row(4, 8, '2026-03-20T10:00:00Z', 'camera ready'),
  row(3, null, '2026-03-01T10:00:00Z', null, null, null),
  row(2, 7, '2026-02-10T10:00:00Z', null),
  row(1, 7, '2026-01-10T10:00:00Z', 'first draft', 'Munera_Tesis.docx'),
];

const handlers = {
  onSelect: vi.fn(),
  onChanged: vi.fn(),
  onDeleted: vi.fn(),
  onCloned: vi.fn(),
};

function show(
  selection: Selection = { kind: 'new', projectId: null },
  data: { projects?: ProjectSummary[]; rows?: RevisionRow[] } = {},
) {
  const props = {
    projects: data.projects ?? projects,
    rows: data.rows ?? rows,
    selection,
    ...handlers,
  };
  const view = render(<Sidebar {...props} />);
  return {
    ...view,
    again: (changes: Partial<typeof props>) => view.rerender(<Sidebar {...props} {...changes} />),
  };
}

beforeEach(() => {
  for (const mock of [...Object.values(handlers), svc.removeRevision, svc.removeProject]) {
    mock.mockReset();
  }
  svc.removeRevision.mockResolvedValue(undefined);
  svc.removeProject.mockResolvedValue(undefined);
});
afterEach(cleanup);

const nav = () => screen.getByRole('navigation', { name: 'Projects and revisions' });
const header = (name: RegExp) => within(nav()).getByRole('button', { name });
const search = () => screen.getByLabelText('Search projects and revisions') as HTMLInputElement;
const type = (text: string) => fireEvent.change(search(), { target: { value: text } });

test('the_sidebar_is_a_navigation_landmark_with_search_new_evaluation_and_settings', () => {
  show();
  expect(nav()).toBeTruthy();
  expect(search().type).toBe('search');
  expect(screen.getByRole('button', { name: 'New evaluation' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Settings' })).toBeTruthy();
});

test('unfiled_is_first_with_its_count_and_projects_follow_newest_first', () => {
  show();
  const names = within(nav())
    .getAllByRole('button')
    .filter((b) => b.hasAttribute('aria-controls'))
    .map((b) => b.textContent);
  expect(names).toEqual(['Unfiled2', 'Journal paper1', 'Empty one0', 'Thesis2']);
});

test('only_the_open_project_is_expanded_at_first', () => {
  show({ kind: 'project', id: 7 });
  expect(header(/^Thesis/).getAttribute('aria-expanded')).toBe('true');
  expect(header(/^Journal paper/).getAttribute('aria-expanded')).toBe('false');
  expect(header(/^Unfiled/).getAttribute('aria-expanded')).toBe('false');
  expect(screen.getByRole('button', { name: /^first draft/ })).toBeTruthy();
  expect(screen.queryByRole('button', { name: /^camera ready/ })).toBeNull();
});

test('the_project_of_the_open_revision_is_expanded_and_the_revision_is_current', () => {
  show({ kind: 'revision', id: 4 });
  expect(header(/^Journal paper/).getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByRole('button', { name: /^camera ready/ }).getAttribute('aria-current')).toBe(
    'page',
  );
  expect(header(/^Thesis/).getAttribute('aria-expanded')).toBe('false');
});

test('an_unfiled_revision_opens_the_unfiled_group', () => {
  show({ kind: 'revision', id: 5 });
  expect(header(/^Unfiled/).getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByRole('button', { name: /^loose notes/ })).toBeTruthy();
});

test('a_group_header_toggles_its_revisions_and_reports_aria_expanded', () => {
  show();
  const thesis = header(/^Thesis/);
  expect(thesis.getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByRole('button', { name: /^first draft/ })).toBeNull();
  fireEvent.click(thesis);
  expect(thesis.getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByRole('button', { name: /^first draft/ })).toBeTruthy();
  fireEvent.click(thesis);
  expect(thesis.getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByRole('button', { name: /^first draft/ })).toBeNull();
  // Opening a group selects nothing.
  expect(handlers.onSelect).not.toHaveBeenCalled();
});

test('the_expansion_follows_the_selection_to_another_project', () => {
  const view = show({ kind: 'project', id: 7 });
  view.again({ selection: { kind: 'revision', id: 4 } });
  expect(header(/^Journal paper/).getAttribute('aria-expanded')).toBe('true');
  // What was open stays open: the person did not close it.
  expect(header(/^Thesis/).getAttribute('aria-expanded')).toBe('true');
});

test('a_revision_row_shows_its_name_date_and_score', () => {
  show({ kind: 'project', id: 7 });
  const first = screen.getByRole('button', { name: /^first draft/ });
  expect(first.textContent).toContain('2026-01-10');
  expect(first.textContent).toContain('3.3');
  const second = screen.getByRole('button', { name: /^Revision #2/ });
  expect(second.textContent).toContain('2026-02-10');
});

test('an_unscored_revision_says_no_score', () => {
  show({ kind: 'revision', id: 3 });
  expect(screen.getByRole('button', { name: /^Revision #3/ }).textContent).toContain('no score');
});

test('search_filters_by_project_name_revision_label_and_file_name_ignoring_case', () => {
  show();
  // A revision label.
  type('CAMERA');
  expect(header(/^Journal paper/)).toBeTruthy();
  expect(screen.queryByRole('button', { name: /^Thesis/ })).toBeNull();
  expect(screen.queryByRole('button', { name: /^Empty one/ })).toBeNull();
  // A file name.
  type('munera');
  expect(header(/^Thesis/)).toBeTruthy();
  expect(screen.queryByRole('button', { name: /^Journal paper/ })).toBeNull();
  // A project name.
  type('EMPTY');
  expect(header(/^Empty one/)).toBeTruthy();
  expect(screen.queryByRole('button', { name: /^Thesis/ })).toBeNull();
  // An unnamed revision is found by its number.
  type('#3');
  expect(header(/^Unfiled/)).toBeTruthy();
});

test('a_match_inside_a_collapsed_project_opens_it_and_lists_only_the_matches', () => {
  show();
  type('first');
  expect(header(/^Thesis/).getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByRole('button', { name: /^first draft/ })).toBeTruthy();
  // The other revision of that project does not match.
  expect(screen.queryByRole('button', { name: /^Revision #2/ })).toBeNull();
});

test('a_search_with_no_match_says_nothing_matches_and_keeps_the_input_focused', () => {
  show();
  search().focus();
  type('zzz');
  expect(screen.getByRole('status').textContent).toBe('Nothing matches “zzz”.');
  expect(within(nav()).queryAllByRole('button', { expanded: false })).toHaveLength(0);
  expect(document.activeElement).toBe(search());
  // New evaluation and Settings stay reachable.
  expect(screen.getByRole('button', { name: 'New evaluation' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Settings' })).toBeTruthy();
});

test('clearing_the_search_restores_the_previous_expansion', () => {
  show({ kind: 'project', id: 7 });
  type('camera');
  expect(header(/^Journal paper/).getAttribute('aria-expanded')).toBe('true');
  type('');
  expect(header(/^Journal paper/).getAttribute('aria-expanded')).toBe('false');
  expect(header(/^Thesis/).getAttribute('aria-expanded')).toBe('true');
  expect(screen.queryByRole('status')).toBeNull();
});

test('selecting_a_row_calls_onSelect_and_marks_it_current', () => {
  const view = show({ kind: 'project', id: 7 });
  fireEvent.click(screen.getByRole('button', { name: /^first draft/ }));
  expect(handlers.onSelect).toHaveBeenCalledWith({ kind: 'revision', id: 1 });
  view.again({ selection: { kind: 'revision', id: 1 } });
  expect(screen.getByRole('button', { name: /^first draft/ }).getAttribute('aria-current')).toBe(
    'page',
  );
  expect(
    screen.getByRole('button', { name: /^Revision #2/ }).getAttribute('aria-current'),
  ).toBeNull();
});

test('a_project_has_an_overview_button_that_selects_it', () => {
  const view = show();
  fireEvent.click(screen.getByRole('button', { name: 'Open the overview of Thesis' }));
  expect(handlers.onSelect).toHaveBeenCalledWith({ kind: 'project', id: 7 });
  view.again({ selection: { kind: 'project', id: 7 } });
  expect(
    screen
      .getByRole('button', { name: 'Open the overview of Thesis' })
      .getAttribute('aria-current'),
  ).toBe('page');
});

test('new_evaluation_carries_the_open_project', () => {
  const view = show({ kind: 'project', id: 7 });
  fireEvent.click(screen.getByRole('button', { name: 'New evaluation' }));
  expect(handlers.onSelect).toHaveBeenLastCalledWith({ kind: 'new', projectId: 7 });
  view.again({ selection: { kind: 'revision', id: 4 } });
  fireEvent.click(screen.getByRole('button', { name: 'New evaluation' }));
  expect(handlers.onSelect).toHaveBeenLastCalledWith({ kind: 'new', projectId: 8 });
  view.again({ selection: { kind: 'revision', id: 5 } });
  fireEvent.click(screen.getByRole('button', { name: 'New evaluation' }));
  expect(handlers.onSelect).toHaveBeenLastCalledWith({ kind: 'new', projectId: null });
  view.again({ selection: { kind: 'new', projectId: 9 } });
  fireEvent.click(screen.getByRole('button', { name: 'New evaluation' }));
  expect(handlers.onSelect).toHaveBeenLastCalledWith({ kind: 'new', projectId: 9 });
});

test('settings_and_new_evaluation_are_marked_current_when_open', () => {
  const view = show({ kind: 'settings' });
  expect(screen.getByRole('button', { name: 'Settings' }).getAttribute('aria-current')).toBe(
    'page',
  );
  fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
  expect(handlers.onSelect).toHaveBeenCalledWith({ kind: 'settings' });
  view.again({ selection: { kind: 'new', projectId: null } });
  expect(screen.getByRole('button', { name: 'New evaluation' }).getAttribute('aria-current')).toBe(
    'page',
  );
});

test('the_row_menu_opens_with_the_actions_and_escape_closes_it_and_returns_focus', async () => {
  show({ kind: 'project', id: 7 });
  const trigger = screen.getByRole('button', { name: 'Actions for first draft' });
  fireEvent.click(trigger);
  expect(screen.getAllByRole('menuitem').map((i) => i.textContent)).toEqual([
    'Rename',
    'Move to project',
    'Compare with…',
    'Delete',
  ]);
  fireEvent.keyDown(screen.getAllByRole('menuitem')[0]!, { key: 'Escape' });
  expect(screen.queryByRole('menu')).toBeNull();
  await waitFor(() => expect(document.activeElement).toBe(trigger));
});

test('compare_with_in_a_row_menu_selects_the_compare_tab_and_is_not_offered_to_unfiled', () => {
  show({ kind: 'revision', id: 1 });
  fireEvent.click(screen.getByRole('button', { name: 'Actions for first draft' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Compare with…' }));
  expect(handlers.onSelect).toHaveBeenCalledWith({ kind: 'revision', id: 1, tab: 'compare' });
  cleanup();
  show({ kind: 'revision', id: 5 });
  fireEvent.click(screen.getByRole('button', { name: 'Actions for loose notes' }));
  expect(screen.getAllByRole('menuitem').map((i) => i.textContent)).toEqual([
    'Rename',
    'Move to project',
    'Delete',
  ]);
});

test('deleting_a_revision_from_its_row_reports_which_revision', async () => {
  show({ kind: 'project', id: 7 });
  fireEvent.click(screen.getByRole('button', { name: 'Actions for first draft' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Delete' }));
  fireEvent.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(handlers.onDeleted).toHaveBeenCalledWith({ revisionId: 1 }));
  expect(svc.removeRevision).toHaveBeenCalledWith(1);
});

test('deleting_a_project_from_its_row_reports_which_project', async () => {
  show();
  fireEvent.click(screen.getByRole('button', { name: 'Actions for Thesis' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Delete' }));
  fireEvent.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(handlers.onDeleted).toHaveBeenCalledWith({ projectId: 7 }));
});

test('cloning_a_project_from_its_row_reports_the_new_id', async () => {
  show();
  fireEvent.click(screen.getByRole('button', { name: 'Actions for Thesis' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Clone' }));
  fireEvent.click(screen.getByRole('button', { name: 'Create copy' }));
  await waitFor(() => expect(handlers.onCloned).toHaveBeenCalledWith(100));
});

test('renaming_a_revision_from_its_row_asks_the_shell_to_read_the_lists_again', async () => {
  show({ kind: 'project', id: 7 });
  fireEvent.click(screen.getByRole('button', { name: 'Actions for first draft' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Rename' }));
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));
  await waitFor(() => expect(handlers.onChanged).toHaveBeenCalledTimes(1));
});

test('an_empty_group_says_so_when_opened', () => {
  show();
  fireEvent.click(header(/^Empty one/));
  expect(screen.getByText('No revisions yet.')).toBeTruthy();
});

test('no_unfiled_revisions_still_shows_the_group_with_zero', () => {
  show(undefined, { rows: rows.filter((r) => r.project_id !== null) });
  expect(header(/^Unfiled/).textContent).toBe('Unfiled0');
  fireEvent.click(header(/^Unfiled/));
  expect(screen.getByText('No unfiled revisions.')).toBeTruthy();
});

test('thirty_projects_with_five_revisions_each_render_only_the_expanded_ones', () => {
  const many = Array.from({ length: 30 }, (_, i) =>
    project(100 + i, `Project ${i}`, `2026-01-${String(i + 1).padStart(2, '0')}T00:00:00Z`, 5),
  );
  const lots = many.flatMap((p, i) =>
    Array.from({ length: 5 }, (_, j) =>
      row(
        1000 + i * 5 + j,
        p.id,
        `2026-02-${String(j + 1).padStart(2, '0')}T10:00:00Z`,
        `rev ${i}-${j}`,
      ),
    ),
  );
  show({ kind: 'project', id: 105 }, { projects: many, rows: lots });
  expect(screen.getAllByRole('button', { name: /^rev \d+-\d+/ })).toHaveLength(5);
  expect(
    within(nav())
      .getAllByRole('button')
      .filter((b) => b.hasAttribute('aria-controls')),
  ).toHaveLength(31);
});

test('the_search_ignores_accents_in_both_directions', () => {
  const accented = [project(20, 'Tesis de maestría', '2026-05-01T00:00:00Z', 1)];
  const list = [row(30, 20, '2026-05-02T10:00:00Z', 'Marco Teórico', 'Capítulo_2.docx')];
  show(undefined, { projects: accented, rows: list });
  type('maestria');
  expect(header(/^Tesis de maestría/)).toBeTruthy();
  type('teorico');
  expect(screen.getByRole('button', { name: /^Marco Teórico/ })).toBeTruthy();
  type('capitulo');
  expect(screen.getByRole('button', { name: /^Marco Teórico/ })).toBeTruthy();
  type('Teórico');
  expect(screen.getByRole('button', { name: /^Marco Teórico/ })).toBeTruthy();
  const plain = [row(31, 20, '2026-05-03T10:00:00Z', 'Marco Teorico')];
  cleanup();
  show(undefined, { projects: accented, rows: plain });
  type('teórico');
  expect(screen.getByRole('button', { name: /^Marco Teorico/ })).toBeTruthy();
});
