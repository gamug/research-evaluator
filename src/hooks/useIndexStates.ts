import { useCallback, useEffect, useRef, useState } from 'react';
import { pickDocument } from '../services/dialogs';
import {
  indexRevisionFromFile,
  listIndexStates,
  onIndexState,
  retryIndex,
  type RevisionIndex,
} from '../services/projects';

const messageOf = (reason: unknown, fallback: string) =>
  reason instanceof Error ? reason.message : fallback;

/**
 * The index state of every revision of one project (`null` is Unfiled), kept current from the
 * worker's events, with the two actions that start indexing again.
 */
export function useIndexStates(projectId: number | null) {
  const [indexes, setIndexes] = useState<Record<number, RevisionIndex>>({});
  // False until the states were read, and when they could not be: that says nothing about any
  // revision's text, so no revision may be shown as having none.
  const [indexesKnown, setIndexesKnown] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const known = useRef<Set<number>>(new Set());
  // The newest states, for code that runs long after the render that started it.
  const latestIndexes = useRef(indexes);
  useEffect(() => {
    latestIndexes.current = indexes;
  }, [indexes]);
  // The newest event per revision and when it came, so a read that was already out when an event
  // arrived does not put an older state back over it.
  const events = useRef({
    count: 0,
    latest: new Map<number, { at: number; change: RevisionIndex }>(),
  });

  /** Reads the states again; `active` stops a late answer from landing. */
  const load = useCallback(
    (active: () => boolean = () => true) => {
      const startedAt = events.current.count;
      return (
        listIndexStates(projectId)
          .then((states) => {
            if (!active()) return;
            known.current = new Set(states.map((s) => s.revision_id));
            setIndexesKnown(true);
            const merged = Object.fromEntries(states.map((s) => [s.revision_id, s]));
            for (const [id, { at, change }] of events.current.latest) {
              if (at > startedAt && id in merged) merged[id] = change;
            }
            setIndexes(merged);
          })
          // The index state is extra information: without it the revision still opens.
          .catch(() => {
            if (!active()) return;
            known.current = new Set();
            setIndexesKnown(false);
            setIndexes({});
          })
      );
    },
    [projectId],
  );

  useEffect(() => {
    let live = true;
    // Another project's states say nothing about this one's revisions.
    known.current = new Set();
    setIndexes({});
    setIndexesKnown(false);
    setError(null);
    void load(() => live);
    return () => {
      live = false;
    };
  }, [load]);

  // The state of an index follows the worker. A change for a revision this list does not hold yet
  // (it was just saved) means the list is out of date, so it is read again.
  useEffect(() => {
    let live = true;
    let stop: (() => void) | undefined;
    void onIndexState((change) => {
      if (!live) return;
      events.current.count += 1;
      events.current.latest.set(change.revision_id, { at: events.current.count, change });
      if (known.current.has(change.revision_id)) {
        setIndexes((now) => ({ ...now, [change.revision_id]: change }));
      } else {
        void load(() => live);
      }
    }).then((unlisten) => {
      if (live) stop = unlisten;
      else unlisten();
    });
    return () => {
      live = false;
      stop?.();
    };
  }, [load]);

  /**
   * Starts indexing a revision and shows it as started at once, so the button cannot be pressed
   * twice. The worker's own event confirms it; a refusal puts the earlier state back and shows
   * the reason.
   */
  async function startIndexing(revisionId: number, start: () => Promise<void>, fallback: string) {
    setError(null);
    const before = latestIndexes.current[revisionId];
    setIndexes((now) => ({
      ...now,
      [revisionId]: { revision_id: revisionId, state: 'pending', error: null },
    }));
    try {
      await start();
    } catch (reason) {
      setIndexes((now) => {
        const rest = Object.fromEntries(
          Object.entries(now).filter(([id]) => Number(id) !== revisionId),
        );
        return before ? { ...rest, [revisionId]: before } : rest;
      });
      setError(messageOf(reason, fallback));
    }
  }

  const retry = (revisionId: number) =>
    startIndexing(
      revisionId,
      () => retryIndex(revisionId),
      'The indexing could not be started again.',
    );

  /** Asks for the file the revision was made from and indexes it. Cancelling does nothing. */
  async function addText(revisionId: number) {
    setError(null);
    let path: string | null;
    try {
      path = await pickDocument();
    } catch (reason) {
      setError(messageOf(reason, 'The file could not be chosen.'));
      return;
    }
    if (path === null) return;
    const file = path;
    await startIndexing(
      revisionId,
      () => indexRevisionFromFile(revisionId, file),
      'The text could not be added.',
    );
  }

  const reload = useCallback(() => void load(), [load]);

  return { indexes, indexesKnown, error, retry, addText, reload };
}
