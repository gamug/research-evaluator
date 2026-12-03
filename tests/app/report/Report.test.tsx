import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import Report, { priorityOf, verdictOf } from '../../../src/report/Report';
import { reportStrings } from '../../../src/report/strings';
import type { EvaluationPayload, StepPayload } from '../../../src/types/evaluation';
import { STEPS, type StepKey } from '../../../src/types/progress';

afterEach(cleanup);

const scored = (step: StepKey, score: number): StepPayload => ({
  step,
  result: {
    score,
    justification: `why ${step}`,
    evidence: [`quote of ${step}`],
    recommendations: [`improve ${step}`],
  },
  error: null,
  not_found: false,
});

const metrics = {
  pages: 12,
  sections: 6,
  words: 5400,
  paragraphs: 80,
  tables: 2,
  figures: 1,
  citations: 20,
  references: 18,
  avg_paragraph_words: 67,
  headings: 9,
  approximate: false,
};

function payload(over: Partial<EvaluationPayload> = {}): EvaluationPayload {
  const scores: Record<StepKey, number> = {
    problem: 5,
    objectives: 4,
    literature: 3,
    methodology: 2,
    results: 4,
    conclusions: 4,
    consistency: 3,
  };
  return {
    overall: 3.6,
    steps: STEPS.map((step) => scored(step, scores[step])),
    metrics,
    language: 'en',
    ...over,
  };
}

const renderReport = (p: EvaluationPayload) =>
  render(
    <Report payload={p} fileName="thesis.docx" generatedOn="3 Dec 2026" provider="DeepSeek" />,
  );

test('report_contains_every_prd_section', () => {
  renderReport(payload());
  const headings = screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent);
  expect(headings).toEqual([
    'Executive summary',
    'Metrics dashboard',
    'Evaluation matrix',
    'Detailed assessments',
    'Improvement opportunities by priority',
    'Final recommendation',
  ]);
  // The cover comes first and carries the file, the date and the overall score.
  const cover = within(screen.getByLabelText('Cover'));
  expect(cover.getByText('Research evaluation report')).toBeTruthy();
  expect(cover.getByText('thesis.docx')).toBeTruthy();
  expect(cover.getByText('3.6 / 5')).toBeTruthy();
  expect(cover.getByText(/3 Dec 2026/)).toBeTruthy();
  expect(cover.getByText('Assessments written by DeepSeek')).toBeTruthy();
});

test('the_summary_names_the_strongest_and_weakest_steps', () => {
  renderReport(payload());
  const summary = screen.getByRole('region', { name: 'Executive summary' }).textContent ?? '';
  expect(summary).toContain('3.6 out of 5');
  expect(summary).toContain('strongest step is Problem (5 / 5)');
  expect(summary).toContain('weakest step is Methodology (2 / 5)');
});

test('the_matrix_has_one_row_per_step_and_the_assessments_one_block_per_scored_step', () => {
  renderReport(payload());
  expect(document.querySelectorAll('tbody tr')).toHaveLength(7);
  expect(document.querySelectorAll('.report-assessment')).toHaveLength(7);
  expect(screen.getByText('quote of problem')).toBeTruthy();
});

test('improvements_are_grouped_by_priority_with_the_weakest_first', () => {
  renderReport(payload());
  const high = within(document.querySelector('[data-priority="high"]') as HTMLElement);
  expect(high.getByText(/improve methodology/)).toBeTruthy();
  const medium = within(document.querySelector('[data-priority="medium"]') as HTMLElement);
  const order = medium.getAllByRole('listitem').map((li) => li.textContent);
  expect(order[0]).toContain('improve literature');
  expect(document.querySelector('[data-priority="low"]')).toBeTruthy();
});

test('priority_and_verdict_follow_the_scores', () => {
  expect(priorityOf(2.5)).toBe('high');
  expect(priorityOf(3.9)).toBe('medium');
  expect(priorityOf(4)).toBe('low');
  const t = reportStrings('en');
  expect(verdictOf(4.5, t)).toBe(t.verdicts.ready);
  expect(verdictOf(3.5, t)).toBe(t.verdicts.minor);
  expect(verdictOf(2.5, t)).toBe(t.verdicts.major);
  expect(verdictOf(1, t)).toBe(t.verdicts.rework);
});

test('the_report_lists_excluded_sections_and_labels_pdf_metrics_approximate', () => {
  const steps = STEPS.map((step) =>
    step === 'literature'
      ? { step, result: null, error: 'Not found', not_found: true }
      : scored(step, 4),
  );
  renderReport(payload({ steps, metrics: { ...metrics, approximate: true } }));
  expect(screen.getByText(/left out of the score: Literature review/)).toBeTruthy();
  expect(screen.getByText(/approximate\./)).toBeTruthy();
  expect(screen.getAllByText(/\(approximate\)/).length).toBeGreaterThanOrEqual(6);
  expect(document.querySelectorAll('.report-assessment')).toHaveLength(6);
});

test('a_spanish_evaluation_gives_a_spanish_report', () => {
  renderReport(payload({ language: 'es' }));
  const text = document.body.textContent ?? '';
  expect(text).toContain('Resumen ejecutivo');
  expect(text).toContain('Recomendación final');
  expect(text).toContain('Revisión de literatura');
  expect(text).not.toContain('Executive summary');
  expect(document.querySelector('article')?.getAttribute('lang')).toBe('es');
});

test('the_report_names_the_provider_in_its_closing_note', () => {
  renderReport(payload());
  expect(screen.getByText(/written by DeepSeek; its scores are estimates/)).toBeTruthy();
});

test('a_report_without_recommendations_says_so', () => {
  const steps = STEPS.map((step) => ({
    ...scored(step, 4),
    result: { score: 4, justification: 'j', evidence: [], recommendations: [] },
  }));
  renderReport(payload({ steps }));
  expect(screen.getByText('The evaluation made no recommendations.')).toBeTruthy();
});
