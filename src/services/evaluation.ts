import { invoke } from '@tauri-apps/api/core';
import type { EvaluationPayload } from '../types/evaluation';
import type { StepKey } from '../types/progress';

export type FileKind = 'pdf' | 'docx';

/** Checks a file locally. Resolves with its kind, or rejects with the reason it cannot be used. */
export async function inspectFile(path: string): Promise<FileKind> {
  try {
    return await invoke<FileKind>('inspect_file', { path });
  } catch (reason) {
    throw new Error(typeof reason === 'string' ? reason : 'The file could not be checked.');
  }
}

export type CostEstimate = {
  input_tokens: number;
  output_tokens: number;
  usd: number;
  calls: number;
  over_limit: string[];
};

export type EvaluationEstimate = {
  estimate: CostEstimate;
  cap_usd: number;
  needs_confirmation: boolean;
};

function reasonOf(reason: unknown, fallback: string): Error {
  return new Error(typeof reason === 'string' ? reason : fallback);
}

export type SectionKind =
  | 'problem'
  | 'objectives'
  | 'literature_review'
  | 'methodology'
  | 'results'
  | 'conclusions'
  | 'other';

/** A heading chosen for a section: the line of the file it is on, and the line as it reads. */
export type OutlineEntry = { line: number; kind: SectionKind; title: string };

/** A heading the model proposes, with the characters of the section it would open. */
export type ProposedHeading = OutlineEntry & { chars: number };

export type OutlineEstimate = { input_tokens: number; usd: number };

/** Estimates the cost of proposing the sections of a file. Nothing is sent to the model. */
export async function estimateOutline(
  path: string,
  projectId: number | null = null,
): Promise<OutlineEstimate> {
  try {
    return await invoke<OutlineEstimate>('estimate_outline', { path, projectId });
  } catch (reason) {
    throw reasonOf(reason, 'The cost could not be estimated.');
  }
}

/** Sends the line openings of a file to the model and resolves with the headings it proposes. */
export async function proposeOutline(
  path: string,
  projectId: number | null = null,
): Promise<{ entries: ProposedHeading[] }> {
  try {
    return await invoke<{ entries: ProposedHeading[] }>('propose_outline', { path, projectId });
  } catch (reason) {
    throw reasonOf(reason, 'The sections could not be proposed.');
  }
}

/** Estimates the cost of evaluating a file. Nothing is sent to the model. */
export async function estimateEvaluation(
  path: string,
  projectId: number | null = null,
  outline: OutlineEntry[] | null = null,
): Promise<EvaluationEstimate> {
  try {
    return await invoke<EvaluationEstimate>('estimate_evaluation', { path, projectId, outline });
  } catch (reason) {
    throw reasonOf(reason, 'The cost could not be estimated.');
  }
}

/** Stops the evaluation in progress before its next step. Resolves with whether one was going. */
export async function cancelEvaluation(): Promise<boolean> {
  try {
    return await invoke<boolean>('cancel_evaluation');
  } catch (reason) {
    throw reasonOf(reason, 'The evaluation could not be cancelled.');
  }
}

/** What the backend answers when the file exists and replacing it was not agreed. */
export const FILE_EXISTS_MESSAGE = 'The file already exists.';

/**
 * Saves the report of the current evaluation as a PDF named `fileName` in `folder`. The backend
 * adds `.pdf` when it is missing. Rejects with the reason; the reason is `FILE_EXISTS_MESSAGE`
 * when the file exists and `overwrite` is false.
 */
export async function exportReport(
  folder: string,
  fileName: string,
  overwrite: boolean,
): Promise<void> {
  try {
    await invoke<void>('export_report', { folder, fileName, overwrite });
  } catch (reason) {
    throw reasonOf(reason, 'The report could not be exported.');
  }
}

/** The folder reports are offered in (Documents). */
export async function defaultReportFolder(): Promise<string> {
  try {
    return await invoke<string>('default_report_folder');
  } catch (reason) {
    throw reasonOf(reason, 'No default folder is available; choose one.');
  }
}

/** The name as it will be saved (`.pdf` added when missing). Rejects with why it is refused. */
export async function checkReportName(name: string): Promise<string> {
  try {
    return await invoke<string>('check_report_name', { name });
  } catch (reason) {
    throw reasonOf(reason, 'This file name cannot be used.');
  }
}

/** A report name for `date` that is not used yet in `folder`: `report_YYYY_MM_DD.pdf`. */
export async function suggestReportName(folder: string, date: Date): Promise<string> {
  return invoke<string>('suggest_report_name', {
    folder,
    year: date.getFullYear(),
    month: date.getMonth() + 1,
    day: date.getDate(),
  });
}

/** What a finished or stopped run reports, as the backend sends it. */
export type RunReport = EvaluationPayload;

/**
 * Starts the evaluation of the file at `path`. `confirmed` is true when the user accepted a cost
 * above the cap. Resolves when every step has finished, failed or been cancelled.
 */
export async function startEvaluation(
  path: string,
  confirmed: boolean,
  projectId: number | null = null,
  label: string | null = null,
  outline: OutlineEntry[] | null = null,
): Promise<RunReport> {
  try {
    return await invoke<RunReport>('start_evaluation', {
      path,
      confirmed,
      projectId,
      label,
      outline,
    });
  } catch (reason) {
    throw reasonOf(reason, 'The evaluation could not be started.');
  }
}

/** Runs again only the given steps of the current evaluation. */
export async function retrySteps(steps: StepKey[]): Promise<RunReport> {
  try {
    return await invoke<RunReport>('retry_steps', { steps });
  } catch (reason) {
    throw reasonOf(reason, 'The steps could not be retried.');
  }
}
