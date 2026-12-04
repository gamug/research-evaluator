import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import RevisionActions from '../../../src/components/RevisionActions';
import type { ProjectSummary } from '../../../src/services/projects';

const svc = vi.hoisted(() => ({
  rename: vi.fn(),
  move: vi.fn(),
  remove: vi.fn(),
  create: vi.fn(),
}));

vi.mock('../../../src/services/projects', () => ({
  renameRevision: (...args: unknown[]) => svc.rename(...args),
  moveRevision: (...args: unknown[]) => svc.move(...args),
  deleteRevision: (...args: unknown[]) => svc.remove(...args),
  createProject: (...args: unknown[]) => svc.create(...args),
}));

const projects: ProjectSummary[] = [
  {
    id: 1,
    name: 'Thesis',
    created_at: '2026-01-01T00:00:00Z',
    revision_count: 2,
    last_revision_at: null,
    latest_overall: null,
  },
  {
    id: 2,
    name: 'Paper B',
    created_at: '2026-01-02T00:00:00Z',
    revision_count: 1,
    last_revision_at: null,
    latest_overall: null,
  },
];

const onChanged = vi.fn();
const onDeleted = vi.fn();
const onCompare = vi.fn();

beforeEach(() => {
  svc.rename.mockResolvedValue(undefined);
  svc.move.mockResolvedValue(undefined);
  svc.remove.mockResolvedValue(undefined);
  svc.create.mockResolvedValue(9);
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

const revision = { id: 7, label: 'first draft' as string | null, projectId: 1 as number | null };

function bar(overrides: Partial<typeof revision> = {}, withCompare = false) {
  return render(
    <RevisionActions
      revision={{ ...revision, ...overrides }}
      projects={projects}
      variant="bar"
      onChanged={onChanged}
      onDeleted={onDeleted}
      onCompare={withCompare ? onCompare : undefined}
    />,
  );
}

test('the_bar_offers_rename_move_and_delete_and_compare_only_when_asked', () => {
  bar();
  expect(screen.getByRole('button', { name: 'Rename' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Move to project' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Delete' })).toBeTruthy();
  expect(screen.queryByRole('button', { name: /Compare with/ })).toBeNull();
  cleanup();
  bar({}, true);
  fireEvent.click(screen.getByRole('button', { name: 'Compare with…' }));
  expect(onCompare).toHaveBeenCalledTimes(1);
});

test('rename_saves_the_trimmed_name_and_calls_onChanged', async () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  const input = screen.getByLabelText('New name for first draft') as HTMLInputElement;
  expect(input.value).toBe('first draft');
  fireEvent.change(input, { target: { value: '  after advisor notes ' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
  expect(svc.rename).toHaveBeenCalledWith(7, 'after advisor notes');
  // The form closes.
  expect(screen.queryByLabelText('New name for first draft')).toBeNull();
});

test('a_revision_with_no_name_is_called_by_its_number_in_the_rename_form', () => {
  bar({ label: null });
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  const input = screen.getByLabelText('New name for Revision #7') as HTMLInputElement;
  expect(input.value).toBe('');
});

test('rename_shows_the_backend_reason_and_keeps_the_form_open', async () => {
  svc.rename.mockRejectedValue(new Error('A revision name can have at most 120 characters.'));
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));
  expect((await screen.findByRole('alert')).textContent).toBe(
    'A revision name can have at most 120 characters.',
  );
  expect(screen.getByLabelText('New name for first draft')).toBeTruthy();
  expect(onChanged).not.toHaveBeenCalled();
});

test('cancelling_the_rename_calls_nothing', () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(svc.rename).not.toHaveBeenCalled();
  expect(screen.queryByLabelText('New name for first draft')).toBeNull();
});

test('move_lists_unfiled_and_the_other_projects_but_not_where_the_revision_is', () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  const select = screen.getByLabelText('Move to') as HTMLSelectElement;
  const names = Array.from(select.options).map((o) => o.textContent);
  expect(names).toEqual(['Unfiled', 'Paper B', '+ New project…']);
  cleanup();
  bar({ projectId: null });
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  const loose = screen.getByLabelText('Move to') as HTMLSelectElement;
  expect(Array.from(loose.options).map((o) => o.textContent)).toEqual([
    'Thesis',
    'Paper B',
    '+ New project…',
  ]);
});

