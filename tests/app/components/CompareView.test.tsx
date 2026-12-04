import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import CompareView from '../../../src/components/CompareView';
import type { Comparison } from '../../../src/services/projects';

const comparison = vi.hoisted(() => ({
  value: {
    a: { revision_id: 1, created_at: '2026-01-01T10:00:00Z', label: 'first draft' },
    b: { revision_id: 2, created_at: '2026-02-01T10:00:00Z', label: null },
    overall_a: 3,
    overall_b: 4,
    overall_delta: 1,
    steps: [
      {
        step: 'problem',
        a: 'scored',
        b: 'scored',
        a_score: 3,
        b_score: 4.5,
        delta: 1.5,
        findings: {
          resolved: ['Define the problem statement.'],
          new: ['Narrow the scope of the study.'],
          remaining: [
            { a: 'Cite sources for the claim.', b: 'Cite primary sources for the main claim.' },
            { a: 'Report effect sizes.', b: 'Report effect sizes.' },
          ],
        },
      },
      {
        step: 'results',
        a: 'scored',
        b: 'scored',
        a_score: 4,
        b_score: 3,
        delta: -1,
        findings: { resolved: [], new: [], remaining: [] },
      },
      {
        step: 'objectives',
        a: 'scored',
        b: 'scored',
        a_score: 3,
        b_score: 3,
        delta: 0,
        findings: { resolved: [], new: [], remaining: [] },
      },
      {
        step: 'methodology',
        a: 'not_found',
        b: 'scored',
        a_score: null,
        b_score: 3,
        delta: null,
        findings: { resolved: [], new: [], remaining: [] },
      },
    ],
    metrics: [
      { metric: 'pages', a: null, b: null, delta: null },
      { metric: 'words', a: 1000, b: 1400, delta: 400 },
      { metric: 'tables', a: 3, b: 1, delta: -2 },
    ],
    sections: [
      {
        section: 'problem',
        change: 'changed',
        diff: {
          words_a: 120,
          words_b: 150,
          words_delta: 30,
          paragraphs_kept: 4,
          paragraphs_added: 2,
          paragraphs_removed: 1,
          added: ['A new framing of the problem.', 'A second new point.'],
          removed: ['The old framing.'],
          approximate: false,
        },
      },
      { section: 'results', change: 'unchanged', diff: null },
      { section: 'conclusions', change: 'added', diff: null },
    ],
    text_available: true,
    text_note: null,
  } as Comparison,
  asked: [] as number[][],
}));

vi.mock('../../../src/services/projects', () => ({
  compareRevisions: (a: number, b: number) => {
    comparison.asked.push([a, b]);
    return Promise.resolve(comparison.value);
  },
  listChangeReports: () => Promise.resolve([]),
  estimateChangeReports: () => Promise.reject(new Error('not used')),
  writeChangeReports: () => Promise.reject(new Error('not used')),
  onReportProgress: () => Promise.resolve(() => {}),
}));
vi.mock('../../../src/services/settings', () => ({
  getReportLanguage: () => Promise.resolve('en'),
}));

const original = JSON.stringify(comparison.value);

afterEach(() => {
  cleanup();
  comparison.value = JSON.parse(original);
  comparison.asked.length = 0;
});

const open = () => render(<CompareView older={1} newer={2} onClose={() => {}} />);

test('improvements_and_regressions_are_marked_with_text_not_only_colour', async () => {
  open();
  expect(await screen.findByText('▲ improved +1')).toBeTruthy();
  expect(screen.getByText('▲ improved +1.5')).toBeTruthy();
  expect(screen.getByText('▼ regressed -1')).toBeTruthy();
  expect(screen.getByText('= no change')).toBeTruthy();
  expect(screen.getByText('▼ -2')).toBeTruthy();
  expect(screen.getByText('▲ +400')).toBeTruthy();
});

