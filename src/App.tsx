import { useCallback, useEffect, useRef, useState } from 'react';
import ConsentGate from './components/ConsentGate';
import ProjectOverview from './components/ProjectOverview';
import RevisionWorkspace, { type WorkspaceTab } from './components/RevisionWorkspace';
import Sidebar from './components/Sidebar';
import type { Selection } from './lib/selection';
import NewEvaluation from './pages/NewEvaluation';
import Settings from './pages/Settings';
import {
  listProjects,
  listRevisions,
  type ProjectSummary,
  type RevisionRow,
} from './services/projects';

const NEW_EVALUATION: Selection = { kind: 'new', projectId: null };

/** The shell: the sidebar beside one workspace chosen by the selection. */
export default function App() {
  const [selection, setSelection] = useState<Selection>(NEW_EVALUATION);
  // `null` until the first read ends, so no screen reports an empty project it has not read.
  const [projects, setProjects] = useState<ProjectSummary[] | null>(null);
  const [rows, setRows] = useState<RevisionRow[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  // The revision of the last finished run: the PDF export works from its memory only.
  const [exportableId, setExportableId] = useState<number | null>(null);
  const focusCompare = useRef(false);

  const load = useCallback(async () => {
    try {
      const [nextProjects, nextRows] = await Promise.all([listProjects(), listRevisions()]);
      setProjects(nextProjects);
      setRows(nextRows);
      setLoadError(null);
    } catch (reason) {
      // The last good data stays on screen.
      setLoadError(reason instanceof Error ? reason.message : 'The projects could not be loaded.');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  // A selection that points at something no longer in the data falls back to a new evaluation.
  // After a failed load the data may be older than the selection (a run just stored a revision),
  // so nothing is judged until the list loads again.
  useEffect(() => {
    if (!projects || !rows || loadError !== null) return;
    const missing =
      (selection.kind === 'project' && !projects.some((p) => p.id === selection.id)) ||
      (selection.kind === 'revision' && !rows.some((r) => r.revision_id === selection.id)) ||
      (selection.kind === 'new' &&
        selection.projectId !== null &&
        !projects.some((p) => p.id === selection.projectId));
    if (missing) setSelection(NEW_EVALUATION);
  }, [projects, rows, selection, loadError]);

  const tab: WorkspaceTab = selection.kind === 'revision' ? (selection.tab ?? 'report') : 'report';

  // Opening Compare from a header action moves the focus to its picker; a tab keeps its own focus.
  useEffect(() => {
    if (tab !== 'compare' || !focusCompare.current) return;
    focusCompare.current = false;
    if (document.activeElement?.getAttribute('role') === 'tab') return;
    const label = [...document.querySelectorAll('label')].find((l) =>
      l.textContent?.startsWith('Compare with'),
    );
    label?.querySelector('select')?.focus();
  }, [tab, selection]);

  const onTab = (next: WorkspaceTab) => {
    if (selection.kind !== 'revision') return;
    focusCompare.current = next === 'compare';
    setSelection({ kind: 'revision', id: selection.id, tab: next });
  };

  const onDeleted = async (what: { revisionId?: number; projectId?: number }) => {
    const row =
      what.revisionId === undefined
        ? undefined
        : rows?.find((r) => r.revision_id === what.revisionId);
    const open = selection.kind === 'revision' && selection.id === what.revisionId;
    const openProject = selection.kind === 'project' && selection.id === what.projectId;
    if (open) {
      setSelection(
        row?.project_id != null ? { kind: 'project', id: row.project_id } : NEW_EVALUATION,
      );
    } else if (openProject || selection.kind === 'revision') {
      // A deleted project takes its revisions with it, so a revision open inside it goes too.
      const inside =
        selection.kind === 'revision' &&
        what.projectId !== undefined &&
        rows?.find((r) => r.revision_id === selection.id)?.project_id === what.projectId;
      if (openProject || inside) setSelection(NEW_EVALUATION);
    }
    await load();
  };

  const onCloned = async (id: number) => {
    await load();
    setSelection({ kind: 'project', id });
  };

  const openProject = (id: number) => projects?.find((p) => p.id === id);
  const openRow =
    selection.kind === 'revision' ? rows?.find((r) => r.revision_id === selection.id) : undefined;

  return (
    <div className="flex h-screen">
      <Sidebar
        projects={projects ?? []}
        rows={rows ?? []}
        selection={selection}
        onSelect={setSelection}
        onChanged={() => void load()}
        onDeleted={(what) => void onDeleted(what)}
        onCloned={(id) => void onCloned(id)}
      />
      <main className="flex-1 overflow-auto">
        {loadError && (
          <div role="alert" className="m-2 flex items-center gap-2 text-sm text-destructive">
            <span>{loadError}</span>
            <button className="rounded border border-border px-2 py-1" onClick={() => void load()}>
              Load again
            </button>
          </div>
        )}
        {selection.kind === 'new' ? (
          <ConsentGate>
            <NewEvaluation
              key={selection.projectId ?? 'unfiled'}
              projects={projects ?? []}
              initialProjectId={selection.projectId}
              onProjectsChanged={() => void load()}
              onFinished={async ({ revisionId }) => {
                await load();
                setExportableId(revisionId);
                setSelection({ kind: 'revision', id: revisionId, tab: 'report' });
              }}
            />
          </ConsentGate>
        ) : selection.kind === 'project' ? (
          projects && rows && openProject(selection.id) ? (
            <ProjectOverview
              key={selection.id}
              project={openProject(selection.id)!}
              rows={rows}
              onOpenRevision={(id) => setSelection({ kind: 'revision', id, tab: 'report' })}
              onNewEvaluation={(projectId) => setSelection({ kind: 'new', projectId })}
              onChanged={() => void load()}
              onDeleted={() => void onDeleted({ projectId: selection.id })}
              onCloned={(id) => void onCloned(id)}
            />
          ) : null
        ) : selection.kind === 'revision' ? (
          projects && rows && openRow ? (
            <RevisionWorkspace
              key={openRow.revision_id}
              row={openRow}
              siblings={rows}
              projects={projects}
              tab={tab}
              onTab={onTab}
              exportable={exportableId === openRow.revision_id}
              onChanged={() => void load()}
              onDeleted={() => void onDeleted({ revisionId: openRow.revision_id })}
            />
          ) : null
        ) : (
          <Settings />
        )}
      </main>
    </div>
  );
}
