import { useState } from 'react';
import CostConfirmDialog from '../components/CostConfirmDialog';
import EvaluationProgress from '../components/EvaluationProgress';
import ExportPanel from '../components/ExportPanel';
import FileDropZone from '../components/FileDropZone';
import ProjectPicker from '../components/ProjectPicker';
import ScoreMatrix from '../components/ScoreMatrix';
import {
  estimateEvaluation,
  retrySteps,
  startEvaluation,
  type EvaluationEstimate,
  type RunReport,
} from '../services/evaluation';
import type { StepKey } from '../types/progress';
import Results from './Results';

type View =
  | { kind: 'idle' }
  | { kind: 'estimating'; path: string }
  | { kind: 'confirm'; path: string; estimate: EvaluationEstimate }
  | { kind: 'running' }
  | { kind: 'done'; report: RunReport };

const LISTENER_WAIT_MS = 100;

const messageOf = (reason: unknown, fallback: string) =>
  reason instanceof Error ? reason.message : fallback;

/** The failed steps of a run; a section that was not found is not a failure. */
const failedSteps = (report: RunReport): StepKey[] =>
  report.steps.filter((s) => s.result === null && !s.not_found).map((s) => s.step);

export default function Home({ initialProjectId = null }: { initialProjectId?: number | null }) {
  const [view, setView] = useState<View>({ kind: 'idle' });
  const [error, setError] = useState<string | null>(null);
  const [projectId, setProjectId] = useState<number | null>(initialProjectId);
  const [label, setLabel] = useState('');

  /**
   * Shows the progress list, then starts `work`. The short wait lets the progress list register
   * its listener first, so the first events of the run are not missed.
   */
  async function run(work: () => Promise<RunReport>) {
    setView({ kind: 'running' });
    setError(null);
    try {
      await new Promise((resolve) => setTimeout(resolve, LISTENER_WAIT_MS));
      setView({ kind: 'done', report: await work() });
    } catch (reason) {
      setError(messageOf(reason, 'The evaluation could not be completed.'));
      setView({ kind: 'idle' });
    }
  }

  async function onFile(path: string) {
    setError(null);
    setView({ kind: 'estimating', path });
    try {
      const estimate = await estimateEvaluation(path, projectId);
      if (estimate.needs_confirmation) {
        setView({ kind: 'confirm', path, estimate });
      } else {
        await run(() => startEvaluation(path, false, projectId, label));
      }
    } catch (reason) {
      setError(messageOf(reason, 'The cost could not be estimated.'));
      setView({ kind: 'idle' });
    }
  }

  if (view.kind === 'confirm') {
    const { path } = view;
    return (
      <CostConfirmDialog
        estimate={view.estimate}
        onDecline={() => setView({ kind: 'idle' })}
        onConfirm={() => void run(() => startEvaluation(path, true, projectId, label))}
      />
    );
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-4 p-8">
      <h1 className="text-3xl font-semibold tracking-tight">Research Evaluation Assistant</h1>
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
          <ProjectPicker
            projectId={projectId}
            label={label}
            onProject={setProjectId}
            onLabel={setLabel}
          />
          <FileDropZone onFile={(path) => void onFile(path)} />
        </>
      )}
      {view.kind === 'estimating' && <p role="status">Estimating the cost…</p>}
      {view.kind === 'running' && <EvaluationProgress />}
      {view.kind === 'done' && (
        <Finished
          report={view.report}
          onRetry={(steps) => void run(() => retrySteps(steps))}
          onAnother={() => setView({ kind: 'idle' })}
        />
      )}
    </main>
  );
}

function Finished({
  report,
  onRetry,
  onAnother,
}: {
  report: RunReport;
  onRetry: (steps: StepKey[]) => void;
  onAnother: () => void;
}) {
  const failed = failedSteps(report);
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
