import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import App from '../../src/App';

afterEach(cleanup);

test('app_opens_the_settings_page_from_the_navigation', () => {
  render(<App />);
  expect(screen.getByRole('heading', { name: 'Research Evaluation Assistant' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByLabelText('DeepSeek API key')).toBeTruthy();
});
