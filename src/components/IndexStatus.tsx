import { useId } from 'react';
import type { IndexState } from '../services/projects';

type Props = {
  state: IndexState;
  /** Why the indexing failed, when it did. */
  error: string | null;
  onRetry: () => void;
  /** Offers to add the text from the revision's file; without it that choice is not shown. */
  onAddText?: () => void;
  /** The revision these buttons act on, so each one has a distinct name in a list. */
  subject?: string;
};

/**
 * Where the background indexing of a revision stands. It only reports: nothing else on the page
 * waits for it.
 */
export default function IndexStatus({ state, error, onRetry, onAddText, subject }: Props) {
  const reasonId = useId();
  const named = (label: string) => (subject ? `${label} (${subject})` : label);
  const addText = onAddText && (
    <button
      type="button"
      onClick={onAddText}
      aria-label={named('Add text from the file…')}
      className="rounded-md border border-border px-2 py-0.5 text-xs"
    >
      Add text from the file…
    </button>
  );
  if (state === 'none') return addText || null;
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
          aria-label={named('Retry')}
          aria-describedby={error ? reasonId : undefined}
          className="rounded-md border border-border px-2 py-0.5 text-xs"
        >
          Retry
        </button>
        {addText}
      </span>
    );
  }
  return (
    <span role="status" className="text-muted-foreground">
      {state === 'ready' ? 'Ready for chat' : 'Indexing…'}
    </span>
  );
}