test('move_to_unfiled_calls_moveRevision_with_null', async () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: 'unfiled' } });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
  expect(svc.move).toHaveBeenCalledWith(7, null);
});

test('move_to_another_project_sends_its_id', async () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: '2' } });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
  expect(svc.move).toHaveBeenCalledWith(7, 2);
});

test('move_to_a_new_project_creates_it_then_moves_the_revision', async () => {
  bar({ projectId: null });
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: ' Grant ' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
  expect(svc.create).toHaveBeenCalledWith('Grant');
  expect(svc.move).toHaveBeenCalledWith(7, 9);
  expect(svc.create.mock.invocationCallOrder[0]!).toBeLessThan(
    svc.move.mock.invocationCallOrder[0]!,
  );
});

test('a_refused_new_project_name_stops_before_any_move', async () => {
  svc.create.mockRejectedValue(new Error('A project named "Grant" already exists.'));
  bar({ projectId: null });
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: 'Grant' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  expect((await screen.findByRole('alert')).textContent).toBe(
    'A project named "Grant" already exists.',
  );
  expect(svc.move).not.toHaveBeenCalled();
});

test('a_move_refused_for_duplicate_content_shows_the_reason_and_changes_nothing', async () => {
  svc.move.mockRejectedValue(new Error('This content is already in revision v1 (2026-03-04).'));
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: '2' } });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  expect((await screen.findByRole('alert')).textContent).toBe(
    'This content is already in revision v1 (2026-03-04).',
  );
  expect(onChanged).not.toHaveBeenCalled();
  // The form stays, so another target can be chosen.
  expect(screen.getByLabelText('Move to')).toBeTruthy();
});

test('a_second_click_while_the_move_is_pending_does_nothing', async () => {
  let finish: () => void = () => {};
  svc.move.mockImplementation(() => new Promise<void>((resolve) => (finish = resolve)));
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: '2' } });
  const go = screen.getByRole('button', { name: 'Move' });
  fireEvent.click(go);
  fireEvent.click(go);
  expect(svc.move).toHaveBeenCalledTimes(1);
  finish();
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
});

test('delete_asks_first_and_keep_it_is_focused', async () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  const dialog = screen.getByRole('alertdialog', { name: 'Delete the revision' });
  expect(dialog.textContent).toContain('first draft');
  await waitFor(() =>
    expect(document.activeElement).toBe(within(dialog).getByRole('button', { name: 'Keep it' })),
  );
  expect(svc.remove).not.toHaveBeenCalled();
  fireEvent.keyDown(dialog, { key: 'Escape' });
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(svc.remove).not.toHaveBeenCalled();
});

test('keep_it_closes_the_dialog_and_returns_the_focus_to_delete', async () => {
  bar();
  const open = screen.getByRole('button', { name: 'Delete' });
  fireEvent.click(open);
  fireEvent.click(screen.getByRole('button', { name: 'Keep it' }));
  expect(screen.queryByRole('alertdialog')).toBeNull();
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Delete' })),
  );
});

test('delete_confirmed_calls_deleteRevision_then_onDeleted', async () => {
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  const dialog = screen.getByRole('alertdialog');
  fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(onDeleted).toHaveBeenCalledTimes(1));
  expect(svc.remove).toHaveBeenCalledWith(7);
});

test('a_refused_delete_shows_the_reason_and_does_not_call_onDeleted', async () => {
  svc.remove.mockRejectedValue(new Error('The revision does not exist.'));
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  fireEvent.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }));
  expect((await screen.findByRole('alert')).textContent).toBe('The revision does not exist.');
  expect(onDeleted).not.toHaveBeenCalled();
});

test('the_menu_variant_hides_the_actions_until_its_button_is_pressed', () => {
  render(
    <RevisionActions
      revision={revision}
      projects={projects}
      variant="menu"
      onChanged={onChanged}
      onDeleted={onDeleted}
      onCompare={onCompare}
    />,
  );
  const trigger = screen.getByRole('button', { name: 'Actions for first draft' });
  expect(trigger.getAttribute('aria-haspopup')).toBe('menu');
  expect(trigger.getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByRole('menu')).toBeNull();
  fireEvent.click(trigger);
  expect(trigger.getAttribute('aria-expanded')).toBe('true');
  const items = within(screen.getByRole('menu'))
    .getAllByRole('menuitem')
    .map((item) => item.textContent);
  expect(items).toEqual(['Rename', 'Move to project', 'Compare with…', 'Delete']);
});