test('changed_sections_are_listed', async () => {
  open();
  await screen.findByText('Sections that changed');
  expect(screen.getByText('Problem: changed')).toBeTruthy();
  expect(screen.getByText('Conclusions: added in the newer revision')).toBeTruthy();
  expect(screen.queryByText(/Results: unchanged/)).toBeNull();
});

test('the_view_shows_which_revision_is_older', async () => {
  open();
  expect(await screen.findByText('Older: first draft (2026-01-01)')).toBeTruthy();
  expect(screen.getByText('Newer: Revision #2 (2026-02-01)')).toBeTruthy();
  expect(comparison.asked).toEqual([[1, 2]]);
});

test('a_step_not_found_is_shown_as_such_not_as_zero', async () => {
  open();
  await screen.findByText('Methodology');
  expect(screen.getByText('section not found')).toBeTruthy();
  expect(screen.queryByText('0')).toBeNull();
});

const sectionItem = (name: string) =>
  screen.getByText(new RegExp(`^${name}: `)).closest('li') as HTMLElement;

test('a_changed_section_lists_added_and_removed_paragraphs', async () => {
  open();
  await screen.findByText('Sections that changed');
  const problem = sectionItem('Problem');
  // The counts are in the summary, the paragraphs behind it.
  expect(problem.textContent).toContain('2 paragraphs added');
  expect(problem.textContent).toContain('1 removed');
  expect(problem.textContent).toContain('4 kept');
  expect(problem.textContent).toContain('120 → 150 words (+30)');
  const details = problem.querySelector('details') as HTMLDetailsElement;
  expect(details.open).toBe(false);
  fireEvent.click(within(problem).getByText(/paragraphs added/));
  expect(within(problem).getByText('A new framing of the problem.')).toBeTruthy();
  expect(within(problem).getByText('A second new point.')).toBeTruthy();
  expect(within(problem).getByText('The old framing.')).toBeTruthy();
});

test('marks_are_not_only_colour', async () => {
  open();
  await screen.findByText('Sections that changed');
  const problem = sectionItem('Problem');
  const added = within(problem).getByText('A new framing of the problem.').closest('li')!;
  const removed = within(problem).getByText('The old framing.').closest('li')!;
  expect(added.textContent).toMatch(/^\+ Added/);
  expect(removed.textContent).toMatch(/^− Removed/);
  // Findings carry a symbol and a word too.
  expect(screen.getByText('Resolved (1)')).toBeTruthy();
  expect(screen.getByText('New (1)')).toBeTruthy();
  expect(screen.getByText('Remaining (2)')).toBeTruthy();
});

test('paragraphs_not_listed_are_counted', async () => {
  const problem = comparison.value.sections[0]!;
  problem.diff = { ...problem.diff!, paragraphs_added: 25, paragraphs_removed: 21 };
  open();
  await screen.findByText('Sections that changed');
  const item = sectionItem('Problem');
  expect(item.textContent).toContain('and 23 more added');
  expect(item.textContent).toContain('and 20 more removed');
});

test('a_long_section_says_its_paragraphs_were_matched_without_order', async () => {
  const problem = comparison.value.sections[0]!;
  problem.diff = { ...problem.diff!, approximate: true };
  open();
  await screen.findByText('Sections that changed');
  expect(sectionItem('Problem').textContent).toContain('without regard to their order');
});

test('findings_are_grouped_as_resolved_new_and_remaining', async () => {
  open();
  const heading = await screen.findByRole('heading', { name: 'Findings' });
  const block = heading.parentElement as HTMLElement;
  const problem = within(block).getByRole('group', { name: 'Problem' });
  const resolved = within(problem).getByText('Resolved (1)').closest('div')!;
  expect(within(resolved).getByText('Define the problem statement.')).toBeTruthy();
  const added = within(problem).getByText('New (1)').closest('div')!;
  expect(within(added).getByText('Narrow the scope of the study.')).toBeTruthy();
  const remaining = within(problem)
    .getByText(/^Remaining/)
    .closest('div')!;
  // A reworded finding shows the newer wording and what it said before.
  expect(within(remaining).getByText('Cite primary sources for the main claim.')).toBeTruthy();
  expect(within(remaining).getByText('Before: Cite sources for the claim.')).toBeTruthy();
  // The same wording is not repeated.
  expect(within(remaining).getByText('Report effect sizes.')).toBeTruthy();
  expect(within(remaining).queryByText('Before: Report effect sizes.')).toBeNull();
  // The remaining group says what it means.
  expect(within(remaining).getByText(/same topic was raised again/)).toBeTruthy();
});

