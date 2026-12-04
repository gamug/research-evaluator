import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ChangeReports from '../../../src/components/ChangeReports';
import type { ReportEstimate, ReportProgress, SectionReport } from '../../../src/services/projects';

const mocks = vi.hoisted(() => ({
  stored: [] as unknown[],
  estimate: null as unknown,
  estimateError: null as string | null,
  estimated: 0,
  written: [] as unknown[][],
  write: (() => Promise.resolve([])) as () => Promise<unknown[]>,
  handler: null as null | ((p: unknown) => void),
  unlistened: 0,
  language: 'en',
}));

vi.mock('../../../src/services/projects', () => ({
  listChangeReports: () => Promise.resolve(mocks.stored),
  estimateChangeReports: () => {
    mocks.estimated++;
    return mocks.estimateError
      ? Promise.reject(new Error(mocks.estimateError))
      : Promise.resolve(mocks.estimate);
  },
  writeChangeReports: (a: number, b: number, confirmed: boolean) => {
    mocks.written.push([a, b, confirmed]);
    return mocks.write();
  },
  onReportProgress: (callback: (p: unknown) => void) => {
    mocks.handler = callback;
    return Promise.resolve(() => {
      mocks.unlistened++;
    });
  },
}));
vi.mock('../../../src/services/settings', () => ({
  getReportLanguage: () => Promise.resolve(mocks.language),
}));

const estimateOf = (over: Partial<ReportEstimate> = {}): ReportEstimate => ({
  sections: ['problem', 'methodology', 'results'],
  calls: 3,
  reused: 0,
  input_tokens: 4200,
  output_tokens: 900,
  usd: 0.04,
  ...over,
});
const report = (section: string, over: Partial<SectionReport> = {}): SectionReport => ({
  section,
  report: {
    summary: `Summary of ${section}.`,
    improvements: [`${section} is clearer.`],
    regressions: [],
    open_issues: [`${section} is still vague.`],
  },
  error: null,
  language: 'en',
  reused: true,
  ...over,
});
const failed = (section: string): SectionReport => ({
  section,
  report: null,
  error: 'The model did not answer in the format required.',
  language: null,
  reused: false,
});

beforeEach(() => {
  mocks.stored = [];
  mocks.estimate = estimateOf();
  mocks.estimateError = null;
  mocks.estimated = 0;
  mocks.written = [];
  mocks.write = () => Promise.resolve([]);
  mocks.handler = null;
  mocks.unlistened = 0;
  mocks.language = 'en';
});
afterEach(cleanup);

const SECTIONS = ['problem', 'methodology', 'results'];
async function open(sections = SECTIONS) {
  render(<ChangeReports older={1} newer={2} sections={sections} />);
  await waitFor(() => expect(mocks.handler).not.toBeNull());
}
const send = (progress: Partial<ReportProgress>) =>
  act(() =>
    mocks.handler?.({
      revision_a: 1,
      revision_b: 2,
      section: 'problem',
      status: 'running',
      ...progress,
    }),
  );
const ask = async () => {
  fireEvent.click(await screen.findByRole('button', { name: /write .*change reports/i }));
  return screen.findByRole('alertdialog');
};

test('the_button_shows_the_estimate_before_any_call', async () => {
  await open();
  const dialog = await ask();
  expect(mocks.estimated).toBe(1);
  expect(mocks.written).toEqual([]);
  expect(within(dialog).getByText(/3 calls/)).toBeTruthy();
  expect(within(dialog).getByText(/\$0\.04/)).toBeTruthy();
  expect(within(dialog).getByText(/sends both versions of/)).toBeTruthy();
});

test('cancelling_makes_no_call', async () => {
  await open();
  const dialog = await ask();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(mocks.written).toEqual([]);
});

test('escape_cancels_the_dialog_and_makes_no_call', async () => {
  await open();
  const dialog = await ask();
  fireEvent.keyDown(within(dialog).getByRole('button', { name: 'Cancel' }), { key: 'Escape' });
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(mocks.written).toEqual([]);
});

test('the_retry_button_is_not_part_of_the_announced_error', async () => {
  mocks.write = () => Promise.resolve([failed('methodology')]);
  await open();
  fireEvent.click(within(await ask()).getByRole('button', { name: /send to deepseek/i }));
  const alert = await screen.findByRole('alert');
  expect(within(alert).queryByRole('button')).toBeNull();
  expect(screen.getByRole('button', { name: 'Retry the failed section' })).toBeTruthy();
});

test('the_safe_choice_has_the_focus', async () => {
  await open();
  const dialog = await ask();
  // The focus is set by an effect after the dialog appears, so wait for it.
  await waitFor(() =>
    expect(document.activeElement).toBe(within(dialog).getByRole('button', { name: 'Cancel' })),
  );
});

test('confirming_writes_with_confirmation_and_never_before', async () => {
  await open();
  const dialog = await ask();
  fireEvent.click(within(dialog).getByRole('button', { name: /send to deepseek/i }));
  await waitFor(() => expect(mocks.written).toEqual([[1, 2, true]]));
});

