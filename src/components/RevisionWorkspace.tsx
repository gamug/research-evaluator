import { useEffect, useState, type KeyboardEvent } from 'react';
import Results from '../pages/Results';
import CompareView from './CompareView';
import ExportPanel from './ExportPanel';
import IndexStatus from './IndexStatus';
import RevisionActions from './RevisionActions';
import RevisionChat from './RevisionChat';
import { useIndexStates } from '../hooks/useIndexStates';
import type { EvaluationPayload } from '../types/evaluation';
import { getRevision, type ProjectSummary, type RevisionRow } from '../services/projects';

export type WorkspaceTab = 'report' | 'compare' | 'chat';

type Props = {
  row: RevisionRow;
  /** Revisions the list holds; only those of the same project can be compared. */
  siblings: RevisionRow[];
  projects: ProjectSummary[];
  tab: WorkspaceTab;
  onTab: (tab: WorkspaceTab) => void;
  /** True only for the evaluation that was just run: the PDF export works from its memory. */
  exportable: boolean;
  /** After a rename or a move, so the lists are read again. */
  onChanged: () => void;
  onDeleted: () => void;
};

const TABS: { id: WorkspaceTab; label: string }[] = [
  { id: 'report', label: 'Report' },
  { id: 'compare', label: 'Compare' },
  { id: 'chat', label: 'Chat' },
];

const nameOf = (row: RevisionRow) => row.label?.trim() || `Revision #${row.revision_id}`;

/** The older revision first: by date, then by number. */
const byAge = (a: RevisionRow, b: RevisionRow) =>
  a.created_at.localeCompare(b.created_at) || a.revision_id - b.revision_id;

