import { useEffect, useState } from 'react';
import Results from './Results';
import CompareView from '../components/CompareView';
import Timeline from '../components/Timeline';
import type { EvaluationPayload } from '../types/evaluation';
import {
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

  // One chosen revision shows its evaluation; a third choice drops the oldest choice.
  const toggle = (id: number) => {
    setComparing(null);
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

  useEffect(() => {
    let active = true;
    Promise.all([listProjects(), projectTimeline(projectId)])
      .then(([projects, timeline]) => {
        if (!active) return;
        setProject(projects.find((p) => p.id === projectId) ?? null);
        setPoints(timeline);
      })
      .catch((reason) => active && setError(messageOf(reason, 'The project could not be loaded.')));
    return () => {
      active = false;
    };
  }, [projectId]);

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
