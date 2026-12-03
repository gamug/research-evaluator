import { useCallback, useEffect, useState } from 'react';
import Results from './Results';
import CompareView from '../components/CompareView';
import Timeline from '../components/Timeline';
import type { EvaluationPayload } from '../types/evaluation';
import {
  deleteRevision,
  getRevision,
  listProjects,
  projectTimeline,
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

  // One chosen revision shows its evaluation; a third choice drops the oldest choice.
  const toggle = (id: number) => {
    setComparing(null);
    setConfirmDelete(false);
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
    (active: () => boolean = () => true) =>
      Promise.all([listProjects(), projectTimeline(projectId)])
        .then(([projects, timeline]) => {
          if (!active()) return;
          setProject(projects.find((p) => p.id === projectId) ?? null);
          setPoints(timeline);
        })
        .catch(
          (reason) => active() && setError(messageOf(reason, 'The project could not be loaded.')),
        ),
    [projectId],
  );

  useEffect(() => {
    let live = true;
    void load(() => live);
    return () => {
      live = false;
    };
  }, [load]);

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
              {shown && <Results payload={shown} embedded />}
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
