import type { StepKey } from './progress';

export type StepResult = {
  score: number;
  justification: string;
  evidence: string[];
  recommendations: string[];
};

/** One step of a finished evaluation, as the backend reports it. */
export type StepPayload = {
  step: StepKey;
  result: StepResult | null;
  /** A reason that is safe to show, when the step has no result. */
  error: string | null;
  /** The section is not in the document, so the step is left out of the score. */
  not_found: boolean;
};

export type Metrics = {
  pages: number | null;
  sections: number;
  words: number;
  paragraphs: number;
  tables: number;
  figures: number;
  citations: number;
  references: number;
  avg_paragraph_words: number;
  headings: number;
  /** True for a PDF: sections, tables and figures come from text patterns. */
  approximate: boolean;
};

export type EvaluationPayload = {
  /** `null` while a step has failed or when nothing could be scored. */
  overall: number | null;
  steps: StepPayload[];
  metrics: Metrics;
  /** The language the evaluation text is written in: `en` or `es`. */
  language: string;
  /** Why the evaluation could not be saved, when saving failed. */
  save_error?: string | null;
  /** The revision this evaluation was stored as, once it is complete and stored. */
  revision_id?: number | null;
};

/** The rubric weights, as in the skill (they add up to 1). */
export const WEIGHTS: Record<StepKey, number> = {
  problem: 0.2,
  objectives: 0.2,
  literature: 0.1,
  methodology: 0.2,
  results: 0.15,
  conclusions: 0.1,
  consistency: 0.05,
};
