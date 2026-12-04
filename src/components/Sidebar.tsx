import { useId, useState } from 'react';
import ProjectActions from './ProjectActions';
import RevisionActions from './RevisionActions';
import type { Selection } from '../lib/selection';
import type { ProjectSummary, RevisionRow } from '../services/projects';

type Props = {
  projects: ProjectSummary[];
  /** Every revision of every project and the Unfiled ones, newest first. */
  rows: RevisionRow[];
  selection: Selection;
  onSelect: (selection: Selection) => void;
  /** After a rename or a move, so the lists are read again. */
  onChanged: () => void;
  onDeleted: (what: { revisionId?: number; projectId?: number }) => void;
  onCloned: (newProjectId: number) => void;
};

const UNFILED = 'unfiled';
const nameOf = (row: RevisionRow) => row.label?.trim() || `Revision #${row.revision_id}`;
const scoreOf = (row: RevisionRow) =>
  row.overall === null ? 'no score' : `${row.overall.toFixed(1)} / 5`;
/** Lower case with the accents taken off, so "teorico" finds "Teórico" and the other way round. */
const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const same = (text: string | null, query: string) => plain(text ?? '').includes(query);
const countOf = (n: number) => `${n} ${n === 1 ? 'revision' : 'revisions'}`;

/** The key of the group a selection lives in, so that group starts open. */
function groupOf(selection: Selection, rows: RevisionRow[]): string | null {
  if (selection.kind === 'project') return `p${selection.id}`;
  if (selection.kind === 'revision') {
    const row = rows.find((r) => r.revision_id === selection.id);
    if (!row) return null;
    return row.project_id === null ? UNFILED : `p${row.project_id}`;
  }
  return null;
}

/** The project a new evaluation starts with: the one that is open, else none (Unfiled). */
function openProject(selection: Selection, rows: RevisionRow[]): number | null {
  if (selection.kind === 'new') return selection.projectId;
  if (selection.kind === 'project') return selection.id;
  if (selection.kind === 'revision') {
    return rows.find((r) => r.revision_id === selection.id)?.project_id ?? null;
  }
  return null;
}

function Chevron({ open }: { open: boolean }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 12 12"
      className={`h-3 w-3 shrink-0 transition-transform ${open ? 'rotate-90' : ''}`}
    >
      <path d="M4 2l4 4-4 4" fill="none" stroke="currentColor" strokeWidth="1.5" />
    </svg>
  );
}

/**
 * The tree on the left: a search, "New evaluation", the Unfiled group, the projects with their
 * revisions, and Settings. Only the group of the open item starts open; a search opens the
 * groups that hold a match.
 */
