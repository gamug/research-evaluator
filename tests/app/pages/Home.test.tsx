// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import Home from '../../../src/pages/Home';

afterEach(cleanup);

test('home_shows_the_application_title', () => {
  render(<Home />);
  expect(screen.getByRole('heading', { name: 'Research Evaluation Assistant' })).toBeTruthy();
});