/** One revision: its report, a comparison with another revision of its project, and its chat. */
export default function RevisionWorkspace({
  row,
  siblings,
  projects,
  tab,
  onTab,
  exportable,
  onChanged,
  onDeleted,
}: Props) {
  const name = nameOf(row);
  const project = projects.find((p) => p.id === row.project_id);
  const {
    indexes,
    indexesKnown,
    error: indexError,
    retry,
    addText,
  } = useIndexStates(row.project_id);
  const index = indexes[row.revision_id];

  const [shown, setShown] = useState<{ id: number; report: EvaluationPayload } | null>(null);
  const [reportError, setReportError] = useState<string | null>(null);
  // The choice carries the revision it was made for, so it cannot outlive a change of revision.
  const [picked, setPicked] = useState<{ for: number; id: number } | null>(null);

  useEffect(() => {
    setReportError(null);
    let active = true;
    getRevision(row.revision_id)
      .then((report) => active && setShown({ id: row.revision_id, report }))
      .catch(
        (reason) =>
          active &&
          setReportError(
            reason instanceof Error ? reason.message : 'The revision could not be loaded.',
          ),
      );
    return () => {
      active = false;
    };
  }, [row.revision_id]);

  const others = siblings
    .filter((s) => s.project_id === row.project_id && s.revision_id !== row.revision_id)
    .sort(byAge);
  const chosen =
    picked?.for === row.revision_id ? others.find((s) => s.revision_id === picked.id) : undefined;
  const [older, newer] = chosen ? [row, chosen].sort(byAge) : [];

  function onTabKey(event: KeyboardEvent, at: number) {
    const last = TABS.length - 1;
    const next =
      event.key === 'ArrowRight'
        ? (at + 1) % TABS.length
        : event.key === 'ArrowLeft'
          ? (at + last) % TABS.length
          : event.key === 'Home'
            ? 0
            : event.key === 'End'
              ? last
              : null;
    if (next === null) return;
    event.preventDefault();
    const target = TABS[next]!.id;
    onTab(target);
    document.getElementById(`tab-${target}`)?.focus();
  }

  return (
    <section className="flex flex-col gap-4" aria-label={`Revision ${name}`}>
      <header className="flex flex-col gap-2">
        <h1 className="text-2xl font-semibold tracking-tight">{name}</h1>
        <p className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
          <span>
            {row.created_at.slice(0, 10)}
            {row.file_name && ` · ${row.file_name}`}
            {` · ${project ? project.name : 'Unfiled'}`}
          </span>
          {indexesKnown && (
            <IndexStatus
              state={index?.state ?? 'none'}
              error={index?.error ?? null}
              onRetry={() => void retry(row.revision_id)}
              onAddText={() => void addText(row.revision_id)}
              subject={name}
            />
          )}
        </p>
        <RevisionActions
          revision={{ id: row.revision_id, label: row.label, projectId: row.project_id }}
          projects={projects}
          variant="bar"
          onChanged={onChanged}
          onDeleted={onDeleted}
          onCompare={row.project_id === null ? undefined : () => onTab('compare')}
        />
      </header>
      {indexError && (
        <p role="alert" className="text-sm text-red-700">
          {indexError}
        </p>
      )}

      <div role="tablist" aria-label="Revision" className="flex gap-2 border-b">
        {TABS.map(({ id, label }, at) => (
          <button
            key={id}
            type="button"
            role="tab"
            id={`tab-${id}`}
            aria-selected={tab === id}
            aria-controls={`panel-${id}`}
            tabIndex={tab === id ? 0 : -1}
            onClick={() => onTab(id)}
            onKeyDown={(event) => onTabKey(event, at)}
            className={`px-3 py-1 text-sm ${tab === id ? 'border-b-2 border-primary font-medium' : ''}`}
          >
            {label}
          </button>
        ))}
      </div>

      <div role="tabpanel" id="panel-report" aria-labelledby="tab-report" hidden={tab !== 'report'}>
        {reportError && (
          <p role="alert" className="text-sm text-red-700">
            {reportError}
          </p>
        )}
        {shown?.id === row.revision_id && (
          <div className="flex flex-col gap-4">
            <Results payload={shown.report} embedded />
            {exportable && <ExportPanel />}
          </div>
        )}
      </div>

      <div
        role="tabpanel"
        id="panel-compare"
        aria-labelledby="tab-compare"
        hidden={tab !== 'compare'}
        className="flex flex-col gap-3"
      >
        {row.project_id === null ? (
          <p className="text-sm">Move this revision to a project to compare it.</p>
        ) : others.length === 0 ? (
          <p className="text-sm">This project has no other revision to compare with.</p>
        ) : (
          <>
            <label className="flex flex-col gap-1 self-start text-sm font-medium">
              Compare with
              <select
                value={chosen ? String(chosen.revision_id) : ''}
                onChange={(event) =>
                  setPicked(
                    event.target.value
                      ? { for: row.revision_id, id: Number(event.target.value) }
                      : null,
                  )
                }
                className="rounded border border-border px-2 py-1 font-normal"
              >
                <option value="">Choose a revision</option>
                {others.map((s) => (
                  <option key={s.revision_id} value={s.revision_id}>
                    {`${nameOf(s)} · ${s.created_at.slice(0, 10)}`}
                  </option>
                ))}
              </select>
            </label>
            {older && newer && (
              <CompareView
                key={`${older.revision_id}-${newer.revision_id}`}
                older={older.revision_id}
                newer={newer.revision_id}
                onClose={() => setPicked(null)}
              />
            )}
          </>
        )}
      </div>

      <div role="tabpanel" id="panel-chat" aria-labelledby="tab-chat" hidden={tab !== 'chat'}>
        {/* Kept mounted so the conversation survives a look at the report. */}
        <RevisionChat
          key={row.revision_id}
          revisionId={row.revision_id}
          subject={name}
          index={
            indexesKnown ? { state: index?.state ?? 'none', error: index?.error ?? null } : null
          }
          onRetry={() => void retry(row.revision_id)}
          onAddText={() => void addText(row.revision_id)}
        />
      </div>
    </section>
  );
}
