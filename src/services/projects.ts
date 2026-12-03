import { invoke } from '@tauri-apps/api/core';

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
