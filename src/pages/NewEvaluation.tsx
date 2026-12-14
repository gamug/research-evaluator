import { useEffect, useRef, useState } from 'react';
import CostConfirmDialog from '../components/CostConfirmDialog';
import EvaluationProgress from '../components/EvaluationProgress';
import ExportPanel from '../components/ExportPanel';
import FileDropZone from '../components/FileDropZone';
import OutlineConfirmDialog from '../components/OutlineConfirmDialog';
import OutlineReview from '../components/OutlineReview';
import ScoreMatrix from '../components/ScoreMatrix';
import {
  estimateEvaluation,
  estimateOutline,
  proposeOutline,
  retrySteps,
  startEvaluation,
  type EvaluationEstimate,
  type OutlineEstimate,
  type ProposedHeading,
  type RunReport,
} from '../services/evaluation';
import { createProject, type ProjectSummary } from '../services/projects';
import type { StepKey } from '../types/progress';
import Results from './Results';

/** A file and the headings the user is reviewing for it. */
type Review = { path: string; headings: ProposedHeading[] };

type View =
  | { kind: 'idle' }
  | { kind: 'estimating'; path: string }
  | { kind: 'outline-confirm'; path: string; estimate: OutlineEstimate }
  | { kind: 'proposing' }
  | { kind: 'review'; review: Review }
  | { kind: 'confirm'; path: string; estimate: EvaluationEstimate; review: Review | null }
  | { kind: 'running' }
  | { kind: 'done'; report: RunReport; outlined: boolean };

type Props = {
  projects: ProjectSummary[];
  /** The project open in the sidebar, or null for Unfiled. */
  initialProjectId: number | null;
  /** Called once an evaluation is stored as a revision. */
  onFinished: (result: { revisionId: number; projectId: number | null }) => void;
  /** Called after this screen creates a project, so the sidebar reloads. */
  onProjectsChanged: () => void;
};

const LISTENER_WAIT_MS = 100;
const NEW_PROJECT = 'new';

const messageOf = (reason: unknown, fallback: string) =>
  reason instanceof Error ? reason.message : fallback;

/** What the backend takes: the headings without the sizes shown in the review. */
const outlineOf = (review: Review | null) =>
  review?.headings.map(({ line, kind, title }) => ({ line, kind, title })) ?? null;

/** The failed steps of a run; a section that was not found is not a failure. */
const failedSteps = (report: RunReport): StepKey[] =>
  report.steps.filter((s) => s.result === null && !s.not_found).map((s) => s.step);

