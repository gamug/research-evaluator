import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import Timeline from '../../../src/components/Timeline';

afterEach(cleanup);

const points = [
  {
    revision_id: 2,
    created_at: '2026-02-10T10:00:00Z',
    label: 'second',
    file_name: null,
    overall: 4,
  },
  {
    revision_id: 1,
    created_at: '2026-01-10T10:00:00Z',
    label: 'first',
    file_name: null,
    overall: 3,
  },
  {
    revision_id: 3,
    created_at: '2026-03-10T10:00:00Z',
    label: null,
    file_name: null,
    overall: null,
  },
];

test('three_revisions_show_three_ordered_points', () => {
  // The component draws the points in the order given; later dates sit further right.
  const { container } = render(<Timeline points={points} selected={[]} onToggle={() => {}} />);
  const buttons = screen.getAllByRole('button');
  expect(buttons).toHaveLength(3);
  const xs = Array.from(container.querySelectorAll('circle')).map((c) =>
    Number(c.getAttribute('cx')),
  );
  // second (Feb) is right of first (Jan) and left of the third (Mar).
  expect(xs[1]!).toBeLessThan(xs[0]!);
  expect(xs[0]!).toBeLessThan(xs[2]!);
  expect(buttons[0]!.getAttribute('aria-label')).toBe('second, 2026-02-10, 4.0 of 5');
  expect(buttons[2]!.getAttribute('aria-label')).toBe('Revision #3, 2026-03-10, no score');
});

test('a_higher_score_is_drawn_higher', () => {
  const { container } = render(<Timeline points={points} selected={[]} onToggle={() => {}} />);
  const ys = Array.from(container.querySelectorAll('circle')).map((c) =>
    Number(c.getAttribute('cy')),
  );
  expect(ys[0]!).toBeLessThan(ys[1]!);
});

test('a_click_toggles_a_point_and_the_selected_one_is_marked', () => {
  const onToggle = vi.fn();
  render(<Timeline points={points} selected={[1]} onToggle={onToggle} />);
  const first = screen.getByRole('button', { name: /^first,/ });
  expect(first.getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByRole('button', { name: /^second,/ }).getAttribute('aria-pressed')).toBe(
    'false',
  );
  fireEvent.click(screen.getByRole('button', { name: /^second,/ }));
  expect(onToggle).toHaveBeenCalledWith(2);
});

test('points_are_reachable_by_keyboard', () => {
  const onToggle = vi.fn();
  render(<Timeline points={points} selected={[]} onToggle={onToggle} />);
  for (const button of screen.getAllByRole('button')) {
    expect(button.getAttribute('tabindex')).toBe('0');
  }
  const first = screen.getByRole('button', { name: /^first,/ });
  fireEvent.keyDown(first, { key: 'Enter' });
  fireEvent.keyDown(first, { key: ' ' });
  fireEvent.keyDown(first, { key: 'a' });
  expect(onToggle.mock.calls).toEqual([[1], [1]]);
});

test('one_revision_is_drawn_in_the_middle', () => {
  const { container } = render(
    <Timeline points={[points[0]!]} selected={[]} onToggle={() => {}} />,
  );
  expect(container.querySelector('circle')!.getAttribute('cx')).toBe('320');
});
