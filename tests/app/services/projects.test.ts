import { afterEach, expect, test, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import {
  listIndexStates,
  listRevisions,
  moveRevision,
  projectTimeline,
  renameRevision,
} from '../../../src/services/projects';

afterEach(() => invoke.mockReset());

test('list_revisions_asks_for_every_revision', async () => {
  invoke.mockResolvedValue([]);
  await expect(listRevisions()).resolves.toEqual([]);
  expect(invoke).toHaveBeenCalledWith('list_revisions');
});

test('moving_to_unfiled_sends_a_null_project', async () => {
  invoke.mockResolvedValue(undefined);
  await moveRevision(7, null);
  expect(invoke).toHaveBeenCalledWith('move_revision', { revisionId: 7, projectId: null });
});

test('moving_to_a_project_sends_its_id', async () => {
  invoke.mockResolvedValue(undefined);
  await moveRevision(7, 3);
  expect(invoke).toHaveBeenCalledWith('move_revision', { revisionId: 7, projectId: 3 });
});

test('renaming_sends_the_revision_and_the_name', async () => {
  invoke.mockResolvedValue(undefined);
  await renameRevision(7, 'after notes');
  expect(invoke).toHaveBeenCalledWith('rename_revision', { revisionId: 7, label: 'after notes' });
});

test('a_refusal_becomes_an_error_with_the_backend_sentence', async () => {
  invoke.mockRejectedValue('This content is already in revision v1 (2026-03-04).');
  await expect(moveRevision(7, 3)).rejects.toThrow(
    'This content is already in revision v1 (2026-03-04).',
  );
  invoke.mockRejectedValue(42);
  await expect(renameRevision(7, 'x')).rejects.toThrow('The revision could not be renamed.');
});

test('the_unfiled_timeline_and_index_states_send_a_null_project', async () => {
  invoke.mockResolvedValue([]);
  await projectTimeline(null);
  expect(invoke).toHaveBeenCalledWith('project_timeline', { projectId: null });
  await listIndexStates(null);
  expect(invoke).toHaveBeenCalledWith('project_index_state', { projectId: null });
});
