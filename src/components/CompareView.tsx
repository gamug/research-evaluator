import { useEffect, useState } from 'react';
import {
  compareRevisions,
  type Comparison,
  type RevisionRef,
  type SectionChange,
  type StepState,
} from '../services/projects';
import { STEP_LABELS, type StepKey } from '../types/progress';

type Props = {
  /** The older revision first. */
  older: number;
  newer: number;
  onClose: () => void;
};

const nameOf = (ref: RevisionRef) => ref.label?.trim() || `Revision #${ref.revision_id}`;
const stepName = (key: string) => STEP_LABELS[key as StepKey] ?? key;

const SECTION_NAMES: Record<string, string> = {
  problem: 'Problem',
  objectives: 'Objectives',
  literature_review: 'Literature review',
  methodology: 'Methodology',
  results: 'Results',
  conclusions: 'Conclusions',
};
const METRIC_NAMES: Record<string, string> = {
  pages: 'Pages',
  sections: 'Sections',
  words: 'Words',
  paragraphs: 'Paragraphs',
  tables: 'Tables',
  figures: 'Figures',
  citations: 'Citations',
  references: 'References',
  avg_paragraph_words: 'Average words per paragraph',
  headings: 'Headings',
};

const num = (value: number | null) => (value === null ? '—' : String(value));

/** A score change in words and a symbol, so it does not rest on colour alone. */
function scoreChange(delta: number | null): string {
  if (delta === null) return '—';
  if (delta > 0) return `▲ improved +${delta}`;
  if (delta < 0) return `▼ regressed ${delta}`;
  return '= no change';
}

/** A metric change: a direction only, because more is not always better. */
function metricChange(delta: number | null): string {
  if (delta === null) return '—';
  if (delta > 0) return `▲ +${delta}`;
  if (delta < 0) return `▼ ${delta}`;
  return '= same';
}

const STATE_TEXT: Record<StepState, string> = {
  scored: '',
  not_found: 'section not found',
  failed: 'step failed',
  missing: 'not evaluated',
};
const CHANGE_TEXT: Record<SectionChange, string> = {
  changed: 'changed',
  unchanged: 'unchanged',
  added: 'added in the newer revision',
  removed: 'only in the older revision',
};

const side = (score: number | null, state: StepState) =>
  score !== null ? String(score) : STATE_TEXT[state] || '—';

/** Two revisions side by side: what changed in the scores, the metrics and the sections. */
export default function CompareView({ older, newer, onClose }: Props) {
  const [result, setResult] = useState<Comparison | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setResult(null);
    setError(null);
    compareRevisions(older, newer)
      .then((found) => active && setResult(found))
      .catch(
        (reason) =>
          active &&
          setError(
            reason instanceof Error ? reason.message : 'The revisions could not be compared.',
          ),
      );
    return () => {
      active = false;
    };
  }, [older, newer]);

  const changedSections = result?.sections.filter((s) => s.change !== 'unchanged') ?? [];

  return (
    <section aria-labelledby="compare-title" className="flex flex-col gap-3 rounded border p-4">
      <div className="flex items-center gap-3">
        <h2 id="compare-title" className="flex-1 text-lg font-semibold">
          Comparison
        </h2>
        <button type="button" onClick={onClose} className="rounded border px-3 py-1 text-sm">
          Close comparison
        </button>
      </div>
      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
      {!result && !error && <p role="status">Comparing…</p>}
      {result && (
        <>
          <table className="w-full text-sm">
            <thead>
              <tr className="text-left">
                <th scope="col"> </th>
                <th scope="col">
                  Older: {nameOf(result.a)} ({result.a.created_at.slice(0, 10)})
                </th>
                <th scope="col">
                  Newer: {nameOf(result.b)} ({result.b.created_at.slice(0, 10)})
                </th>
                <th scope="col">Change</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <th scope="row" className="text-left">
                  Overall score
                </th>
                <td>{num(result.overall_a)}</td>
                <td>{num(result.overall_b)}</td>
                <td>{scoreChange(result.overall_delta)}</td>
              </tr>
              {result.steps.map((step) => (
                <tr key={step.step}>
                  <th scope="row" className="text-left">
                    {stepName(step.step)}
                  </th>
                  <td>{side(step.a_score, step.a)}</td>
                  <td>{side(step.b_score, step.b)}</td>
                  <td>{scoreChange(step.delta)}</td>
                </tr>
              ))}
            </tbody>
          </table>

          <h3 className="font-medium">Metrics</h3>
          <table className="w-full text-sm">
            <tbody>
              {result.metrics.map((metric) => (
                <tr key={metric.metric}>
                  <th scope="row" className="text-left">
                    {METRIC_NAMES[metric.metric] ?? metric.metric}
                  </th>
                  <td>{num(metric.a)}</td>
                  <td>{num(metric.b)}</td>
                  <td>{metricChange(metric.delta)}</td>
                </tr>
              ))}
            </tbody>
          </table>

          <h3 className="font-medium">Sections that changed</h3>
          {changedSections.length === 0 ? (
            <p className="text-sm">No section changed.</p>
          ) : (
            <ul className="text-sm">
              {changedSections.map((section) => (
                <li key={section.section}>
                  {SECTION_NAMES[section.section] ?? section.section}: {CHANGE_TEXT[section.change]}
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  );
}
