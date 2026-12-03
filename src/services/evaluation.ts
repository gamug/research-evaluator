import { invoke } from '@tauri-apps/api/core';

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

/** Estimates the cost of evaluating a file. Nothing is sent to the model. */
export async function estimateEvaluation(path: string): Promise<EvaluationEstimate> {
  try {
    return await invoke<EvaluationEstimate>('estimate_evaluation', { path });
  } catch (reason) {
    throw reasonOf(reason, 'The cost could not be estimated.');
  }
}
