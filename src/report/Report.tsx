import RadarChart from '../components/RadarChart';
import ScoreMatrix from '../components/ScoreMatrix';
import type { EvaluationPayload, StepPayload } from '../types/evaluation';
import type { StepKey } from '../types/progress';
import './report.css';
import { reportStrings, type ReportStrings } from './strings';

type Props = {
  payload: EvaluationPayload;
  fileName: string | null;
  /** The date shown on the cover, already formatted. */
  generatedOn: string;
  provider: string;
};

type Scored = StepPayload & { result: NonNullable<StepPayload['result']> };
const hasResult = (step: StepPayload): step is Scored => step.result !== null;

type Priority = 'high' | 'medium' | 'low';

/** A weak step comes first: up to 2.5 is high, below 4 is medium. */
export function priorityOf(score: number): Priority {
  if (score <= 2.5) return 'high';
  return score < 4 ? 'medium' : 'low';
}

/** The closing recommendation, from the overall score. */
export function verdictOf(overall: number, strings: ReportStrings): string {
  if (overall >= 4.5) return strings.verdicts.ready;
  if (overall >= 3.5) return strings.verdicts.minor;
  if (overall >= 2.5) return strings.verdicts.major;
  return strings.verdicts.rework;
}

/**
 * The report, in the order the PRD gives: cover, executive summary, metrics dashboard,
 * evaluation matrix, detailed assessments, improvement opportunities by priority and final
 * recommendation. It is written from the evaluation data alone; nothing here calls the model.
 */
export default function Report({ payload, fileName, generatedOn, provider }: Props) {
  const t = reportStrings(payload.language);
  const label = (step: StepKey) => t.stepLabels[step];
  const scored = payload.steps.filter(hasResult);
  const excluded = payload.steps.filter((step) => step.not_found);
  const ranked = [...scored].sort((a, b) => b.result.score - a.result.score);
  const best = ranked[0];
  // With a single scored step there is no separate weakest one.
  const worst = ranked.length > 1 ? ranked[ranked.length - 1] : undefined;
  const overall = payload.overall === null ? '—' : `${payload.overall.toFixed(1)} / 5`;
  const metrics = payload.metrics;
  const approximate = metrics.approximate;
  const metricCards: [string, string, boolean][] = [
    [t.metricLabels.pages, metrics.pages === null ? t.unknown : String(metrics.pages), false],
    [t.metricLabels.words, String(metrics.words), approximate],
    [t.metricLabels.sections, String(metrics.sections), approximate],
    [t.metricLabels.tables, String(metrics.tables), approximate],
    [t.metricLabels.figures, String(metrics.figures), approximate],
    [t.metricLabels.citations, String(metrics.citations), approximate],
    [t.metricLabels.references, String(metrics.references), approximate],
  ];

  const opportunities = (['high', 'medium', 'low'] as const).map((priority) => ({
    priority,
    items: [...scored]
      .filter((step) => priorityOf(step.result.score) === priority)
      .sort((a, b) => a.result.score - b.result.score)
      .flatMap((step) => step.result.recommendations.map((text) => ({ step: step.step, text }))),
  }));

  return (
    <article className="report" lang={payload.language}>
      <section className="report-cover" aria-label={t.cover}>
        <h1>{t.title}</h1>
        <p>
          {t.evaluatedFile}: <strong>{fileName ?? '—'}</strong>
        </p>
        <p>
          {t.date}: {generatedOn}
        </p>
        <p>{t.overall}</p>
        <p className="report-score">{overall}</p>
        <p>{t.generatedBy(provider)}</p>
      </section>

      <section aria-labelledby="report-summary">
        <h2 id="report-summary">{t.summary}</h2>
        <p>
          {payload.overall !== null && t.summaryScore(payload.overall.toFixed(1))}{' '}
          {best && t.strongest(label(best.step), String(best.result.score))}{' '}
          {worst && t.weakest(label(worst.step), String(worst.result.score))}
        </p>
        {excluded.length > 0 && <p>{t.excluded(excluded.map((s) => label(s.step)).join(', '))}</p>}
      </section>

      <section aria-labelledby="report-metrics">
        <h2 id="report-metrics">{t.metrics}</h2>
        {approximate && <p>{t.approximateNote}</p>}
        <dl className="report-metrics">
          {metricCards.map(([name, value, isApproximate]) => (
            <div key={name} className="report-card">
              <dt>{name}</dt>
              <dd>
                {value}
                {isApproximate && ` (${t.approximateValue})`}
              </dd>
            </div>
          ))}
        </dl>
      </section>

      <section aria-labelledby="report-matrix" className="report-break">
        <h2 id="report-matrix">{t.matrix}</h2>
        <RadarChart
          steps={payload.steps}
          labels={t.stepLabels}
          title={t.radarTitle}
          noScore={t.radarNoScore}
          notAvailable={t.radarNotAvailable}
          outOf={t.outOf}
        />
        <ScoreMatrix steps={payload.steps} text={{ ...t.matrixText, labels: t.stepLabels }} />
      </section>

      <section aria-labelledby="report-assessments" className="report-break">
        <h2 id="report-assessments">{t.assessments}</h2>
        {scored.map(({ step, result }) => (
          <div key={step} className="report-assessment" data-step={step}>
            <h3>
              {label(step)}: {result.score} / 5
            </h3>
            <p>{result.justification}</p>
            {result.evidence.length > 0 && (
              <>
                <p>
                  <strong>{t.evidence}</strong>
                </p>
                <ul className="list-disc pl-5">
                  {result.evidence.map((quote) => (
                    <li key={quote}>{quote}</li>
                  ))}
                </ul>
              </>
            )}
          </div>
        ))}
      </section>

      <section aria-labelledby="report-opportunities">
        <h2 id="report-opportunities">{t.opportunities}</h2>
        {opportunities.every(({ items }) => items.length === 0) && <p>{t.noOpportunities}</p>}
        {opportunities
          .filter(({ items }) => items.length > 0)
          .map(({ priority, items }) => (
            <div key={priority} data-priority={priority}>
              <h3 className={`report-priority-${priority}`}>{t.priorities[priority]}</h3>
              <ul className="list-disc pl-5">
                {items.map(({ step, text }) => (
                  <li key={`${step}-${text}`}>
                    <strong>{label(step)}:</strong> {text}
                  </li>
                ))}
              </ul>
            </div>
          ))}
      </section>

      <section aria-labelledby="report-recommendation">
        <h2 id="report-recommendation">{t.recommendation}</h2>
        {payload.overall !== null && <p>{verdictOf(payload.overall, t)}</p>}
        <p>{t.disclaimer(provider)}</p>
      </section>
    </article>
  );
}
