/** The steps in the order they run, named as the backend names them. */
export const STEPS = [
  'problem',
  'objectives',
  'literature',
  'methodology',
  'results',
  'conclusions',
  'consistency',
] as const;

export type StepKey = (typeof STEPS)[number];

export const STEP_LABELS: Record<StepKey, string> = {
  problem: 'Problem',
  objectives: 'Objectives',
  literature: 'Literature review',
  methodology: 'Methodology',
  results: 'Results',
  conclusions: 'Conclusions',
  consistency: 'Consistency',
};

export type StepStatus = 'pending' | 'running' | 'done' | 'failed' | 'cancelled';

/** The payload of the `evaluation://progress` event. */
export type ProgressEvent = { step: StepKey; status: StepStatus };
