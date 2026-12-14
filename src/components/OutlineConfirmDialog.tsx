import { useEffect, useRef } from 'react';
import type { OutlineEstimate } from '../services/evaluation';

type Props = {
  estimate: OutlineEstimate;
  onConfirm: () => void;
  onDecline: () => void;
};

const dollars = (usd: number) => (usd < 0.01 ? 'less than $0.01' : `$${usd.toFixed(2)}`);

/** Says what proposing the sections sends and costs. Nothing is sent until the user confirms. */
export default function OutlineConfirmDialog({ estimate, onConfirm, onDecline }: Props) {
  const decline = useRef<HTMLButtonElement>(null);
  // Focus the safe choice, so a stray Enter key does not send the document.
  useEffect(() => {
    decline.current?.focus();
  }, []);

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="outline-title"
      className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-4 p-8"
    >
      <h2 id="outline-title" className="text-xl font-semibold tracking-tight">
        Send the document to propose its sections?
      </h2>
      <p className="text-sm">
        The first 60 characters of each line, up to the reference list, are sent to DeepSeek. For
        most lines that is the whole line, so nearly the whole text is sent at once.
      </p>
      <p className="text-sm">
        Estimated cost of this step: <strong>{dollars(estimate.usd)}</strong> (from about{' '}
        {estimate.input_tokens.toLocaleString('en-US')} input tokens). The evaluation is paid on top
        of it.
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
          Send and propose sections
        </button>
      </div>
    </div>
  );
}
