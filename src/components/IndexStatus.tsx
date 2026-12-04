import { useId } from 'react';
import type { IndexState } from '../services/projects';

type Props = {
  state: IndexState;
  /** Why the indexing failed, when it did. */
  error: string | null;
  onRetry: () => void;
};

/**
 * Where the background indexing of a revision stands. It only reports: nothing else on the page
 * waits for it.
 */
export default function IndexStatus({ state, error, onRetry }: Props) {
  const reasonId = useId();
  if (state === 'none') return null;
  if (state === 'failed') {
    return (
      <span className="flex items-center gap-2">
        <span title={error ?? undefined} className="text-red-700">
          Indexing failed
        </span>
        {error && (
          <span id={reasonId} className="sr-only">
            {error}
          </span>
        )}
        <button
          type="button"
          onClick={onRetry}
          aria-describedby={error ? reasonId : undefined}
          className="rounded-md border border-border px-2 py-0.5 text-xs"
        >
          Retry
        </button>
      </span>
    );
  }
  return (
    <span role="status" className="text-muted-foreground">
      {state === 'ready' ? 'Ready for chat' : 'Indexing…'}
    </span>
  );
}