export default function Sidebar({
  projects,
  rows,
  selection,
  onSelect,
  onChanged,
  onDeleted,
  onCloned,
}: Props) {
  const searchId = useId();
  const [query, setQuery] = useState('');
  const open = groupOf(selection, rows);
  // What the person opened or closed by hand, and (apart) while a search is shown.
  const [manual, setManual] = useState<Record<string, boolean>>(open ? { [open]: true } : {});
  const [searchManual, setSearchManual] = useState<Record<string, boolean>>({});
  // A group that was opened by choosing something in it stays open after the next choice.
  const [seen, setSeen] = useState(open);
  if (open !== seen) {
    setSeen(open);
    if (open) setManual((now) => ({ ...now, [open]: true }));
  }

  const q = plain(query.trim());
  const matches = (row: RevisionRow) => same(nameOf(row), q) || same(row.file_name, q);

  const byProject = new Map<string, RevisionRow[]>();
  for (const row of rows) {
    const key = row.project_id === null ? UNFILED : `p${row.project_id}`;
    byProject.set(key, [...(byProject.get(key) ?? []), row]);
  }

  const newestFirst = [...projects].sort(
    (a, b) => b.created_at.localeCompare(a.created_at) || b.id - a.id,
  );
  const groups = [
    { key: UNFILED, name: 'Unfiled', project: null as ProjectSummary | null },
    ...newestFirst.map((project) => ({ key: `p${project.id}`, name: project.name, project })),
  ].map((group) => {
    const own = byProject.get(group.key) ?? [];
    const hits = own.filter(matches);
    const named = same(group.name, q);
    const visible = q === '' || named || hits.length > 0;
    const shown = q === '' || hits.length === 0 ? own : hits;
    const isOpen =
      q === ''
        ? (manual[group.key] ?? group.key === open)
        : (searchManual[group.key] ?? hits.length > 0);
    return { ...group, own, shown, visible, isOpen };
  });
  const anyVisible = groups.some((g) => g.visible);

  function toggle(key: string, now: boolean) {
    if (q === '') setManual((m) => ({ ...m, [key]: !now }));
    else setSearchManual((m) => ({ ...m, [key]: !now }));
  }

  const current = (is: boolean) => (is ? ('page' as const) : undefined);
  const flat = 'rounded px-2 py-1 text-left text-sm hover:bg-muted';

  return (
    <nav
      aria-label="Projects and revisions"
      className="flex h-full w-72 shrink-0 flex-col gap-3 border-r border-border p-3"
    >
      <div className="flex flex-col gap-2">
        <button
          type="button"
          aria-current={current(selection.kind === 'new')}
          onClick={() => onSelect({ kind: 'new', projectId: openProject(selection, rows) })}
          className="rounded-md bg-primary px-3 py-2 text-sm font-medium text-white"
        >
          New evaluation
        </button>
        <label htmlFor={searchId} className="sr-only">
          Search projects and revisions
        </label>
        <input
          id={searchId}
          type="search"
          placeholder="Search"
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            // Each search starts from what it finds, not from the last search's toggles.
            setSearchManual({});
          }}
          className="rounded border border-border px-2 py-1 text-sm"
        />
      </div>

      <div className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto">
        {!anyVisible && (
          <p role="status" className="px-2 text-sm text-muted-foreground">
            Nothing matches “{query.trim()}”.
          </p>
        )}
        {groups
          .filter((g) => g.visible)
          .map((group) => {
            const listId = `${searchId}-${group.key}`;
            return (
              <div key={group.key} className="flex flex-col">
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    aria-expanded={group.isOpen}
                    aria-controls={listId}
                    aria-label={`${group.name}, ${countOf(group.own.length)}`}
                    onClick={() => toggle(group.key, group.isOpen)}
                    className={`${flat} flex min-w-0 flex-1 items-center gap-2 font-medium`}
                  >
                    <Chevron open={group.isOpen} />
                    <span className="truncate">{group.name}</span>
                    <span className="ml-auto text-xs text-muted-foreground">
                      {group.own.length}
                    </span>
                  </button>
                  {group.project && (
                    <>
                      <button
                        type="button"
                        aria-label={`Open the overview of ${group.project.name}`}
                        aria-current={current(
                          selection.kind === 'project' && selection.id === group.project.id,
                        )}
                        onClick={() => onSelect({ kind: 'project', id: group.project!.id })}
                        className="rounded border border-border px-2 py-0.5 text-xs"
                      >
                        Overview
                      </button>
                      <ProjectActions
                        project={group.project}
                        variant="menu"
                        onChanged={onChanged}
                        onDeleted={() => onDeleted({ projectId: group.project!.id })}
                        onCloned={onCloned}
                      />
                    </>
                  )}
                </div>
                {group.isOpen && (
                  <ul id={listId} className="ml-4 flex flex-col gap-0.5">
                    {group.shown.length === 0 && (
                      <li className="px-2 py-1 text-sm text-muted-foreground">
                        {group.key === UNFILED ? 'No unfiled revisions.' : 'No revisions yet.'}
                      </li>
                    )}
                    {group.shown.map((row) => (
                      <li key={row.revision_id} className="flex flex-wrap items-center gap-1">
                        <button
                          type="button"
                          aria-label={`${nameOf(row)}, ${row.created_at.slice(0, 10)}, ${scoreOf(row)}`}
                          aria-current={current(
                            selection.kind === 'revision' && selection.id === row.revision_id,
                          )}
                          onClick={() => onSelect({ kind: 'revision', id: row.revision_id })}
                          className={`${flat} flex min-w-0 flex-1 flex-col ${
                            selection.kind === 'revision' && selection.id === row.revision_id
                              ? 'bg-muted font-medium'
                              : ''
                          }`}
                        >
                          <span className="truncate">{nameOf(row)}</span>
                          <span className="text-xs text-muted-foreground">
                            {row.created_at.slice(0, 10)} · {scoreOf(row)}
                          </span>
                        </button>
                        <RevisionActions
                          revision={{
                            id: row.revision_id,
                            label: row.label,
                            projectId: row.project_id,
                          }}
                          projects={projects}
                          variant="menu"
                          onChanged={onChanged}
                          onDeleted={() => onDeleted({ revisionId: row.revision_id })}
                          onCompare={
                            row.project_id === null
                              ? undefined
                              : () =>
                                  onSelect({
                                    kind: 'revision',
                                    id: row.revision_id,
                                    tab: 'compare',
                                  })
                          }
                        />
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            );
          })}
      </div>

      <button
        type="button"
        aria-current={current(selection.kind === 'settings')}
        onClick={() => onSelect({ kind: 'settings' })}
        className={`${flat} border-t border-border pt-2`}
      >
        Settings
      </button>
    </nav>
  );
}