export default function NewEvaluation({
  projects,
  initialProjectId,
  onFinished,
  onProjectsChanged,
}: Props) {
  const [view, setView] = useState<View>({ kind: 'idle' });
  const [error, setError] = useState<string | null>(null);
  const [projectId, setProjectId] = useState<number | null>(initialProjectId);
  const [label, setLabel] = useState('');
  const [useOutline, setUseOutline] = useState(false);
  // The last file chosen, so the AI outline can be asked for it without choosing it again.
  const lastPath = useRef('');
  // Projects created here, shown before the parent has reloaded its list.
  const [made, setMade] = useState<ProjectSummary[]>([]);
  const [naming, setNaming] = useState(false);
  const [newName, setNewName] = useState('');
  const creating = useRef(false);
  const selectRef = useRef<HTMLSelectElement>(null);
  const nameRef = useRef<HTMLInputElement>(null);
  // Set when the name form closes, so the focus goes back to the selector once it is shown.
  const returnFocus = useRef(false);
  const [nameError, setNameError] = useState<string | null>(null);

  useEffect(() => {
    if (naming) nameRef.current?.focus();
    else if (returnFocus.current) {
      returnFocus.current = false;
      selectRef.current?.focus();
    }
  }, [naming]);

  const options = [...projects, ...made.filter((m) => !projects.some((p) => p.id === m.id))];
  // What the selector shows is what is sent: an id that is not in the list counts as Unfiled.
  const chosen = options.some((p) => p.id === projectId) ? projectId : null;
  const sentLabel = chosen === null ? '' : label;

  /** Reports a stored run to the shell; a run that was not stored stays here with its results. */
  function finish(report: RunReport, outlined: boolean) {
    setView({ kind: 'done', report, outlined });
    if (
      report.revision_id !== null &&
      report.revision_id !== undefined &&
      failedSteps(report).length === 0 &&
      report.overall !== null
    ) {
      onFinished({ revisionId: report.revision_id, projectId: chosen });
    }
  }

  /**
   * Shows the progress list, then starts `work`. The short wait lets the progress list register
   * its listener first, so the first events of the run are not missed.
   */
  async function run(work: () => Promise<RunReport>, outlined = false) {
    setView({ kind: 'running' });
    setError(null);
    try {
      await new Promise((resolve) => setTimeout(resolve, LISTENER_WAIT_MS));
      finish(await work(), outlined);
    } catch (reason) {
      setError(messageOf(reason, 'The evaluation could not be completed.'));
      setView({ kind: 'idle' });
    }
  }

  const start = (path: string, confirmed: boolean, review: Review | null) =>
    run(
      () => startEvaluation(path, confirmed, chosen, sentLabel, outlineOf(review)),
      review !== null,
    );

  /** Estimates the evaluation, then starts it or asks first when it is above the cap. */
  async function evaluate(path: string, review: Review | null) {
    setError(null);
    setView({ kind: 'estimating', path });
    try {
      const estimate = await estimateEvaluation(path, chosen, outlineOf(review));
      if (estimate.needs_confirmation) {
        setView({ kind: 'confirm', path, estimate, review });
      } else {
        await start(path, false, review);
      }
    } catch (reason) {
      setError(messageOf(reason, 'The cost could not be estimated.'));
      // A reviewed proposal was paid for, so it is kept.
      setView(review ? { kind: 'review', review } : { kind: 'idle' });
    }
  }

  async function onFile(path: string) {
    lastPath.current = path;
    if (useOutline) await askForOutline(path);
    else await evaluate(path, null);
  }

  /** Estimates the cost of proposing the sections, then asks before anything is sent. */
  async function askForOutline(path: string) {
    setError(null);
    setView({ kind: 'estimating', path });
    try {
      const estimate = await estimateOutline(path, chosen);
      setView({ kind: 'outline-confirm', path, estimate });
    } catch (reason) {
      setError(messageOf(reason, 'The cost could not be estimated.'));
      setView({ kind: 'idle' });
    }
  }

  async function propose(path: string) {
    setView({ kind: 'proposing' });
    try {
      const { entries } = await proposeOutline(path, chosen);
      setView({ kind: 'review', review: { path, headings: entries } });
    } catch (reason) {
      setError(messageOf(reason, 'The sections could not be proposed.'));
      setView({ kind: 'idle' });
    }
  }

  async function create() {
    if (creating.current) return;
    creating.current = true;
    setNameError(null);
    try {
      const id = await createProject(newName);
      const name = newName.trim();
      setMade((current) => [
        ...current,
        {
          id,
          name,
          created_at: '',
          revision_count: 0,
          last_revision_at: null,
          latest_overall: null,
        },
      ]);
      setProjectId(id);
      returnFocus.current = true;
      setNaming(false);
      setNewName('');
      onProjectsChanged();
    } catch (reason) {
      setNameError(messageOf(reason, 'The project could not be created.'));
    } finally {
      creating.current = false;
    }
  }

  if (view.kind === 'outline-confirm') {
    const { path } = view;
    return (
      <OutlineConfirmDialog
        estimate={view.estimate}
        onDecline={() => setView({ kind: 'idle' })}
        onConfirm={() => void propose(path)}
      />
    );
  }

  if (view.kind === 'confirm') {
    const { path, review } = view;
    return (
      <CostConfirmDialog
        estimate={view.estimate}
        onDecline={() => setView(review ? { kind: 'review', review } : { kind: 'idle' })}
        onConfirm={() => void start(path, true, review)}
      />
    );
  }

  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-4 p-8">
      <h1 className="text-3xl font-semibold tracking-tight">New evaluation</h1>
      <p className="text-muted-foreground">
        Evaluate an academic PDF or DOCX section by section and export a report.
      </p>

      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}

      {view.kind === 'idle' && (
        <>
          <div className="flex flex-col gap-2 text-sm">
            <label htmlFor="save-to" className="font-medium">
              Save to
            </label>
            <select
              id="save-to"
              ref={selectRef}
              value={naming ? NEW_PROJECT : (chosen ?? '')}
              onChange={(event) => {
                const value = event.target.value;
                setNameError(null);
                if (value === NEW_PROJECT) {
                  setNaming(true);
                } else {
                  setNaming(false);
                  setProjectId(value === '' ? null : Number(value));
                }
              }}
              className="rounded border border-border px-2 py-1"
            >
              <option value="">Unfiled</option>
              {options.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
              <option value={NEW_PROJECT}>+ New project…</option>
            </select>
            {naming && (
              <form
                className="flex flex-col gap-2"
                onSubmit={(event) => {
                  event.preventDefault();
                  void create();
                }}
              >
                <label className="flex flex-col gap-1 font-medium">
                  Name of the new project
                  <input
                    type="text"
                    ref={nameRef}
                    value={newName}
                    maxLength={120}
                    onChange={(event) => setNewName(event.target.value)}
                    className="rounded border border-border px-2 py-1 font-normal"
                  />
                </label>
                {nameError && (
                  <p role="alert" className="text-red-700">
                    {nameError}
                  </p>
                )}
                <div className="flex gap-2">
                  <button
                    type="submit"
                    className="rounded-md bg-primary px-3 py-1 font-medium text-white"
                  >
                    Create project
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      returnFocus.current = true;
                      setNaming(false);
                      setNameError(null);
                    }}
                    className="rounded-md border border-border px-3 py-1 font-medium"
                  >
                    Cancel
                  </button>
                </div>
              </form>
            )}
            {!naming && chosen !== null && (
              <>
                <label htmlFor="revision-label" className="font-medium">
                  Revision label (optional)
                </label>
                <input
                  id="revision-label"
                  type="text"
                  value={label}
                  maxLength={120}
                  onChange={(event) => setLabel(event.target.value)}
                  placeholder="For example: after advisor comments"
                  className="rounded border border-border px-2 py-1"
                />
              </>
            )}
          </div>
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={useOutline}
              onChange={(event) => setUseOutline(event.target.checked)}
            />
            Let AI propose the sections, and review them first
          </label>
          {/* Hidden while a project is being named, so a file cannot be filed by mistake. */}
          {!naming && <FileDropZone onFile={(path) => void onFile(path)} />}
        </>
      )}
      {view.kind === 'estimating' && <p role="status">Estimating the cost…</p>}
      {view.kind === 'proposing' && <p role="status">Asking DeepSeek for the section headings…</p>}
      {view.kind === 'review' && (
        <OutlineReview
          headings={view.review.headings}
          onChange={(headings) => setView({ kind: 'review', review: { ...view.review, headings } })}
          onEvaluate={() => void evaluate(view.review.path, view.review)}
          onCancel={() => {
            setError(null);
            setView({ kind: 'idle' });
          }}
        />
      )}
      {view.kind === 'running' && <EvaluationProgress />}
      {view.kind === 'done' && (
        <Finished
          report={view.report}
          outlined={view.outlined}
          onUseOutline={() => void askForOutline(lastPath.current)}
          onRetry={(steps) => void run(() => retrySteps(steps))}
          onAnother={() => setView({ kind: 'idle' })}
        />
      )}
    </div>
  );
}

