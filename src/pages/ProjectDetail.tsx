import { useCallback, useEffect, useRef, useState } from 'react';
import Results from './Results';
import CompareView from '../components/CompareView';
import IndexStatus from '../components/IndexStatus';
import RevisionChat from '../components/RevisionChat';
import Timeline from '../components/Timeline';
import { pickDocument } from '../services/dialogs';
import type { EvaluationPayload } from '../types/evaluation';
import {
  deleteRevision,
  getRevision,
  indexRevisionFromFile,
  listIndexStates,
  listProjects,
  onIndexState,
  projectTimeline,
  retryIndex,
  type RevisionIndex,
  type ProjectSummary,
  type TimelinePoint,
} from '../services/projects';

type Props = {
  projectId: number;
  onBack: () => void;
  /** Goes to Home with this project chosen. */
  onNewRevision: (projectId: number) => void;
};

const messageOf = (reason: unknown, fallback: string) =>
  reason instanceof Error ? reason.message : fallback;

/** The two chosen revisions, the one with the earlier date first. */
function olderFirst(ids: number[], points: TimelinePoint[]): [number, number] {
  const order = (id: number) => points.findIndex((p) => p.revision_id === id);
  const [first, second] = [...ids].sort((x, y) => order(x) - order(y));
  return [first!, second!];
}

