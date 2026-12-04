import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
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

/** The revisions of a project, oldest first; `null` lists the Unfiled revisions. */
export async function projectTimeline(projectId: number | null): Promise<TimelinePoint[]> {
  try {
    return await invoke<TimelinePoint[]>('project_timeline', { projectId });
  } catch (reason) {
    throw reasonOf(reason, 'The revisions could not be loaded.');
  }
}

/** One revision as the sidebar lists it: no stored report, only what a row shows. */
export type RevisionRow = {
  revision_id: number;
  /** `null` for a revision that belongs to no project (Unfiled). */
  project_id: number | null;
  created_at: string;
  label: string | null;
  file_name: string | null;
  overall: number | null;
};

/** Every revision of every project and every Unfiled one, newest first. */
export async function listRevisions(): Promise<RevisionRow[]> {
  try {
    return await invoke<RevisionRow[]>('list_revisions');
  } catch (reason) {
    throw reasonOf(reason, 'The revisions could not be loaded.');
  }
}

/** Moves a revision to a project, or to Unfiled with `null`. Rejects with the reason it is refused. */
export async function moveRevision(revisionId: number, projectId: number | null): Promise<void> {
  try {
    await invoke<void>('move_revision', { revisionId, projectId });
  } catch (reason) {
    throw reasonOf(reason, 'The revision could not be moved.');
  }
}