function Finished({
  report,
  outlined,
  onUseOutline,
  onRetry,
  onAnother,
}: {
  report: RunReport;
  /** Whether the run used reviewed headings. */
  outlined: boolean;
  onUseOutline: () => void;
  onRetry: (steps: StepKey[]) => void;
  onAnother: () => void;
}) {
  const failed = failedSteps(report);
  const noSection = report.steps.every((step) => step.not_found);
  return (
    <>
      {report.save_error && (
        <p role="alert" className="text-sm text-red-700">
          {report.save_error}
        </p>
      )}
      {failed.length === 0 && report.overall !== null ? (
        <>
          <Results payload={report} embedded />
          <ExportPanel />
        </>
      ) : noSection ? (
        <section aria-labelledby="incomplete-title" className="flex flex-col gap-3">
          <h2 id="incomplete-title" className="text-lg font-semibold">
            Nothing could be evaluated
          </h2>
          {outlined ? (
            <p className="text-sm">
              None of the headings you kept opens a section that is evaluated. Choose the file again
              with “Let AI propose the sections” turned on, and set at least one heading to a
              section other than Other.
            </p>
          ) : (
            <>
              <p className="text-sm">
                No heading in this file was recognised as a section that is evaluated. The AI can
                propose the sections for you to review; you see what is sent and the cost before
                anything leaves this computer.
              </p>
              <button
                type="button"
                onClick={onUseOutline}
                className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
              >
                Let AI propose the sections
              </button>
            </>
          )}
        </section>
      ) : (
        <section aria-labelledby="incomplete-title" className="flex flex-col gap-3">
          <h2 id="incomplete-title" className="text-lg font-semibold">
            The evaluation is not complete
          </h2>
          <p className="text-sm">
            {failed.length > 0
              ? 'Some steps did not finish. Retry them to get the overall score; the steps that finished are kept.'
              : 'No section of the document could be evaluated.'}
          </p>
          <ScoreMatrix steps={report.steps} />
          {failed.length > 0 && (
            <button
              type="button"
              onClick={() => onRetry(failed)}
              className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
            >
              Retry the failed steps
            </button>
          )}
        </section>
      )}
      <button
        type="button"
        onClick={onAnother}
        className="self-start rounded-md border border-border px-4 py-2 text-sm font-medium"
      >
        Evaluate another file
      </button>
    </>
  );
}
