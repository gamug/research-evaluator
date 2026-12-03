import RadarChart from '../components/RadarChart';
import ScoreMatrix from '../components/ScoreMatrix';
import type { EvaluationPayload, Metrics } from '../types/evaluation';
import { STEP_LABELS } from '../types/progress';

function metricRows(metrics: Metrics): { label: string; value: string; approximate: boolean }[] {
  const approx = metrics.approximate;
  return [
    {
      label: 'Pages',
      value: metrics.pages === null ? 'Unknown' : String(metrics.pages),
      approximate: false,
    },
    { label: 'Words', value: String(metrics.words), approximate: approx },
    { label: 'Sections', value: String(metrics.sections), approximate: approx },
    { label: 'Tables', value: String(metrics.tables), approximate: approx },
    { label: 'Figures', value: String(metrics.figures), approximate: approx },
    { label: 'Citations', value: String(metrics.citations), approximate: approx },
    { label: 'References', value: String(metrics.references), approximate: approx },
  ];
}

/** The result of an evaluation: the overall score, one row per step, a radar chart and metrics. */
export default function Results({
  payload,
  embedded = false,
}: {
  payload: EvaluationPayload;
  /** Inside another page: no page frame of its own. */
  embedded?: boolean;
}) {
  const excluded = payload.steps.filter((step) => step.not_found);
  return (
    <Frame embedded={embedded}>
      {embedded ? (
        <h2 className="text-2xl font-semibold tracking-tight">Evaluation results</h2>
      ) : (
        <h1 className="text-2xl font-semibold tracking-tight">Evaluation results</h1>
      )}
      <p className="text-3xl font-semibold" aria-label="Overall score">
        {payload.overall === null ? 'No overall score' : `${payload.overall.toFixed(1)} / 5`}
      </p>
      {payload.overall === null && (
        <p className="text-sm">
          A step failed or nothing could be scored, so there is no overall score yet.
        </p>
      )}
      <RadarChart steps={payload.steps} />
      <ScoreMatrix steps={payload.steps} />
      {excluded.length > 0 && (
        <section aria-labelledby="excluded-title">
          <h2 id="excluded-title" className="text-lg font-semibold">
            Sections not found
          </h2>
          <p className="text-sm">
            These are left out of the score; the other weights are rescaled.
          </p>
          <ul className="list-disc pl-5 text-sm">
            {excluded.map(({ step }) => (
              <li key={step}>{STEP_LABELS[step]}</li>
            ))}
          </ul>
        </section>
      )}
      <section aria-labelledby="metrics-title">
        <h2 id="metrics-title" className="text-lg font-semibold">
          Document metrics
        </h2>
        {payload.metrics.approximate && (
          <p className="text-sm">
            This is a PDF: the sections, tables, figures, citations and word counts are approximate.
          </p>
        )}
        <dl className="grid grid-cols-2 gap-x-6 gap-y-1 text-sm sm:grid-cols-4">
          {metricRows(payload.metrics).map(({ label, value, approximate }) => (
            <div key={label}>
              <dt className="font-medium">{label}</dt>
              <dd>
                {value}
                {approximate && ' (approximate)'}
              </dd>
            </div>
          ))}
        </dl>
      </section>
    </Frame>
  );
}

function Frame({ embedded, children }: { embedded: boolean; children: React.ReactNode }) {
  return embedded ? (
    <div className="flex flex-col gap-6">{children}</div>
  ) : (
    <main className="mx-auto flex max-w-4xl flex-col gap-6 p-8">{children}</main>
  );
}