test('a_step_without_finding_changes_is_not_listed', async () => {
  open();
  const heading = await screen.findByRole('heading', { name: 'Findings' });
  const block = heading.parentElement as HTMLElement;
  expect(within(block).queryByRole('group', { name: 'Results' })).toBeNull();
  expect(within(block).getAllByRole('group')).toHaveLength(1);
});

test('no_finding_changes_at_all_says_so', async () => {
  for (const step of comparison.value.steps) {
    step.findings = { resolved: [], new: [], remaining: [] };
  }
  open();
  await screen.findByRole('heading', { name: 'Findings' });
  expect(screen.getByText('No findings to compare.')).toBeTruthy();
});

test('the_fallback_reason_is_shown_when_text_is_missing', async () => {
  comparison.value.text_available = false;
  comparison.value.text_note = 'The revision "first draft" (2026-01-01) has no stored text.';
  comparison.value.sections[0]!.diff = null;
  open();
  await screen.findByText('Sections that changed');
  const note = screen.getByRole('note');
  expect(note.textContent).toContain('has no stored text');
  // The hash-based list is still there, with no paragraph details.
  expect(screen.getByText('Problem: changed')).toBeTruthy();
  expect(sectionItem('Problem').querySelector('details')).toBeNull();
});

test('no_note_is_shown_when_the_text_is_available', async () => {
  open();
  await screen.findByText('Sections that changed');
  expect(screen.queryByRole('note')).toBeNull();
});

test('symbols_are_decorative_and_the_words_carry_the_meaning', async () => {
  open();
  await screen.findByText('Sections that changed');
  const problem = sectionItem('Problem');
  for (const [word, symbol] of [
    ['Added', '+'],
    ['Removed', '−'],
  ] as const) {
    const labels = within(problem).getAllByText(word);
    expect(labels.length).toBeGreaterThan(0);
    for (const label of labels) {
      const mark = label.previousElementSibling;
      expect(mark?.getAttribute('aria-hidden')).toBe('true');
      expect(mark?.textContent?.trim()).toBe(symbol);
    }
  }
  for (const [label, symbol] of [
    ['Resolved (1)', '✔'],
    ['New (1)', '＋'],
    ['Remaining (2)', '↻'],
  ] as const) {
    const mark = screen.getByText(label).previousElementSibling;
    expect(mark?.getAttribute('aria-hidden')).toBe('true');
    expect(mark?.textContent?.trim()).toBe(symbol);
  }
});

test('a_finding_that_differs_only_in_spacing_or_case_shows_no_before_line', async () => {
  comparison.value.steps[0]!.findings.remaining = [
    { a: 'Report  Effect sizes. ', b: 'report effect sizes.' },
    { a: 'Cite sources.', b: 'Cite primary sources.' },
  ];
  open();
  await screen.findByRole('heading', { name: 'Findings' });
  expect(screen.queryByText(/Before: Report/)).toBeNull();
  expect(screen.getByText('Before: Cite sources.')).toBeTruthy();
});

test('change_reports_are_offered_only_where_there_is_text_to_report_on', async () => {
  open();
  await screen.findByText('Sections that changed');
  expect(await screen.findByRole('button', { name: 'Write change reports' })).toBeTruthy();
  cleanup();
  comparison.value = { ...comparison.value, text_available: false, text_note: 'No text.' };
  open();
  await screen.findByText('No text.');
  expect(screen.queryByRole('button', { name: /change reports/i })).toBeNull();
});