/** One project: its name and its revisions as a list, with a way to add a revision. */
export default function ProjectDetail({ projectId, onBack, onNewRevision }: Props) {
  const [project, setProject] = useState<ProjectSummary | null | undefined>(undefined);
  const [points, setPoints] = useState<TimelinePoint[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState<number[]>([]);
  const [shown, setShown] = useState<EvaluationPayload | null>(null);
  const [comparing, setComparing] = useState<[number, number] | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [tab, setTab] = useState<'evaluation' | 'chat'>('evaluation');
  const [indexes, setIndexes] = useState<Record<number, RevisionIndex>>({});
  // False when the index states could not be read, which says nothing about any revision's text.
  const [indexesKnown, setIndexesKnown] = useState(true);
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

  // One chosen revision shows its evaluation; a third choice drops the oldest choice.
  const toggle = (id: number) => {
    setComparing(null);
    setConfirmDelete(false);
    setTab('evaluation');
    setSelected((now) => (now.includes(id) ? now.filter((n) => n !== id) : [...now, id].slice(-2)));
  };

  useEffect(() => {
    setShown(null);
    const [only, other] = selected;
    if (only === undefined || other !== undefined) return;
    let active = true;
    getRevision(only)
      .then((report) => active && setShown(report))
      .catch(
        (reason) => active && setError(messageOf(reason, 'The revision could not be loaded.')),
      );
    return () => {
      active = false;
    };
  }, [selected]);

  /** Reads the project and its revisions again; `active` stops a late answer from landing. */
  const load = useCallback(
    (active: () => boolean = () => true) => {
      const startedAt = events.current.count;
      return Promise.all([
        listProjects(),
        projectTimeline(projectId),
        // The index state is extra information: without it the history still opens.
        listIndexStates(projectId).catch(() => null),
      ])
        .then(([projects, timeline, states]) => {
          if (!active()) return;
          setProject(projects.find((p) => p.id === projectId) ?? null);
          setPoints(timeline);
          known.current = new Set(timeline.map((p) => p.revision_id));
          setIndexesKnown(states !== null);
          const merged = Object.fromEntries((states ?? []).map((s) => [s.revision_id, s]));
          for (const [id, { at, change }] of events.current.latest) {
            if (at > startedAt && id in merged) merged[id] = change;
          }
          setIndexes(merged);
        })
        .catch(
          (reason) => active() && setError(messageOf(reason, 'The project could not be loaded.')),
        );
    },
    [projectId],
  );

  useEffect(() => {
    let live = true;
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

  const chosen =
    selected.length === 1 ? points.find((p) => p.revision_id === selected[0]) : undefined;

  async function removeRevision(point: TimelinePoint) {
    setConfirmDelete(false);
    setError(null);
    try {
      await deleteRevision(point.revision_id);
      setSelected([]);
      setComparing(null);
      await load();
    } catch (reason) {
      setError(messageOf(reason, 'The revision could not be deleted.'));
    }
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-4 p-8">
      <button type="button" onClick={onBack} className="self-start text-sm underline">
        Back to projects
      </button>
      <h1 className="text-3xl font-semibold tracking-tight">
        {project ? project.name : 'Project'}
      </h1>
      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
      {project === null && !error && <p className="text-sm">This project does not exist.</p>}
      {project && (
        <>
          <button
            type="button"
            onClick={() => onNewRevision(projectId)}
            className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
          >
            New revision
          </button>
          {points.length === 0 ? (
            <p className="text-sm">No revisions yet.</p>
          ) : (
            <>
              <Timeline points={points} selected={selected} onToggle={toggle} />
              <p className="text-sm text-muted-foreground">
                Choose a revision to see its evaluation, or two to compare them.
              </p>
              <button
                type="button"
                disabled={selected.length !== 2}
                onClick={() => selected.length === 2 && setComparing(olderFirst(selected, points))}
                className="self-start rounded-md border border-border px-4 py-2 text-sm font-medium disabled:opacity-50"
              >
                Compare
              </button>
              {chosen && !confirmDelete && (
                <button
                  type="button"
                  onClick={() => setConfirmDelete(true)}
                  className="self-start rounded-md border border-border px-4 py-2 text-sm font-medium"
                >
                  Delete revision
                </button>
              )}
              {chosen && confirmDelete && (
                <div
                  role="alertdialog"
                  aria-label="Delete the revision"
                  className="flex flex-col gap-2"
                >
                  <p className="text-sm">
                    Delete the revision &quot;
                    {chosen.label?.trim() || `Revision #${chosen.revision_id}`}
                    &quot; of {chosen.created_at.slice(0, 10)} and its stored evaluation? This
                    cannot be undone.
                  </p>
                  <div className="flex gap-2">
                    <button
                      type="button"
                      onClick={() => setConfirmDelete(false)}
                      className="rounded-md border border-border px-3 py-1 text-sm"
                    >
                      Keep it
                    </button>
                    <button
                      type="button"
                      onClick={() => void removeRevision(chosen)}
                      className="rounded-md bg-primary px-3 py-1 text-sm text-white"
                    >
                      Delete
                    </button>
                  </div>
                </div>
              )}
              {comparing && (
                <CompareView
                  older={comparing[0]}
                  newer={comparing[1]}
                  onClose={() => setComparing(null)}
                />
              )}
              {chosen && (
                <div className="flex flex-col gap-3">
                  <div role="tablist" aria-label="Revision" className="flex gap-2 border-b">
                    {(['evaluation', 'chat'] as const).map((name) => (
                      <button
                        key={name}
                        type="button"
                        role="tab"
                        id={`tab-${name}`}
                        aria-selected={tab === name}
                        aria-controls={`panel-${name}`}
                        tabIndex={tab === name ? 0 : -1}
                        onClick={() => setTab(name)}
                        onKeyDown={(event) => {
                          if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
                            event.preventDefault();
                            const next = name === 'evaluation' ? 'chat' : 'evaluation';
                            setTab(next);
                            document.getElementById(`tab-${next}`)?.focus();
                          }
                        }}
                        className={`px-3 py-1 text-sm ${tab === name ? 'border-b-2 border-primary font-medium' : ''}`}
                      >
                        {name === 'evaluation' ? 'Evaluation' : 'Chat'}
                      </button>
                    ))}
                  </div>
                  <div
                    role="tabpanel"
                    id="panel-evaluation"
                    aria-labelledby="tab-evaluation"
                    hidden={tab !== 'evaluation'}
                  >
                    {shown && <Results payload={shown} embedded />}
                  </div>
                  <div
                    role="tabpanel"
                    id="panel-chat"
                    aria-labelledby="tab-chat"
                    hidden={tab !== 'chat'}
                  >
                    {/* Kept mounted so the conversation survives a look at the evaluation. */}
                    <RevisionChat
                      key={chosen.revision_id}
                      revisionId={chosen.revision_id}
                      subject={chosen.label?.trim() || `Revision #${chosen.revision_id}`}
                      index={
                        indexesKnown
                          ? {
                              state: indexes[chosen.revision_id]?.state ?? 'none',
                              error: indexes[chosen.revision_id]?.error ?? null,
                            }
                          : null
                      }
                      onRetry={() => void retry(chosen.revision_id)}
                      onAddText={() => void addText(chosen.revision_id)}
                    />
                  </div>
                </div>
              )}
              <ol aria-label="Revisions" className="flex flex-col gap-2">
                {points.map((point) => (
                  <li
                    key={point.revision_id}
                    className="flex items-center gap-3 rounded border border-border p-3 text-sm"
                  >
                    <span className="flex-1 font-medium">
                      {point.label?.trim() || `Revision #${point.revision_id}`}
                    </span>
                    <span className="text-muted-foreground">
                      {point.created_at.slice(0, 10)}
                      {point.file_name && ` · ${point.file_name}`}
                    </span>
                    <span>
                      {point.overall === null ? 'no score' : `${point.overall.toFixed(1)} / 5`}
                    </span>
                    <IndexStatus
                      state={indexes[point.revision_id]?.state ?? 'none'}
                      error={indexes[point.revision_id]?.error ?? null}
                      onRetry={() => void retry(point.revision_id)}
                      onAddText={() => void addText(point.revision_id)}
                      subject={point.label?.trim() || `Revision #${point.revision_id}`}
                    />
                  </li>
                ))}
              </ol>
            </>
          )}
        </>
      )}
    </main>
  );
}
