import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ProjectActions from '../../../src/components/ProjectActions';
import type { ProjectSummary } from '../../../src/services/projects';

const svc = vi.hoisted(() => ({
  rename: vi.fn(),
  clone: vi.fn(),
  remove: vi.fn(),
}));

vi.mock('../../../src/services/projects', () => ({
  renameProject: svc.rename,
  cloneProject: svc.clone,
  deleteProject: svc.remove,
}));

const project: ProjectSummary = {
  id: 7,
  name: 'Thesis',
  created_at: '2026-01-01T00:00:00Z',
  revision_count: 3,
  last_revision_at: null,
  latest_overall: null,
};

const onChanged = vi.fn();
const onDeleted = vi.fn();
const onCloned = vi.fn();

function show(variant: 'bar' | 'menu' = 'bar', shown: ProjectSummary = project) {
  const element = (p: ProjectSummary) => (
    <ProjectActions
      project={p}
      variant={variant}
      onChanged={onChanged}
      onDeleted={onDeleted}
      onCloned={onCloned}
    />
  );
  const view = render(element(shown));
  return { ...view, again: (p: ProjectSummary) => view.rerender(element(p)) };
}

beforeEach(() => {
  for (const mock of [svc.rename, svc.clone, svc.remove, onChanged, onDeleted, onCloned]) {
    mock.mockReset();
  }
  svc.rename.mockResolvedValue(undefined);
  svc.clone.mockResolvedValue(100);
  svc.remove.mockResolvedValue(undefined);
});
afterEach(cleanup);

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));

test('the_bar_offers_rename_clone_and_delete', () => {
  show();
  expect(screen.getAllByRole('button').map((b) => b.textContent)).toEqual([
    'Rename',
    'Clone',
    'Delete',
  ]);
});

test('rename_clone_and_delete_use_the_same_wording_and_reasons_as_before', async () => {
  show();
  // Rename.
  click('Rename');
  const name = screen.getByLabelText('New name for Thesis') as HTMLInputElement;
  expect(name.value).toBe('Thesis');
  svc.rename.mockRejectedValueOnce(new Error('A project named "Paper" already exists.'));
  fireEvent.change(name, { target: { value: '  Paper ' } });
  click('Save name');
  expect((await screen.findByRole('alert')).textContent).toContain('already exists');
  expect(svc.rename).toHaveBeenCalledWith(7, 'Paper');
  expect(screen.getByLabelText('New name for Thesis')).toBeTruthy();
  click('Cancel');
  expect(screen.queryByLabelText('New name for Thesis')).toBeNull();
  expect(screen.queryByRole('alert')).toBeNull();
  // Clone.
  click('Clone');
  expect((screen.getByLabelText('Name of the copy of Thesis') as HTMLInputElement).value).toBe(
    'Thesis copy',
  );
  svc.clone.mockRejectedValueOnce(new Error('A project named "Thesis copy" already exists.'));
  click('Create copy');
  expect((await screen.findByRole('alert')).textContent).toContain('already exists');
  expect(screen.getByLabelText('Name of the copy of Thesis')).toBeTruthy();
  click('Cancel');
  // Delete.
  click('Delete');
  const dialog = screen.getByRole('alertdialog', { name: 'Delete the project' });
  expect(dialog.textContent).toContain('"Thesis"');
  expect(onChanged).not.toHaveBeenCalled();
  expect(onCloned).not.toHaveBeenCalled();
  expect(onDeleted).not.toHaveBeenCalled();
});

test('a_saved_rename_calls_onChanged_and_closes_the_form', async () => {
  show();
  click('Rename');
  fireEvent.change(screen.getByLabelText('New name for Thesis'), {
    target: { value: 'Thesis v2' },
  });
  click('Save name');
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
  expect(svc.rename).toHaveBeenCalledWith(7, 'Thesis v2');
  expect(screen.queryByLabelText('New name for Thesis')).toBeNull();
});

test('a_clone_is_offered_with_a_copy_name_and_calls_onCloned_with_the_new_id', async () => {
  show();
  click('Clone');
  fireEvent.change(screen.getByLabelText('Name of the copy of Thesis'), {
    target: { value: 'Thesis for the journal' },
  });
  click('Create copy');
  await waitFor(() => expect(onCloned).toHaveBeenCalledWith(100));
  expect(svc.clone).toHaveBeenCalledWith(7, 'Thesis for the journal');
  expect(screen.queryByLabelText(/Name of the copy/)).toBeNull();
});

