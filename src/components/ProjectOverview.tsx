import IndexStatus from './IndexStatus';
import ProjectActions from './ProjectActions';
import Timeline from './Timeline';
import { useIndexStates } from '../hooks/useIndexStates';
import type { ProjectSummary, RevisionRow } from '../services/projects';

type Props = {
  project: ProjectSummary;
  /** Revisions the list holds; only those of this project are shown. */
  rows: RevisionRow[];
  onOpenRevision: (revisionId: number) => void;
  onNewEvaluation: (projectId: number) => void;
  onChanged: () => void;
  onDeleted: () => void;
  onCloned: (newId: number) => void;
};

const nameOf = (row: RevisionRow) => row.label?.trim() || `Revision #${row.revision_id}`;

/** One project: its actions, its revisions over time and as a list, and a way to add one. */
export default function ProjectOverview({
  project,
  rows,
  onOpenRevision,
  onNewEvaluation,
  onChanged,
  onDeleted,
  onCloned,
}: Props) {
  const { indexes, indexesKnown, error, retry, addText } = useIndexStates(project.id);
  // Newest first, whatever order the list came in.
  const mine = rows
    .filter((row) => row.project_id === project.id)
    .sort((a, b) => b.created_at.localeCompare(a.created_at) || b.revision_id - a.revision_id);
  const oldestFirst = [...mine].reverse();

  return (
    <section className="flex flex-col gap-4" aria-label={`Project ${project.name}`}>
      <header className="flex flex-col gap-2">
        <h1 className="text-2xl font-semibold tracking-tight">{project.name}</h1>
        <p className="text-sm text-muted-foreground">
          {mine.length} {mine.length === 1 ? 'revision' : 'revisions'}
          {mine[0] && ` · last ${mine[0].created_at.slice(0, 10)}`}
        </p>
        <ProjectActions
          project={project}
          variant="bar"
          onChanged={onChanged}
          onDeleted={onDeleted}
          onCloned={onCloned}
        />
      </header>
      <button
        type="button"
        onClick={() => onNewEvaluation(project.id)}
        className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
      >
        New revision
      </button>
      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
      {mine.length === 0 ? (
        <p className="text-sm">No revisions yet.</p>
      ) : (
        <>
          <Timeline points={oldestFirst} selected={[]} onToggle={onOpenRevision} />
          <ol aria-label="Revisions" className="flex flex-col gap-2">
            {mine.map((row) => (
              <li
                key={row.revision_id}
                className="flex items-center gap-3 rounded border border-border p-3 text-sm"
              >
                <button
                  type="button"
                  onClick={() => onOpenRevision(row.revision_id)}
                  className="flex-1 self-start text-left font-medium underline"
                >
                  {nameOf(row)}
                </button>
                <span className="text-muted-foreground">
                  {row.created_at.slice(0, 10)}
                  {row.file_name && ` · ${row.file_name}`}
                </span>
                <span>{row.overall === null ? 'no score' : `${row.overall.toFixed(1)} / 5`}</span>
                {indexesKnown && (
                  <IndexStatus
                    state={indexes[row.revision_id]?.state ?? 'none'}
                    error={indexes[row.revision_id]?.error ?? null}
                    onRetry={() => void retry(row.revision_id)}
                    onAddText={() => void addText(row.revision_id)}
                    subject={nameOf(row)}
                  />
                )}
              </li>
            ))}
          </ol>
        </>
      )}
    </section>
  );
}
