import { useEffect, useRef } from 'react';
import type { EvaluationEstimate } from '../services/evaluation';

type Props = {
  estimate: EvaluationEstimate;
  onConfirm: () => void;
  onDecline: () => void;
};

const dollars = (usd: number) => `$${usd.toFixed(2)}`;

/** Shown when the estimated cost is above the cap. Nothing is sent until the user confirms. */
export default function CostConfirmDialog({ estimate, onConfirm, onDecline }: Props) {
  const decline = useRef<HTMLButtonElement>(null);
  // Focus the safe choice, so a stray Enter key does not spend money.
  useEffect(() => {
    decline.current?.focus();
  }, []);

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="cost-title"
      className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-4 p-8"
    >
      <h2 id="cost-title" className="text-xl font-semibold tracking-tight">
        This evaluation may cost more than your cap
      </h2>
      <p className="text-sm">
        Estimated cost: <strong>{dollars(estimate.estimate.usd)}</strong> (an estimate, from about{' '}
        {estimate.estimate.input_tokens.toLocaleString('en-US')} input tokens in{' '}
        {estimate.estimate.calls} calls). Your cap is {dollars(estimate.cap_usd)}.
      </p>
      <p className="text-sm">
        The real cost can differ, because the text is counted without DeepSeek&apos;s own tokenizer.
        You can change the cap in Settings.
      </p>
      <div className="flex gap-3">
        <button
          ref={decline}
          type="button"
          onClick={onDecline}
          className="rounded-md border border-border px-4 py-2 text-sm font-medium"
        >
          Cancel
        </button>
        <button
          type="button"
          onClick={onConfirm}
          className="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
        >
          Evaluate anyway
        </button>
      </div>
    </div>
  );
}
