import { useState } from 'react';
import { useEvaluationProgress } from '../hooks/useEvaluationProgress';
import { cancelEvaluation } from '../services/evaluation';
import { STEPS, STEP_LABELS, type StepStatus } from '../types/progress';

const STATUS_TEXT: Record<StepStatus | 'waiting', string> = {
  waiting: 'Waiting',
  pending: 'Pending',
  running: 'Running',
  done: 'Done',
  failed: 'Failed',
  cancelled: 'Cancelled',
};

/** The seven steps with their status as the evaluation runs, and a button to stop it. */
export default function EvaluationProgress() {
  const statuses = useEvaluationProgress();
  const [cancelling, setCancelling] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const active = STEPS.some((step) => statuses[step] === 'pending' || statuses[step] === 'running');

  async function onCancel() {
    setCancelling(true);
    setError(null);
    try {
      await cancelEvaluation();
    } catch (reason) {
      setCancelling(false);
      setError(reason instanceof Error ? reason.message : 'The evaluation could not be cancelled.');
    }
  }

  return (
    <section aria-labelledby="progress-title" className="flex flex-col gap-3">
      <h2 id="progress-title" className="text-lg font-semibold">
        Evaluation progress
      </h2>
      <ol className="flex flex-col gap-1 text-sm">
        {STEPS.map((step) => (
          <li key={step} data-step={step} className="flex justify-between gap-4">
            <span>{STEP_LABELS[step]}</span>
            <span>{STATUS_TEXT[statuses[step] ?? 'waiting']}</span>
          </li>
        ))}
      </ol>
      {active && (
        <button
          type="button"
          disabled={cancelling}
          onClick={onCancel}
          className="self-start rounded-md border border-border px-4 py-2 text-sm font-medium disabled:opacity-60"
        >
          {cancelling ? 'Cancelling…' : 'Cancel evaluation'}
        </button>
      )}
      {cancelling && (
        <p role="status" className="text-sm">
          The step already sent to DeepSeek will finish; no further step is sent.
        </p>
      )}
      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
    </section>
  );
}
