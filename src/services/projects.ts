import { invoke } from '@tauri-apps/api/core';
import type { EvaluationPayload } from '../types/evaluation';

export type ProjectSummary = {
  id: number;
  name: string;
  created_at: string;
  revision_count: number;
  last_revision_at: string | null;
  latest_overall: number | null;
};

const reasonOf = (reason: unknown, fallback: string) =>
  new Error(typeof reason === 'string' ? reason : fallback);

/** The projects, newest first, with their revision count and latest score. */
export async function listProjects(): Promise<ProjectSummary[]> {
  try {
    return await invoke<ProjectSummary[]>('list_projects');
  } catch (reason) {
    throw reasonOf(reason, 'The projects could not be loaded.');
  }
}

/** Creates a project and resolves with its id. Rejects with the reason a name is refused. */
export async function createProject(name: string): Promise<number> {
  try {
    return await invoke<number>('create_project', { name });
  } catch (reason) {
    throw reasonOf(reason, 'The project could not be created.');
  }
}

/** Renames a project; its revisions stay with it. */
export async function renameProject(id: number, name: string): Promise<void> {
  try {
    await invoke<void>('rename_project', { id, name });
  } catch (reason) {
    throw reasonOf(reason, 'The project could not be renamed.');
  }
}

/** Deletes a project and all its revisions. */
export async function deleteProject(id: number): Promise<void> {
  try {
    await invoke<void>('delete_project', { id });
  } catch (reason) {
    throw reasonOf(reason, 'The project could not be deleted.');
  }
}

export type TimelinePoint = {
  revision_id: number;
  created_at: string;
  label: string | null;
  file_name: string | null;
  overall: number | null;
};

/** The revisions of a project, oldest first. */
export async function projectTimeline(projectId: number): Promise<TimelinePoint[]> {
  try {
    return await invoke<TimelinePoint[]>('project_timeline', { projectId });
  } catch (reason) {
    throw reasonOf(reason, 'The revisions could not be loaded.');
  }
}

/** The stored report of one revision, in the shape of an evaluation result. */
export async function getRevision(revisionId: number): Promise<EvaluationPayload> {
  try {
    return await invoke<EvaluationPayload>('get_revision', { revisionId });
  } catch (reason) {
    throw reasonOf(reason, 'The revision could not be loaded.');
  }
}

export type StepState = 'scored' | 'not_found' | 'failed' | 'missing';
export type SectionChange = 'changed' | 'unchanged' | 'added' | 'removed';

export type RevisionRef = { revision_id: number; created_at: string; label: string | null };

export type Comparison = {
  a: RevisionRef;
  b: RevisionRef;
  overall_a: number | null;
  overall_b: number | null;
  overall_delta: number | null;
  steps: {
    step: string;
    a: StepState;
    b: StepState;
    a_score: number | null;
    b_score: number | null;
    delta: number | null;
  }[];
  metrics: { metric: string; a: number | null; b: number | null; delta: number | null }[];
  sections: { section: string; change: SectionChange }[];
};

/** Compares two revisions locally; every delta is the second minus the first. */
export async function compareRevisions(a: number, b: number): Promise<Comparison> {
  try {
    return await invoke<Comparison>('compare_revisions', { a, b });
  } catch (reason) {
    throw reasonOf(reason, 'The revisions could not be compared.');
  }
}

/** Deletes one revision of a project. */
export async function deleteRevision(revisionId: number): Promise<void> {
  try {
    await invoke<void>('delete_revision', { revisionId });
  } catch (reason) {
    throw reasonOf(reason, 'The revision could not be deleted.');
  }
}

/** Clones a project with all its revisions under a new name; resolves with the new id. */
export async function cloneProject(sourceId: number, newName: string): Promise<number> {
  try {
    return await invoke<number>('clone_project', { sourceId, newName });
  } catch (reason) {
    throw reasonOf(reason, 'The project could not be cloned.');
  }
}
