import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import IndexStatus from '../../../src/components/IndexStatus';

afterEach(cleanup);

test('a_revision_being_indexed_says_so', () => {
  for (const state of ['pending', 'indexing'] as const) {
    render(<IndexStatus state={state} error={null} onRetry={() => {}} />);
    expect(screen.getByRole('status').textContent).toBe('Indexing…');
    cleanup();
  }
});

test('a_ready_revision_is_ready_for_chat', () => {
  render(<IndexStatus state="ready" error={null} onRetry={() => {}} />);
  expect(screen.getByRole('status').textContent).toBe('Ready for chat');
  expect(screen.queryByRole('button')).toBeNull();
});

test('a_failed_index_offers_retry', () => {
  const onRetry = vi.fn();
  render(<IndexStatus state="failed" error="The model failed." onRetry={onRetry} />);
  expect(screen.getByText(/Indexing failed/)).toBeTruthy();
  // The reason is available without cluttering the list.
  expect(screen.getByText(/Indexing failed/).getAttribute('title')).toBe('The model failed.');
  fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
  expect(onRetry).toHaveBeenCalledTimes(1);
});

test('the_reason_is_the_retry_buttons_description', () => {
  render(<IndexStatus state="failed" error="The model failed." onRetry={() => {}} />);
  const button = screen.getByRole('button', { name: 'Retry' });
  const described = button.getAttribute('aria-describedby');
  expect(described).toBeTruthy();
  expect(document.getElementById(described ?? '')?.textContent).toBe('The model failed.');
});

test('a_revision_without_an_index_shows_nothing', () => {
  const { container } = render(<IndexStatus state="none" error={null} onRetry={() => {}} />);
  expect(container.textContent).toBe('');
});
