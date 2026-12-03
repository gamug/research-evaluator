import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import Home from '../../../src/pages/Home';
import type { EvaluationPayload, StepPayload } from '../../../src/types/evaluation';
import { STEPS, type StepKey } from '../../../src/types/progress';

const mocks = vi.hoisted(() => ({
  calls: [] as string[],
  inspect: (() => Promise.resolve('pdf')) as (p: string) => Promise<string>,
  estimate: (() => Promise.resolve({})) as (p: string) => Promise<unknown>,
  start: (() => Promise.resolve({})) as (p: string, c: boolean) => Promise<unknown>,
  retry: (() => Promise.resolve({})) as (s: string[]) => Promise<unknown>,
  exportReport: (() => Promise.resolve()) as (f: string, n: string, o: boolean) => Promise<void>,
  listProjects: (() => Promise.resolve([])) as () => Promise<unknown>,
}));

vi.mock('../../../src/services/evaluation', () => ({
  inspectFile: (p: string) => mocks.inspect(p),
  estimateEvaluation: (p: string, projectId: number | null = null) => {
    mocks.calls.push(`estimate ${p}${projectId === null ? '' : ` project=${projectId}`}`);
    return mocks.estimate(p);
  },
  startEvaluation: (p: string, c: boolean, projectId: number | null = null, label = '') => {
    mocks.calls.push(
      `start ${p} ${c}${projectId === null ? '' : ` project=${projectId} label=${label}`}`,
    );
    return mocks.start(p, c);
  },
  retrySteps: (s: string[]) => {
    mocks.calls.push(`retry ${s.join(',')}`);
    return mocks.retry(s);
  },
  exportReport: (f: string, n: string, o: boolean) => {
    mocks.calls.push(`export ${f}|${n}|${String(o)}`);
    return mocks.exportReport(f, n, o);
  },
  cancelEvaluation: () => Promise.resolve(true),
  FILE_EXISTS_MESSAGE: 'The file already exists.',
  defaultReportFolder: () => Promise.resolve('C:\\Docs'),
  suggestReportName: () => Promise.resolve('report_2026_12_03.pdf'),
  checkReportName: (n: string) => Promise.resolve(n.endsWith('.pdf') ? n : `${n}.pdf`),
}));
vi.mock('../../../src/services/projects', () => ({
  listProjects: () => mocks.listProjects(),
}));
vi.mock('../../../src/services/dialogs', () => ({
  pickDocument: () => Promise.resolve(null),
  pickFolder: () => Promise.resolve(null),
}));
vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));
vi.mock('@tauri-apps/api/event', () => ({ listen: () => Promise.resolve(() => {}) }));

const metrics = {
  pages: 1,
  sections: 6,
  words: 10,
  paragraphs: 1,
  tables: 0,
  figures: 0,
  citations: 0,
  references: 0,
  avg_paragraph_words: 10,
  headings: 6,
  approximate: false,
};
const scored = (step: StepKey): StepPayload => ({
  step,
  result: { score: 4, justification: `why ${step}`, evidence: [], recommendations: [] },
  error: null,
  not_found: false,
});
const complete = (): EvaluationPayload => ({
  overall: 4,
  steps: STEPS.map(scored),
  metrics,
  language: 'en',
});
const withFailure = (): EvaluationPayload => ({
  overall: null,
  steps: STEPS.map((step) =>
    step === 'results'
      ? { step, result: null, error: 'DeepSeek could not be reached right now.', not_found: false }
      : scored(step),
  ),
  metrics,
  language: 'en',
});
const estimate = (needs: boolean) => ({
  estimate: { input_tokens: 1000, output_tokens: 100, usd: 0.9, calls: 7, over_limit: [] },
  cap_usd: 0.5,
  needs_confirmation: needs,
});

beforeEach(() => {
  mocks.calls.length = 0;
  mocks.inspect = () => Promise.resolve('pdf');
  mocks.estimate = () => Promise.resolve(estimate(false));
  mocks.start = () => Promise.resolve(complete());
  mocks.retry = () => Promise.resolve(complete());
  mocks.exportReport = () => Promise.resolve();
  mocks.listProjects = () => Promise.resolve([]);
});
afterEach(cleanup);

async function chooseFile(path = 'C:/thesis.pdf') {
  fireEvent.change(screen.getByLabelText('File path'), { target: { value: path } });
  fireEvent.click(screen.getByRole('button', { name: 'Check file' }));
}

test('home_shows_the_application_title', () => {
  render(<Home />);
  expect(screen.getByRole('heading', { name: 'Research Evaluation Assistant' })).toBeTruthy();
});

test('home_shows_the_file_uploader', () => {
  render(<Home />);
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(screen.getByLabelText('File path')).toBeTruthy();
});

test('a_file_below_the_cap_is_evaluated_directly_and_the_results_are_shown', async () => {
  render(<Home />);
  await chooseFile();
  expect(await screen.findByText('Evaluation results', {}, { timeout: 3000 })).toBeTruthy();
  expect(mocks.calls).toEqual(['estimate C:/thesis.pdf', 'start C:/thesis.pdf false']);
  expect(screen.getByLabelText('Overall score').textContent).toBe('4.0 / 5');
  expect(screen.getByRole('button', { name: 'Export PDF' })).toBeTruthy();
});