test('choosing_an_item_of_the_menu_closes_it_and_opens_that_form', () => {
  render(
    <RevisionActions
      revision={revision}
      projects={projects}
      variant="menu"
      onChanged={onChanged}
      onDeleted={onDeleted}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Actions for first draft' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Rename' }));
  expect(screen.queryByRole('menu')).toBeNull();
  expect(screen.getByLabelText('New name for first draft')).toBeTruthy();
});

test('escape_closes_the_menu_variant_and_returns_focus_to_its_button', async () => {
  render(
    <RevisionActions
      revision={revision}
      projects={projects}
      variant="menu"
      onChanged={onChanged}
      onDeleted={onDeleted}
    />,
  );
  const trigger = screen.getByRole('button', { name: 'Actions for first draft' });
  fireEvent.click(trigger);
  const menu = screen.getByRole('menu');
  fireEvent.keyDown(menu, { key: 'Escape' });
  expect(screen.queryByRole('menu')).toBeNull();
  await waitFor(() => expect(document.activeElement).toBe(trigger));
});

test('a_failed_move_to_a_new_project_reuses_the_project_it_created_on_retry', async () => {
  svc.create.mockResolvedValue(42);
  svc.move.mockRejectedValueOnce(new Error('The revision could not be moved.'));
  bar();
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByLabelText('Move to'), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: 'Fresh' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  await screen.findByRole('alert');

  svc.move.mockResolvedValueOnce(undefined);
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));

  await waitFor(() => expect(onChanged).toHaveBeenCalled());
  expect(svc.create).toHaveBeenCalledTimes(1);
  expect(svc.move).toHaveBeenLastCalledWith(7, 42);
});

test('an_open_form_is_closed_when_another_revision_is_shown', () => {
  const view = bar();
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  expect(screen.getByLabelText('New name for first draft')).toBeTruthy();

  view.rerender(
    <RevisionActions
      revision={{ id: 8, label: 'second', projectId: 1 }}
      projects={projects}
      variant="bar"
      onChanged={onChanged}
      onDeleted={onDeleted}
    />,
  );

  expect(screen.queryByLabelText(/New name for/)).toBeNull();
});

test('a_call_that_finishes_after_another_revision_is_shown_does_not_take_the_focus', async () => {
  let finish: () => void = () => {};
  svc.rename.mockReturnValueOnce(new Promise<void>((resolve) => (finish = resolve)));
  const view = bar();
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));

  view.rerender(
    <RevisionActions
      revision={{ id: 8, label: 'second', projectId: 1 }}
      projects={projects}
      variant="bar"
      onChanged={onChanged}
      onDeleted={onDeleted}
    />,
  );
  const elsewhere = document.createElement('button');
  document.body.append(elsewhere);
  elsewhere.focus();
  finish();

  await waitFor(() => expect(onChanged).toHaveBeenCalled());
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(document.activeElement).toBe(elsewhere);
  elsewhere.remove();
});

test('arrow_keys_move_between_the_menu_items_and_wrap_around', () => {
  render(
    <RevisionActions
      revision={revision}
      projects={projects}
      variant="menu"
      onChanged={onChanged}
      onDeleted={onDeleted}
      onCompare={onCompare}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Actions for first draft' }));
  const items = screen.getAllByRole('menuitem');
  expect(items).toHaveLength(4);
  expect(document.activeElement).toBe(items[0]);
  fireEvent.keyDown(items[0]!, { key: 'ArrowUp' });
  expect(document.activeElement).toBe(items[3]);
  fireEvent.keyDown(items[3]!, { key: 'ArrowDown' });
  expect(document.activeElement).toBe(items[0]);
  fireEvent.keyDown(items[0]!, { key: 'ArrowDown' });
  expect(document.activeElement).toBe(items[1]);
});
