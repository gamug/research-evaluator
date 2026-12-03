import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import CompareView from '../../../src/components/CompareView';

const comparison = vi.hoisted(() => ({
  value: {
    a: { revision_id: 1, created_at: '2026-01-01T10:00:00Z', label: 'first draft' },
    b: { revision_id: 2, created_at: '2026-02-01T10:00:00Z', label: null },
    overall_a: 3,
    overall_b: 4,
    overall_delta: 1,
    steps: [
      { step: 'problem', a: 'scored', b: 'scored', a_score: 3, b_score: 4.5, delta: 1.5 },
      { step: 'results', a: 'scored', b: 'scored', a_score: 4, b_score: 3, delta: -1 },
      { step: 'objectives', a: 'scored', b: 'scored', a_score: 3, b_score: 3, delta: 0 },
      { step: 'methodology', a: 'not_found', b: 'scored', a_score: null, b_score: 3, delta: null },
    ],
    metrics: [
      { metric: 'pages', a: null, b: null, delta: null },
      { metric: 'words', a: 1000, b: 1400, delta: 400 },
      { metric: 'tables', a: 3, b: 1, delta: -2 },
    ],
    sections: [
      { section: 'problem', change: 'changed' },
      { section: 'results', change: 'unchanged' },
      { section: 'conclusions', change: 'added' },
    ],
  },
  asked: [] as number[][],
}));

vi.mock('../../../src/services/projects', () => ({
  compareRevisions: (a: number, b: number) => {
    comparison.asked.push([a, b]);
    return Promise.resolve(comparison.value);
  },
}));

afterEach(() => {
  cleanup();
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
