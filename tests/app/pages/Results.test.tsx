import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import Results from '../../../src/pages/Results';
import type { EvaluationPayload, StepPayload } from '../../../src/types/evaluation';
import { STEPS } from '../../../src/types/progress';

afterEach(cleanup);

const scored = (step: StepPayload['step'], score: number): StepPayload => ({
  step,
  result: {
    score,
    justification: `why ${step}`,
    evidence: ['quote'],
    recommendations: [`improve ${step}`],
  },
  error: null,
  not_found: false,
});
const missing = (step: StepPayload['step']): StepPayload => ({
  step,
  result: null,
  error: 'Not found',
  not_found: true,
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
  return {
    overall: 4.25,
    steps: STEPS.map((step) => scored(step, 4)),
    metrics,
    language: 'en',
    ...over,
  };
}

test('results_show_the_overall_score_out_of_5', () => {
  render(<Results payload={payload()} />);
  expect(screen.getByLabelText('Overall score').textContent).toBe('4.3 / 5');
});

test('results_show_one_matrix_row_per_step', () => {
  render(<Results payload={payload()} />);
  const rows = document.querySelectorAll('tbody tr');
  expect(rows).toHaveLength(7);
  const first = within(rows[0] as HTMLElement);
  expect(first.getByText('Problem')).toBeTruthy();
  expect(first.getByText('4 / 5')).toBeTruthy();
  expect(first.getByText('why problem')).toBeTruthy();
  expect(first.getByText('improve problem')).toBeTruthy();
  expect(first.getByText('20%')).toBeTruthy();
});

test('results_list_excluded_sections', () => {
  const steps = STEPS.map((step) =>
    step === 'literature' || step === 'methodology' ? missing(step) : scored(step, 3),
  );
  render(<Results payload={payload({ steps })} />);
  const list = within(screen.getByRole('region', { name: 'Sections not found' }));
  expect(list.getAllByRole('listitem').map((li) => li.textContent)).toEqual([
    'Literature review',
    'Methodology',
  ]);
  // The matrix also says so, in the row.
  expect(screen.getAllByText('Not found: left out of the score.')).toHaveLength(2);
});

test('results_without_missing_sections_have_no_excluded_list', () => {
  render(<Results payload={payload()} />);
  expect(screen.queryByRole('region', { name: 'Sections not found' })).toBeNull();
});

test('results_label_pdf_metrics_approximate', () => {
  render(<Results payload={payload({ metrics: { ...metrics, approximate: true } })} />);
  expect(screen.getByText(/are approximate/)).toBeTruthy();
  expect(screen.getAllByText(/\(approximate\)/).length).toBeGreaterThanOrEqual(6);
  // The page count comes from the file, so it is not labelled.
  expect(screen.getByText('12')).toBeTruthy();
});

test('results_do_not_label_docx_metrics_approximate', () => {
  render(<Results payload={payload()} />);
  expect(screen.queryByText(/approximate/)).toBeNull();
});

test('results_without_an_overall_score_say_why', () => {
  render(<Results payload={payload({ overall: null })} />);
  expect(screen.getByLabelText('Overall score').textContent).toBe('No overall score');
  expect(screen.getByText(/no overall score yet/)).toBeTruthy();
});

test('a_failed_step_shows_its_reason_in_the_matrix', () => {
  const steps = STEPS.map((step) =>
    step === 'results'
      ? { step, result: null, error: 'DeepSeek could not be reached right now.', not_found: false }
      : scored(step, 4),
  );
  render(<Results payload={payload({ steps, overall: null })} />);
  expect(screen.getByText('DeepSeek could not be reached right now.')).toBeTruthy();
});

test('the_radar_chart_describes_every_score_for_screen_readers', () => {
  const steps = STEPS.map((step) => (step === 'literature' ? missing(step) : scored(step, 5)));
  render(<Results payload={payload({ steps })} />);
  const label = screen.getByRole('img').getAttribute('aria-label') ?? '';
  expect(label).toContain('Problem: 5 of 5');
  expect(label).toContain('Literature review: no score');
});