test('reports_appear_section_by_section', async () => {
  let finish: (value: unknown[]) => void = () => {};
  mocks.write = () => new Promise((resolve) => (finish = resolve));
  await open();
  fireEvent.click(within(await ask()).getByRole('button', { name: /send to deepseek/i }));
  await waitFor(() => expect(mocks.written.length).toBe(1));
  await send({ section: 'problem', status: 'pending' });
  await send({ section: 'methodology', status: 'pending' });
  await send({ section: 'problem', status: 'running' });
  expect(screen.getByText('Writing the report…')).toBeTruthy();
  expect(screen.getByText('Waiting to be written…')).toBeTruthy();
  // The first report is stored: it is shown while the others are still going.
  mocks.stored = [report('problem', { reused: false })];
  await send({ section: 'problem', status: 'done' });
  expect(await screen.findByText('Summary of problem.')).toBeTruthy();
  expect(screen.queryByText('Summary of methodology.')).toBeNull();
  expect(screen.getByText('Waiting to be written…')).toBeTruthy();
  await act(async () => finish([report('problem'), report('methodology')]));
  expect(await screen.findByText('Summary of methodology.')).toBeTruthy();
  expect(screen.queryByText('Waiting to be written…')).toBeNull();
});

test('a_failed_section_offers_retry_and_keeps_the_others', async () => {
  mocks.write = () => Promise.resolve([report('problem'), failed('methodology')]);
  await open();
  fireEvent.click(within(await ask()).getByRole('button', { name: /send to deepseek/i }));
  expect(await screen.findByText('Summary of problem.')).toBeTruthy();
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toContain('did not answer in the format required');
  // Retry asks again for confirmation: it costs a call.
  mocks.written = [];
  mocks.estimate = estimateOf({ sections: ['methodology'], calls: 1, reused: 1, usd: 0.01 });
  fireEvent.click(screen.getByRole('button', { name: /retry/i }));
  const dialog = await screen.findByRole('alertdialog');
  expect(within(dialog).getByText(/1 call\b/)).toBeTruthy();
  expect(mocks.written).toEqual([]);
  expect(screen.getByText('Summary of problem.')).toBeTruthy();
});

test('stored_reports_are_shown_on_open', async () => {
  mocks.stored = [report('problem'), report('results')];
  await open();
  expect(await screen.findByText('Summary of problem.')).toBeTruthy();
  expect(screen.getByText('Summary of results.')).toBeTruthy();
  expect(screen.getByText('problem is clearer.')).toBeTruthy();
  expect(screen.getByText('results is still vague.')).toBeTruthy();
  expect(mocks.written).toEqual([]);
  expect(mocks.estimated).toBe(0);
});

test('an_empty_list_is_not_shown_as_an_empty_heading', async () => {
  mocks.stored = [report('problem')];
  await open();
  await screen.findByText('Summary of problem.');
  expect(screen.queryByText(/^Regressions/)).toBeNull();
  expect(screen.getByText(/^Improvements/)).toBeTruthy();
  expect(screen.getByText(/^Open issues/)).toBeTruthy();
});

test('the_button_goes_when_every_section_has_its_report', async () => {
  mocks.stored = SECTIONS.map((s) => report(s));
  await open();
  await screen.findByText('Summary of results.');
  expect(screen.queryByRole('button', { name: /write .*change reports/i })).toBeNull();
});

test('with_some_reports_the_button_offers_the_missing_ones', async () => {
  mocks.stored = [report('problem')];
  await open();
  await screen.findByText('Summary of problem.');
  expect(screen.getByRole('button', { name: 'Write the missing change reports' })).toBeTruthy();
});

test('nothing_to_write_says_so_without_a_dialog', async () => {
  mocks.estimate = estimateOf({ sections: [], calls: 0, reused: 3, usd: 0 });
  await open();
  fireEvent.click(await screen.findByRole('button', { name: /write .*change reports/i }));
  expect(await screen.findByText(/already written/i)).toBeTruthy();
  expect(screen.queryByRole('alertdialog')).toBeNull();
});

test('an_estimate_that_fails_is_shown_and_nothing_is_sent', async () => {
  mocks.estimateError = 'A revision has no stored text.';
  await open();
  fireEvent.click(await screen.findByRole('button', { name: /write .*change reports/i }));
  expect((await screen.findByRole('alert')).textContent).toContain('no stored text');
  expect(mocks.written).toEqual([]);
});

test('a_write_that_is_refused_is_shown', async () => {
  mocks.write = () => Promise.reject(new Error('Add your DeepSeek key in Settings first.'));
  await open();
  fireEvent.click(within(await ask()).getByRole('button', { name: /send to deepseek/i }));
  expect((await screen.findByRole('alert')).textContent).toContain('DeepSeek key');
});

test('progress_of_another_pair_is_ignored', async () => {
  await open();
  await send({ revision_a: 7, revision_b: 8, section: 'problem', status: 'running' });
  expect(screen.queryByText('Writing the report…')).toBeNull();
});

test('a_report_in_another_language_than_the_chosen_one_says_so', async () => {
  mocks.language = 'es';
  mocks.stored = [report('problem', { language: 'en' })];
  await open();
  await screen.findByText('Summary of problem.');
  expect(await screen.findByText(/written in English/i)).toBeTruthy();
});

test('a_report_in_the_chosen_language_has_no_note', async () => {
  mocks.stored = [report('problem')];
  await open();
  await screen.findByText('Summary of problem.');
  expect(screen.queryByText(/written in/i)).toBeNull();
});

test('the_listener_is_removed_when_the_view_goes', async () => {
  await open();
  cleanup();
  await waitFor(() => expect(mocks.unlistened).toBe(1));
});

test('one_retry_button_covers_all_failed_sections_because_one_run_writes_them_all', async () => {
  mocks.write = () =>
    Promise.resolve([failed('problem'), failed('methodology'), report('results')]);
  await open();
  fireEvent.click(within(await ask()).getByRole('button', { name: /send to deepseek/i }));
  await screen.findByText('Summary of results.');
  expect(screen.getAllByRole('alert').length).toBe(2);
  expect(screen.getAllByRole('button', { name: /retry/i }).length).toBe(1);
  expect(screen.getByRole('button', { name: 'Retry the failed sections' })).toBeTruthy();
});
