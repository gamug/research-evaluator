import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import App from '../../src/App';

vi.mock('../../src/services/settings', () => ({
  saveApiKey: () => Promise.resolve(),
  hasApiKey: () => Promise.resolve(false),
  checkStoredApiKey: () => Promise.resolve(),
  getCostCap: () => Promise.resolve(0.5),
  getReportLanguage: () => Promise.resolve('en'),
  getPersistEvaluations: () => Promise.resolve(false),
  setPersistEvaluations: () => Promise.resolve(),
  setReportLanguage: () => Promise.resolve(),
  setCostCap: () => Promise.resolve(),
}));

vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));
vi.mock('@tauri-apps/api/event', () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock('../../src/services/evaluation', () => ({
  inspectFile: () => Promise.resolve('pdf'),
  estimateEvaluation: () => Promise.reject(new Error('not used')),
  startEvaluation: () => Promise.reject(new Error('not used')),
  retrySteps: () => Promise.reject(new Error('not used')),
  exportReport: () => Promise.reject(new Error('not used')),
  cancelEvaluation: () => Promise.resolve(false),
  FILE_EXISTS_MESSAGE: 'The file already exists.',
  defaultReportFolder: () => Promise.resolve('C:\\Docs'),
  suggestReportName: () => Promise.resolve('report.pdf'),
  checkReportName: (n: string) => Promise.resolve(n),
}));

vi.mock('../../src/services/projects', () => ({
  listIndexStates: () => Promise.resolve([]),
  retryIndex: () => Promise.resolve(),
  onIndexState: () => Promise.resolve(() => {}),
  listProjects: () =>
    Promise.resolve([
      {
        id: 7,
        name: 'Thesis',
        created_at: '2026-01-01T00:00:00Z',
        revision_count: 1,
        last_revision_at: '2026-02-01T00:00:00Z',
        latest_overall: 4,
      },
    ]),
  projectTimeline: () =>
    Promise.resolve([
      {
        revision_id: 1,
        created_at: '2026-02-01T10:00:00Z',
        label: 'v1',
        file_name: 'thesis.docx',
        overall: 4,
      },
    ]),
  createProject: () => Promise.resolve(1),
  cloneProject: () => Promise.resolve(2),
  renameProject: () => Promise.resolve(),
  deleteProject: () => Promise.resolve(),
}));

const consent = vi.hoisted(() => ({ accepted: true }));

vi.mock('../../src/services/consent', () => ({
  consentAccepted: () => Promise.resolve(consent.accepted),
  acceptConsent: () => Promise.resolve(),
}));

afterEach(() => {
  cleanup();
  consent.accepted = true;
});

test('app_opens_the_settings_page_from_the_navigation', async () => {
  render(<App />);
  expect(
    await screen.findByRole('heading', { name: 'Research Evaluation Assistant' }),
  ).toBeTruthy();
  expect(screen.queryByLabelText('DeepSeek API key')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByLabelText('DeepSeek API key')).toBeTruthy();
});

test('app_opens_the_projects_page_from_the_navigation', async () => {
  render(<App />);
  fireEvent.click(screen.getByRole('button', { name: 'Projects' }));
  expect(await screen.findByRole('heading', { name: 'Projects' })).toBeTruthy();
});

test('app_marks_the_current_page_in_the_navigation', () => {
  render(<App />);
  expect(screen.getByRole('button', { name: 'Home' }).getAttribute('aria-current')).toBe('page');
  fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByRole('button', { name: 'Settings' }).getAttribute('aria-current')).toBe(
    'page',
  );
  expect(screen.getByRole('button', { name: 'Home' }).getAttribute('aria-current')).toBeNull();
});

test('app_blocks_the_home_page_until_consent_is_accepted', async () => {
  consent.accepted = false;
  render(<App />);
  expect(await screen.findByRole('dialog')).toBeTruthy();
  expect(screen.queryByRole('heading', { name: 'Research Evaluation Assistant' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'I understand and accept' }));
  expect(
    await screen.findByRole('heading', { name: 'Research Evaluation Assistant' }),
  ).toBeTruthy();
});

test('new_revision_preselects_the_project', async () => {
  render(<App />);
  fireEvent.click(screen.getByRole('button', { name: 'Projects' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Thesis' }));
  fireEvent.click(await screen.findByRole('button', { name: 'New revision' }));
  const select = (await screen.findByLabelText('Project')) as HTMLSelectElement;
  await screen.findByRole('option', { name: 'Thesis' });
  expect(select.value).toBe('7');
});
