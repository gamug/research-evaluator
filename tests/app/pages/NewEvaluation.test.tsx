import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import NewEvaluation from '../../../src/pages/NewEvaluation';
import type { ProjectSummary } from '../../../src/services/projects';
import type { EvaluationPayload, StepPayload } from '../../../src/types/evaluation';
import { STEPS, type StepKey } from '../../../src/types/progress';

const mocks = vi.hoisted(() => ({
  calls: [] as string[],
  labels: [] as string[],
  outlines: [] as unknown[],
  estimateOutline: (() => Promise.resolve({})) as () => Promise<unknown>,
  propose: (() => Promise.resolve({})) as () => Promise<unknown>,
  inspect: (() => Promise.resolve('pdf')) as (p: string) => Promise<string>,
  estimate: (() => Promise.resolve({})) as (p: string) => Promise<unknown>,
  start: (() => Promise.resolve({})) as (p: string, c: boolean) => Promise<unknown>,
  retry: (() => Promise.resolve({})) as (s: string[]) => Promise<unknown>,
  exportReport: (() => Promise.resolve()) as (f: string, n: string, o: boolean) => Promise<void>,
  createProject: (() => Promise.resolve(9)) as (name: string) => Promise<number>,
}));

vi.mock('../../../src/services/evaluation', () => ({
  inspectFile: (p: string) => mocks.inspect(p),
  estimateOutline: (p: string) => {
    mocks.calls.push(`estimate-outline ${p}`);
    return mocks.estimateOutline();
  },
  proposeOutline: (p: string) => {
    mocks.calls.push(`propose ${p}`);
    return mocks.propose();
  },
  estimateEvaluation: (p: string, projectId: number | null = null, outline: unknown = null) => {
    if (outline !== null) mocks.outlines.push(outline);
    mocks.calls.push(`estimate ${p}${projectId === null ? '' : ` project=${projectId}`}`);
    return mocks.estimate(p);
  },
  startEvaluation: (
    p: string,
    c: boolean,
    projectId: number | null = null,
    label = '',
    outline: unknown = null,
  ) => {
    if (outline !== null) mocks.outlines.push(outline);
    mocks.labels.push(label);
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
  createProject: (name: string) => {
    mocks.calls.push(`create ${name}`);
    return mocks.createProject(name);
  },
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
const complete = (extra: Partial<EvaluationPayload> = {}): EvaluationPayload => ({
  overall: 4,
  steps: STEPS.map(scored),
  metrics,
  language: 'en',
  revision_id: 31,
  ...extra,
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
  revision_id: null,
});
const estimate = (needs: boolean) => ({
  estimate: { input_tokens: 1000, output_tokens: 100, usd: 0.9, calls: 7, over_limit: [] },
  cap_usd: 0.5,
  needs_confirmation: needs,
});
const projects: ProjectSummary[] = [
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

const proposal = [
  { line: 0, kind: 'problem', title: 'Why this matters', chars: 1200 },
  { line: 14, kind: 'other', title: 'Budget', chars: 300 },
  { line: 20, kind: 'methodology', title: 'How we will do it', chars: 4000 },
];

const handlers = () => ({ onFinished: vi.fn(), onProjectsChanged: vi.fn() });

function show(initialProjectId: number | null = null, h = handlers()) {
  render(<NewEvaluation projects={projects} initialProjectId={initialProjectId} {...h} />);
  return h;
}

beforeEach(() => {
  mocks.calls.length = 0;
  mocks.labels.length = 0;
  mocks.outlines.length = 0;
  mocks.estimateOutline = () => Promise.resolve({ input_tokens: 2400, usd: 0.0021 });
  mocks.propose = () => Promise.resolve({ entries: proposal });
  mocks.inspect = () => Promise.resolve('pdf');
  mocks.estimate = () => Promise.resolve(estimate(false));
  mocks.start = () => Promise.resolve(complete());
  mocks.retry = () => Promise.resolve(complete());
  mocks.exportReport = () => Promise.resolve();
  mocks.createProject = () => Promise.resolve(9);
});
afterEach(cleanup);

async function chooseFile(path = 'C:/thesis.pdf') {
  fireEvent.change(screen.getByLabelText('File path'), { target: { value: path } });
  fireEvent.click(screen.getByRole('button', { name: 'Check file' }));
}

const saveTo = () => screen.getByLabelText('Save to') as HTMLSelectElement;

test('the_screen_shows_its_title_and_the_file_uploader', () => {
  show();
  expect(screen.getByRole('heading', { name: 'New evaluation' })).toBeTruthy();
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(screen.getByLabelText('File path')).toBeTruthy();
});

test('a_file_below_the_cap_is_evaluated_directly_and_finishes_on_the_revision', async () => {
  const h = show();
  await chooseFile();
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(mocks.calls).toEqual(['estimate C:/thesis.pdf', 'start C:/thesis.pdf false']);
});

test('a_file_above_the_cap_asks_first_and_declining_starts_nothing', async () => {
  mocks.estimate = () => Promise.resolve(estimate(true));
  const h = show();
  await chooseFile();
  expect(await screen.findByRole('dialog')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(await screen.findByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(mocks.calls).toEqual(['estimate C:/thesis.pdf']);
  expect(h.onFinished).not.toHaveBeenCalled();
});

test('confirming_the_cost_starts_the_evaluation_as_confirmed', async () => {
  mocks.estimate = () => Promise.resolve(estimate(true));
  const h = show();
  await chooseFile();
  await screen.findByRole('dialog');
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate anyway' }));
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(mocks.calls).toContain('start C:/thesis.pdf true');
});

test('an_invalid_file_shows_its_reason_and_starts_nothing', async () => {
  mocks.inspect = () => Promise.reject(new Error('The file is a scanned document.'));
  show();
  await chooseFile();
  expect((await screen.findByRole('alert')).textContent).toContain('scanned');
  expect(mocks.calls).toEqual([]);
});

test('an_error_from_the_start_returns_to_the_uploader_with_the_reason', async () => {
  mocks.start = () => Promise.reject(new Error('Consent is required: accept the notice.'));
  show();
  await chooseFile();
  expect((await screen.findByRole('alert', {}, { timeout: 3000 })).textContent).toContain(
    'Consent is required',
  );
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
});

test('save_to_defaults_to_the_open_project_or_unfiled', () => {
  show(7);
  expect(saveTo().value).toBe('7');
  cleanup();
  show(null);
  expect(saveTo().value).toBe('');
  expect(screen.getByRole('option', { name: 'Unfiled' })).toBeTruthy();
  expect(screen.getByRole('option', { name: 'Thesis' })).toBeTruthy();
  expect(screen.getByRole('option', { name: '+ New project…' })).toBeTruthy();
});

test('the_run_uses_the_chosen_project_and_the_label', async () => {
  mocks.estimate = () => Promise.resolve(estimate(true));
  const h = show();
  fireEvent.change(saveTo(), { target: { value: '7' } });
  fireEvent.change(screen.getByLabelText('Revision label (optional)'), {
    target: { value: 'after comments' },
  });
  await chooseFile();
  await screen.findByRole('dialog');
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate anyway' }));
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(mocks.calls[0]).toBe('estimate C:/thesis.pdf project=7');
  expect(mocks.calls).toContain('start C:/thesis.pdf true project=7 label=after comments');
});

test('an_unfiled_run_has_no_label_field', () => {
  show(null);
  expect(screen.queryByLabelText('Revision label (optional)')).toBeNull();
});

test('a_new_project_is_created_before_the_run_and_used_for_it', async () => {
  const h = show();
  fireEvent.change(saveTo(), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: 'Dissertation' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Create project' }));
  await waitFor(() => expect(saveTo().value).toBe('9'));
  expect(h.onProjectsChanged).toHaveBeenCalledTimes(1);
  expect(mocks.calls).toEqual(['create Dissertation']);
  await chooseFile();
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(mocks.calls).toContain('estimate C:/thesis.pdf project=9');
});

test('a_duplicate_is_refused_with_the_backend_sentence_and_the_form_stays', async () => {
  mocks.createProject = () => Promise.reject(new Error('A project named Thesis already exists.'));
  const h = show();
  fireEvent.change(saveTo(), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: 'Thesis' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Create project' }));
  expect((await screen.findByRole('alert')).textContent).toContain('already exists');
  expect((screen.getByLabelText('Name of the new project') as HTMLInputElement).value).toBe(
    'Thesis',
  );
  expect(h.onProjectsChanged).not.toHaveBeenCalled();
});

test('a_duplicate_refusal_of_the_content_is_shown_and_the_project_stays_chosen', async () => {
  mocks.estimate = () =>
    Promise.reject(new Error('This content is already in revision v1 (2026-03-04).'));
  show();
  fireEvent.change(saveTo(), { target: { value: '7' } });
  await chooseFile();
  expect((await screen.findByRole('alert')).textContent).toContain('already in revision v1');
  expect(saveTo().value).toBe('7');
});

test('a_finished_run_calls_onFinished_with_the_revision_id_and_the_chosen_project', async () => {
  const h = show();
  fireEvent.change(saveTo(), { target: { value: '8' } });
  await chooseFile();
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(h.onFinished).toHaveBeenCalledWith({ revisionId: 31, projectId: 8 });
});

test('a_run_that_could_not_be_saved_stays_on_the_screen_with_the_save_error', async () => {
  mocks.start = () =>
    Promise.resolve(
      complete({ revision_id: null, save_error: 'The revision could not be stored.' }),
    );
  const h = show();
  await chooseFile();
  expect(await screen.findByText('Evaluation results', {}, { timeout: 3000 })).toBeTruthy();
  expect(screen.getByRole('alert').textContent).toContain('could not be stored');
  expect(h.onFinished).not.toHaveBeenCalled();
});

test('failed_steps_can_be_retried_and_then_finish_on_the_revision', async () => {
  mocks.start = () => Promise.resolve(withFailure());
  mocks.retry = () => Promise.resolve(complete({ revision_id: 44 }));
  const h = show(7);
  await chooseFile();
  await screen.findByText('The evaluation is not complete', {}, { timeout: 3000 });
  expect(screen.getByText('DeepSeek could not be reached right now.')).toBeTruthy();
  expect(h.onFinished).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Retry the failed steps' }));
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(mocks.calls).toContain('retry results');
  expect(h.onFinished).toHaveBeenCalledWith({ revisionId: 44, projectId: 7 });
});

test('evaluating_another_file_returns_to_the_uploader', async () => {
  mocks.start = () => Promise.resolve(complete({ revision_id: null }));
  show();
  await chooseFile();
  await screen.findByText('Evaluation results', {}, { timeout: 3000 });
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Evaluate another file' }));
  });
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
});

test('the_file_cannot_be_dropped_while_a_new_project_is_being_named', () => {
  show();
  fireEvent.change(saveTo(), { target: { value: 'new' } });
  expect(screen.queryByRole('region', { name: 'Choose a file' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(saveTo().value).toBe('');
});

test('choosing_new_project_focuses_the_name_and_closing_the_form_returns_to_save_to', async () => {
  show();
  fireEvent.change(saveTo(), { target: { value: 'new' } });
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByLabelText('Name of the new project')),
  );
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(document.activeElement).toBe(saveTo()));
});

test('a_created_project_returns_the_focus_to_save_to', async () => {
  show();
  fireEvent.change(saveTo(), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: 'Dissertation' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Create project' }));
  await waitFor(() => expect(document.activeElement).toBe(saveTo()));
});

test('submitting_the_name_twice_in_one_tick_creates_one_project', async () => {
  let release: (id: number) => void = () => {};
  mocks.createProject = () => new Promise<number>((resolve) => (release = resolve));
  show();
  fireEvent.change(saveTo(), { target: { value: 'new' } });
  fireEvent.change(screen.getByLabelText('Name of the new project'), {
    target: { value: 'Dissertation' },
  });
  const form = screen.getByRole('button', { name: 'Create project' }).closest('form')!;
  act(() => {
    fireEvent.submit(form);
    fireEvent.submit(form);
  });
  expect(mocks.calls.filter((c) => c.startsWith('create'))).toHaveLength(1);
  await act(async () => release(9));
});

test('a_project_that_is_not_in_the_list_is_shown_and_used_as_unfiled', async () => {
  const h = show(99);
  expect(saveTo().value).toBe('');
  await chooseFile();
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });
  expect(mocks.calls).toEqual(['estimate C:/thesis.pdf', 'start C:/thesis.pdf false']);
  expect(h.onFinished).toHaveBeenCalledWith({ revisionId: 31, projectId: null });
});

test('a_label_typed_for_a_project_is_not_sent_after_switching_to_unfiled', async () => {
  show(7);
  fireEvent.change(screen.getByLabelText('Revision label (optional)'), {
    target: { value: 'draft' },
  });
  fireEvent.change(saveTo(), { target: { value: '' } });
  await chooseFile();
  await waitFor(() => expect(mocks.calls).toContain('start C:/thesis.pdf false'), {
    timeout: 3000,
  });
  expect(mocks.labels).toEqual(['']);
});

const aiChoice = () =>
  screen.getByRole('checkbox', {
    name: 'Let AI propose the sections, and review them first',
  }) as HTMLInputElement;

async function toReview() {
  const h = show();
  fireEvent.click(aiChoice());
  await chooseFile();
  fireEvent.click(await screen.findByRole('button', { name: 'Send and propose sections' }));
  await screen.findByRole('heading', { name: 'Review the proposed sections' });
  return h;
}

test('the_ai_outline_is_off_by_default', () => {
  show();
  expect(aiChoice().checked).toBe(false);
});

test('nothing_is_sent_until_the_outline_is_confirmed', async () => {
  show();
  fireEvent.click(aiChoice());
  await chooseFile();
  const dialog = await screen.findByRole('dialog');
  expect(dialog.textContent).toContain('nearly the whole text');
  expect(dialog.textContent).toContain('less than $0.01');
  expect(mocks.calls).toEqual(['estimate-outline C:/thesis.pdf']);
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(await screen.findByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(mocks.calls).toEqual(['estimate-outline C:/thesis.pdf']);
});

test('the_evaluation_uses_the_headings_as_the_user_left_them', async () => {
  const h = await toReview();
  expect(screen.getByText('How we will do it')).toBeTruthy();
  expect(screen.getByText('4,000 characters')).toBeTruthy();
  fireEvent.change(screen.getByLabelText('Section of Why this matters'), {
    target: { value: 'objectives' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Remove Budget' }));
  expect(screen.queryByText('Budget')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate these sections' }));
  await waitFor(() => expect(h.onFinished).toHaveBeenCalled(), { timeout: 3000 });

  const confirmed = [
    { line: 0, kind: 'objectives', title: 'Why this matters' },
    { line: 20, kind: 'methodology', title: 'How we will do it' },
  ];
  expect(mocks.outlines).toEqual([confirmed, confirmed]);
  expect(mocks.calls).toEqual([
    'estimate-outline C:/thesis.pdf',
    'propose C:/thesis.pdf',
    'estimate C:/thesis.pdf',
    'start C:/thesis.pdf false',
  ]);
});

test('declining_the_cost_cap_returns_to_the_review', async () => {
  mocks.estimate = () => Promise.resolve(estimate(true));
  await toReview();
  fireEvent.click(screen.getByRole('button', { name: 'Remove Budget' }));
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate these sections' }));
  await screen.findByRole('dialog');
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(await screen.findByRole('heading', { name: 'Review the proposed sections' })).toBeTruthy();
  expect(screen.queryByText('Budget')).toBeNull();
  expect(mocks.calls).not.toContain('start C:/thesis.pdf false');
});

test('a_failed_proposal_shows_its_reason_and_evaluates_nothing', async () => {
  mocks.propose = () => Promise.reject(new Error('The model found no section heading.'));
  show();
  fireEvent.click(aiChoice());
  await chooseFile();
  fireEvent.click(await screen.findByRole('button', { name: 'Send and propose sections' }));
  expect((await screen.findByRole('alert')).textContent).toContain('no section heading');
  expect(screen.getByRole('region', { name: 'Choose a file' })).toBeTruthy();
  expect(mocks.calls).toEqual(['estimate-outline C:/thesis.pdf', 'propose C:/thesis.pdf']);
});

test('with_every_heading_removed_nothing_can_be_evaluated', async () => {
  await toReview();
  for (const { title } of proposal) {
    fireEvent.click(screen.getByRole('button', { name: `Remove ${title}` }));
  }
  const evaluate = screen.getByRole('button', { name: 'Evaluate these sections' });
  expect((evaluate as HTMLButtonElement).disabled).toBe(true);
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(await screen.findByRole('region', { name: 'Choose a file' })).toBeTruthy();
});

test('the_review_takes_the_focus_when_it_appears', async () => {
  await toReview();
  expect(document.activeElement).toBe(
    screen.getByRole('heading', { name: 'Review the proposed sections' }),
  );
});

test('headings_with_the_same_title_are_told_apart_by_their_line', async () => {
  mocks.propose = () =>
    Promise.resolve({
      entries: [
        { line: 4, kind: 'problem', title: 'Introduction', chars: 10 },
        { line: 90, kind: 'other', title: 'Introduction', chars: 20 },
        { line: 95, kind: 'results', title: 'Findings', chars: 30 },
      ],
    });
  await toReview();
  expect(screen.getByLabelText('Section of Introduction (line 5)')).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Remove Introduction (line 91)' })).toBeTruthy();
  expect(screen.getByLabelText('Section of Findings')).toBeTruthy();
});

test('a_failed_estimate_keeps_the_reviewed_sections', async () => {
  mocks.estimate = () => Promise.reject(new Error('The settings could not be read.'));
  await toReview();
  fireEvent.click(screen.getByRole('button', { name: 'Remove Budget' }));
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate these sections' }));
  expect((await screen.findByRole('alert')).textContent).toContain('could not be read');
  expect(screen.getByText('How we will do it')).toBeTruthy();
  expect(screen.queryByText('Budget')).toBeNull();
});

const nothingFound = (): EvaluationPayload => ({
  overall: null,
  steps: STEPS.map((step) => ({ step, result: null, error: null, not_found: true })),
  metrics,
  language: 'en',
  revision_id: null,
});

test('a_file_with_no_recognised_section_says_so_and_offers_the_ai_outline', async () => {
  mocks.start = () => Promise.resolve(nothingFound());
  show();
  await chooseFile();
  expect(
    await screen.findByText(
      /No heading in this file was recognised as a section that is evaluated/,
      {},
      { timeout: 3000 },
    ),
  ).toBeTruthy();
  // seven "Not found" rows would say nothing more
  expect(screen.queryByRole('table')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Let AI propose the sections' }));
  expect((await screen.findByRole('dialog')).textContent).toContain('nearly the whole text');
  expect(mocks.calls).toEqual([
    'estimate C:/thesis.pdf',
    'start C:/thesis.pdf false',
    'estimate-outline C:/thesis.pdf',
  ]);
});

test('with_reviewed_headings_that_give_no_section_the_ai_outline_is_not_offered_again', async () => {
  mocks.start = () => Promise.resolve(nothingFound());
  await toReview();
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate these sections' }));
  expect(
    await screen.findByText(/None of the headings you kept/, {}, { timeout: 3000 }),
  ).toBeTruthy();
  expect(screen.getByText(/with “Let AI propose the sections” turned on/)).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Let AI propose the sections' })).toBeNull();
  expect(screen.getByRole('button', { name: 'Evaluate another file' })).toBeTruthy();
});

test('asking_for_the_ai_outline_of_one_file_does_not_turn_it_on_for_the_next', async () => {
  mocks.start = () => Promise.resolve(nothingFound());
  show();
  await chooseFile();
  fireEvent.click(
    await screen.findByRole('button', { name: 'Let AI propose the sections' }, { timeout: 3000 }),
  );
  fireEvent.click(await screen.findByRole('button', { name: 'Cancel' }));
  expect(aiChoice().checked).toBe(false);
});