test('a_file_above_the_cap_asks_first_and_declining_starts_nothing', async () => {
  mocks.estimate = () => Promise.resolve(estimate(true));
  render(<Home />);
  await chooseFile();
  expect(await screen.findByRole('dialog')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(await screen.findByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(mocks.calls).toEqual(['estimate C:/thesis.pdf']);
});

test('confirming_the_cost_starts_the_evaluation_as_confirmed', async () => {
  mocks.estimate = () => Promise.resolve(estimate(true));
  render(<Home />);
  await chooseFile();
  await screen.findByRole('dialog');
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate anyway' }));
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  expect(mocks.calls).toContain('start C:/thesis.pdf true');
});

test('an_invalid_file_shows_its_reason_and_starts_nothing', async () => {
  mocks.inspect = () => Promise.reject(new Error('The file is a scanned document.'));
  render(<Home />);
  await chooseFile();
  expect((await screen.findByRole('alert')).textContent).toContain('scanned');
  expect(mocks.calls).toEqual([]);
});

test('a_failed_step_offers_a_retry_of_only_that_step', async () => {
  mocks.start = () => Promise.resolve(withFailure());
  render(<Home />);
  await chooseFile();
  await screen.findByText('The evaluation is not complete', {}, { timeout: 3000 });
  expect(screen.getByText('DeepSeek could not be reached right now.')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Retry the failed steps' }));
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  expect(mocks.calls).toContain('retry results');
});

test('an_error_from_the_start_returns_to_the_uploader_with_the_reason', async () => {
  mocks.start = () => Promise.reject(new Error('Consent is required: accept the notice.'));
  render(<Home />);
  await chooseFile();
  expect((await screen.findByRole('alert', {}, { timeout: 3000 })).textContent).toContain(
    'Consent is required',
  );
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
});

test('the_report_is_exported_with_the_suggested_name_and_a_failure_is_shown', async () => {
  render(<Home />);
  await chooseFile();
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  await screen.findByText(/Will be saved as: C:\\Docs\\report_2026_12_03.pdf/);
  fireEvent.click(screen.getByRole('button', { name: 'Export PDF' }));
  expect(await screen.findByText(/was saved to C:\\Docs\\report_2026_12_03.pdf/)).toBeTruthy();
  expect(mocks.calls).toContain('export C:\\Docs|report_2026_12_03.pdf|false');

  mocks.exportReport = () => Promise.reject(new Error('The folder C:/out does not exist.'));
  fireEvent.click(screen.getByRole('button', { name: 'Export PDF' }));
  await waitFor(() => expect(screen.getByRole('alert').textContent).toContain('does not exist'));
});

test('evaluating_another_file_returns_to_the_uploader', async () => {
  render(<Home />);
  await chooseFile();
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Evaluate another file' }));
  });
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
});

const projectList = () => [
  {
    id: 7,
    name: 'Thesis',
    created_at: '2026-01-01T00:00:00Z',
    revision_count: 2,
    last_revision_at: '2026-02-01T00:00:00Z',
    latest_overall: 4,
  },
  {
    id: 8,
    name: 'Paper',
    created_at: '2026-01-02T00:00:00Z',
    revision_count: 0,
    last_revision_at: null,
    latest_overall: null,
  },
];

test('no_project_keeps_the_old_flow', async () => {
  mocks.listProjects = () => Promise.resolve(projectList());
  render(<Home />);
  const select = (await screen.findByLabelText('Project')) as HTMLSelectElement;
  expect(select.value).toBe('');
  expect(screen.queryByLabelText('Revision label (optional)')).toBeNull();
  await chooseFile();
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  expect(mocks.calls).toEqual(['estimate C:/thesis.pdf', 'start C:/thesis.pdf false']);
});

test('the_run_uses_the_chosen_project', async () => {
  mocks.listProjects = () => Promise.resolve(projectList());
  render(<Home />);
  await screen.findByRole('option', { name: 'Thesis' });
  fireEvent.change(screen.getByLabelText('Project'), { target: { value: '7' } });
  await chooseFile();
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  expect(mocks.calls[0]).toBe('estimate C:/thesis.pdf project=7');
  expect(mocks.calls[1]).toContain('start C:/thesis.pdf false project=7');
});

test('the_label_is_sent_with_the_run', async () => {
  mocks.listProjects = () => Promise.resolve(projectList());
  mocks.estimate = () => Promise.resolve(estimate(true));
  render(<Home />);
  await screen.findByRole('option', { name: 'Thesis' });
  fireEvent.change(screen.getByLabelText('Project'), { target: { value: '7' } });
  fireEvent.change(screen.getByLabelText('Revision label (optional)'), {
    target: { value: 'after comments' },
  });
  await chooseFile();
  await screen.findByRole('dialog');
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate anyway' }));
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  expect(mocks.calls).toContain('start C:/thesis.pdf true project=7 label=after comments');
});

test('a_duplicate_refusal_is_shown_and_the_project_stays_chosen', async () => {
  mocks.listProjects = () => Promise.resolve(projectList());
  mocks.estimate = () =>
    Promise.reject(new Error('This content is already in revision v1 (2026-03-04).'));
  render(<Home />);
  await screen.findByRole('option', { name: 'Thesis' });
  fireEvent.change(screen.getByLabelText('Project'), { target: { value: '7' } });
  await chooseFile();
  expect((await screen.findByRole('alert')).textContent).toContain('already in revision v1');
  expect((screen.getByLabelText('Project') as HTMLSelectElement).value).toBe('7');
});

test('a_projects_load_failure_is_shown_and_the_flow_still_works', async () => {
  mocks.listProjects = () => Promise.reject(new Error('The projects could not be loaded.'));
  render(<Home />);
  expect((await screen.findByRole('alert')).textContent).toContain('could not be loaded');
  await chooseFile();
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
});
