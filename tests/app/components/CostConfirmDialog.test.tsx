import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import CostConfirmDialog from '../../../src/components/CostConfirmDialog';

afterEach(cleanup);

const estimate = {
  estimate: { input_tokens: 1234567, output_tokens: 7000, usd: 0.8123, calls: 7, over_limit: [] },
  cap_usd: 0.5,
  needs_confirmation: true,
};

test('the_dialog_shows_the_estimate_labelled_as_an_estimate_and_the_cap', () => {
  render(<CostConfirmDialog estimate={estimate} onConfirm={() => {}} onDecline={() => {}} />);
  const text = screen.getByRole('dialog').textContent ?? '';
  expect(text).toContain('$0.81');
  expect(text).toContain('an estimate');
  expect(text).toContain('Your cap is $0.50');
  expect(text).toContain('1,234,567');
});

test('declining_calls_only_the_decline_handler_and_confirming_only_the_confirm_handler', () => {
  const onConfirm = vi.fn();
  const onDecline = vi.fn();
  render(<CostConfirmDialog estimate={estimate} onConfirm={onConfirm} onDecline={onDecline} />);
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(onDecline).toHaveBeenCalledTimes(1);
  expect(onConfirm).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Evaluate anyway' }));
  expect(onConfirm).toHaveBeenCalledTimes(1);
});

test('the_safe_choice_has_the_focus', () => {
  render(<CostConfirmDialog estimate={estimate} onConfirm={() => {}} onDecline={() => {}} />);
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Cancel' }));
});