/** Renames a revision; a blank name removes it, so the revision is shown by its number. */
export async function renameRevision(revisionId: number, label: string): Promise<void> {
  try {
    await invoke<void>('rename_revision', { revisionId, label });
  } catch (reason) {
    throw reasonOf(reason, 'The revision could not be renamed.');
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

/** What changed in the text of one section; every delta is the newer minus the older. */
export type SectionDiff = {
  words_a: number;
  words_b: number;
  words_delta: number;
  paragraphs_kept: number;
  paragraphs_added: number;
  paragraphs_removed: number;
  /** The first added paragraphs; the count above is complete. */
  added: string[];
  removed: string[];
  /** True when the section was too long to match in order. */
  approximate: boolean;
};

/** How the findings of one step changed from the older revision to the newer one. */
export type FindingChanges = {
  resolved: string[];
  new: string[];
  remaining: { a: string; b: string }[];
};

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
    findings: FindingChanges;
  }[];
  metrics: { metric: string; a: number | null; b: number | null; delta: number | null }[];
  sections: { section: string; change: SectionChange; diff: SectionDiff | null }[];
  /** Whether the text of both revisions was kept, so the paragraphs can be shown. */
  text_available: boolean;
  /** Why the text changes are missing, when they are. */
  text_note: string | null;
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

/** Where the indexing of a revision stands; `none` for a revision saved before text was kept. */
export type IndexState = 'none' | 'pending' | 'indexing' | 'ready' | 'failed';

export type RevisionIndex = {
  revision_id: number;
  state: IndexState;
  error: string | null;
};

/** The index state of every revision of a project; `null` means the Unfiled revisions. */
export async function listIndexStates(projectId: number | null): Promise<RevisionIndex[]> {
  try {
    return await invoke<RevisionIndex[]>('project_index_state', { projectId });
  } catch (reason) {
    throw reasonOf(reason, 'The index state could not be loaded.');
  }
}

/** Indexes a failed revision again. Rejects when the application no longer holds its text. */
export async function retryIndex(revisionId: number): Promise<void> {
  try {
    await invoke<void>('retry_index', { revisionId });
  } catch (reason) {
    throw reasonOf(reason, 'The indexing could not be started again.');
  }
}

/** Calls `callback` on every change of an index state. Resolves with the function that stops it. */
export function onIndexState(callback: (change: RevisionIndex) => void): Promise<() => void> {
  return listen<RevisionIndex>('index-state', (event) => callback(event.payload));
}

/**
 * Adds the text of an older revision from the file it was made from, and indexes it in the
 * background. Rejects with the reason when the file is not the one the revision came from.
 */
export async function indexRevisionFromFile(revisionId: number, path: string): Promise<void> {
  try {
    await invoke<void>('index_revision_from_file', { revisionId, path });
  } catch (reason) {
    throw reasonOf(reason, 'The text could not be added.');
  }
}

/** The change report of one section, as the model wrote it. */
export type ChangeReport = {
  summary: string;
  improvements: string[];
  regressions: string[];
  open_issues: string[];
};

/** The outcome for one section: its report, or the reason it has none. */
export type SectionReport = {
  section: string;
  report: ChangeReport | null;
  error: string | null;
  /** The language code the report was written in. */
  language: string | null;
  /** The report was already stored, so no call was made. */
  reused: boolean;
};

/** What writing the reports of a comparison will cost, known before anything is sent. */
export type ReportEstimate = {
  sections: string[];
  calls: number;
  reused: number;
  input_tokens: number;
  output_tokens: number;
  usd: number;
};

export type ReportStatus = 'pending' | 'running' | 'done' | 'failed';

/** One change of status while the reports are written; the pair is older first. */
export type ReportProgress = {
  revision_a: number;
  revision_b: number;
  section: string;
  status: ReportStatus;
};

/** What the reports still to be written will cost. Nothing is sent. */
export async function estimateChangeReports(a: number, b: number): Promise<ReportEstimate> {
  try {
    return await invoke<ReportEstimate>('estimate_change_reports', { a, b });
  } catch (reason) {
    throw reasonOf(reason, 'The cost of the reports could not be estimated.');
  }
}

/** The reports already stored for two revisions. Free: no call is made. */
export async function listChangeReports(a: number, b: number): Promise<SectionReport[]> {
  try {
    return await invoke<SectionReport[]>('list_change_reports', { a, b });
  } catch (reason) {
    throw reasonOf(reason, 'The stored reports could not be loaded.');
  }
}

/**
 * Writes the reports that are missing, one call to DeepSeek per changed section. Rejects when
 * `confirmed` is false and there is anything to write.
 */
export async function writeChangeReports(
  a: number,
  b: number,
  confirmed: boolean,
): Promise<SectionReport[]> {
  try {
    return await invoke<SectionReport[]>('write_change_reports', { a, b, confirmed });
  } catch (reason) {
    throw reasonOf(reason, 'The reports could not be written.');
  }
}

/** Calls `callback` on every change of status of a report. Resolves with the function that stops it. */
export function onReportProgress(callback: (change: ReportProgress) => void): Promise<() => void> {
  return listen<ReportProgress>('change-report-progress', (event) => callback(event.payload));
}

/** The answer to a question about a revision, and the sections it used. */
export type Answer = {
  answer: string;
  /** The labels of the sections of the excerpts the answer used. */
  sources: string[];
  /** How many excerpts were sent to DeepSeek; 0 when the answer was given on this computer. */
  excerpts_sent: number;
  /** Whether the question and answer were stored in the revision's chat. */
  saved: boolean;
};

/**
 * Asks a question about a revision. Only the excerpts of it that bear on the question are sent
 * to DeepSeek, and only when `confirmed`; a question the document has nothing on is answered
 * here with no call. Rejects with the reason to show.
 */
export async function askRevision(
  revisionId: number,
  question: string,
  confirmed: boolean,
): Promise<Answer> {
  try {
    return await invoke<Answer>('ask_revision', { revisionId, question, confirmed });
  } catch (reason) {
    throw reasonOf(reason, 'The question could not be answered.');
  }
}

/** One message of the chat of a revision, as it was stored. */
export type ChatMessage = {
  id: number;
  role: 'user' | 'assistant';
  content: string;
  /** The labels of the sections an answer used; empty for a question. */
  sources: string[];
  created_at: string;
};

/** The messages of a revision's chat, oldest first. */
export async function chatHistory(revisionId: number): Promise<ChatMessage[]> {
  try {
    return await invoke<ChatMessage[]>('chat_history', { revisionId });
  } catch (reason) {
    throw reasonOf(reason, 'The earlier messages could not be read.');
  }
}

/** Removes the chat of a revision, after the person has confirmed. Resolves with how many messages there were. */
export async function clearChat(revisionId: number): Promise<number> {
  try {
    return await invoke<number>('clear_chat', { revisionId });
  } catch (reason) {
    throw reasonOf(reason, 'The chat could not be cleared.');
  }
}