test('delete_names_how_many_revisions_go_with_the_project', () => {
  const view = show('bar', { ...project, revision_count: 3 });
  click('Delete');
  expect(screen.getByRole('alertdialog').textContent).toContain('and its 3 revisions');
  view.again({ ...project, id: 8, revision_count: 1 });
  click('Delete');
  expect(screen.getByRole('alertdialog').textContent).toContain('and its 1 revision?');
  view.again({ ...project, id: 9, revision_count: 0 });
  click('Delete');
  expect(screen.getByRole('alertdialog').textContent).toContain('"Thesis"? This cannot be undone.');
});

test('delete_asks_first_with_keep_it_focused_and_confirming_calls_onDeleted', async () => {
  show();
  click('Delete');
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Keep it' })),
  );
  click('Keep it');
  expect(svc.remove).not.toHaveBeenCalled();
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Delete' })),
  );
  click('Delete');
  const dialog = screen.getByRole('alertdialog');
  fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(onDeleted).toHaveBeenCalledTimes(1));
  expect(svc.remove).toHaveBeenCalledWith(7);
});

test('a_refused_delete_shows_the_reason_and_does_not_call_onDeleted', async () => {
  svc.remove.mockRejectedValueOnce(new Error('The project could not be deleted.'));
  show();
  click('Delete');
  fireEvent.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }));
  expect((await screen.findByRole('alert')).textContent).toContain('could not be deleted');
  expect(onDeleted).not.toHaveBeenCalled();
});

test('escape_closes_the_delete_dialog_and_returns_focus_to_delete', async () => {
  show();
  click('Delete');
  fireEvent.keyDown(screen.getByRole('alertdialog'), { key: 'Escape' });
  expect(screen.queryByRole('alertdialog')).toBeNull();
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Delete' })),
  );
});

test('a_pending_call_blocks_a_second_click', async () => {
  let finish: () => void = () => {};
  svc.rename.mockReturnValueOnce(new Promise<void>((resolve) => (finish = resolve)));
  show();
  click('Rename');
  click('Save name');
  click('Save name');
  expect(svc.rename).toHaveBeenCalledTimes(1);
  finish();
  await waitFor(() => expect(onChanged).toHaveBeenCalledTimes(1));
});

test('an_open_form_is_closed_when_another_project_is_shown', () => {
  const view = show();
  click('Clone');
  expect(screen.getByLabelText('Name of the copy of Thesis')).toBeTruthy();
  view.again({ ...project, id: 8, name: 'Paper' });
  expect(screen.queryByLabelText(/Name of the copy/)).toBeNull();
});

test('a_call_that_finishes_after_another_project_is_shown_does_not_take_the_focus', async () => {
  let finish: () => void = () => {};
  svc.rename.mockReturnValueOnce(new Promise<void>((resolve) => (finish = resolve)));
  const view = show();
  click('Rename');
  click('Save name');
  view.again({ ...project, id: 8, name: 'Paper' });
  const elsewhere = document.createElement('button');
  document.body.append(elsewhere);
  elsewhere.focus();
  finish();
  await waitFor(() => expect(onChanged).toHaveBeenCalled());
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(document.activeElement).toBe(elsewhere);
  elsewhere.remove();
});

test('the_menu_variant_lists_the_actions_and_escape_returns_focus_to_its_button', async () => {
  show('menu');
  const trigger = screen.getByRole('button', { name: 'Actions for Thesis' });
  expect(trigger.getAttribute('aria-haspopup')).toBe('menu');
  fireEvent.click(trigger);
  expect(screen.getAllByRole('menuitem').map((i) => i.textContent)).toEqual([
    'Rename',
    'Clone',
    'Delete',
  ]);
  fireEvent.keyDown(screen.getAllByRole('menuitem')[0]!, { key: 'Escape' });
  expect(screen.queryByRole('menu')).toBeNull();
  await waitFor(() => expect(document.activeElement).toBe(trigger));
});

test('choosing_a_menu_item_closes_the_menu_and_opens_its_form', () => {
  show('menu');
  click('Actions for Thesis');
  fireEvent.click(screen.getByRole('menuitem', { name: 'Clone' }));
  expect(screen.queryByRole('menu')).toBeNull();
  expect(screen.getByLabelText('Name of the copy of Thesis')).toBeTruthy();
});

test('arrow_keys_move_between_the_menu_items_and_wrap_around', () => {
  show('menu');
  click('Actions for Thesis');
  const items = screen.getAllByRole('menuitem');
  expect(document.activeElement).toBe(items[0]);
  fireEvent.keyDown(items[0]!, { key: 'ArrowDown' });
  expect(document.activeElement).toBe(items[1]);
  fireEvent.keyDown(items[1]!, { key: 'ArrowDown' });
  fireEvent.keyDown(items[2]!, { key: 'ArrowDown' });
  expect(document.activeElement).toBe(items[0]);
  fireEvent.keyDown(items[0]!, { key: 'ArrowUp' });
  expect(document.activeElement).toBe(items[2]);
});
