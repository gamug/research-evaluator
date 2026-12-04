import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import App from '../../src/App';

const data = vi.hoisted(() => ({
  projects: [] as Record<string, unknown>[],
  rows: [] as Record<string, unknown>[],
  loadFails: false,
  moved: [] as [number, number | null][],
  started: null as null | (() => void),
}));

const seed = () => {
  data.loadFails = false;
  data.moved = [];
  data.projects = [
    {
      id: 7,
      name: 'Thesis',
      created_at: '2026-01-01T00:00:00Z',
      revision_count: 2,
      last_revision_at: '2026-02-01T00:00:00Z',
      latest_overall: 4,
    },
  ];
  data.rows = [
    {
      revision_id: 1,
      project_id: 7,
      created_at: '2026-02-01T10:00:00Z',
      label: 'v1',
      file_name: 'thesis.docx',
      overall: 4,
    },
    {
      revision_id: 2,
      project_id: 7,
      created_at: '2026-02-02T10:00:00Z',
      label: 'v2',
      file_name: 'thesis.docx',
      overall: 4.5,
    },
    {
      revision_id: 3,
      project_id: null,
      created_at: '2026-02-03T10:00:00Z',
      label: 'loose',
      file_name: 'note.pdf',
      overall: 3,
    },
  ];
};

vi.mock('../../src/services/settings', () => ({
  saveApiKey: () => Promise.resolve(),
  hasApiKey: () => Promise.resolve(false),
  checkStoredApiKey: () => Promise.resolve(),
  getCostCap: () => Promise.resolve(0.5),
  getReportLanguage: () => Promise.resolve('en'),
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

// NewEvaluation is replaced by a stub that can finish a run, so the shell is tested alone.
vi.mock('../../src/pages/NewEvaluation', () => ({
  default: (props: {
    initialProjectId: number | null;
    onFinished: (r: { revisionId: number; projectId: number | null }) => void;
  }) => (
    <div>
      <h1>New evaluation</h1>
      <output aria-label="save to">{String(props.initialProjectId)}</output>
      <button onClick={() => props.onFinished({ revisionId: 2, projectId: 7 })}>finish run</button>
    </div>
  ),
}));

vi.mock('../../src/components/RevisionChat', () => ({ default: () => <div>Chat</div> }));

vi.mock('../../src/components/ExportPanel', () => ({
  default: () => <div>Export panel</div>,
}));

vi.mock('../../src/services/projects', () => ({
  listIndexStates: () => Promise.resolve([]),
  retryIndex: () => Promise.resolve(),
  onIndexState: () => Promise.resolve(() => {}),
  indexRevisionFromFile: () => Promise.resolve(),
  listProjects: () =>
    data.loadFails
      ? Promise.reject(new Error('The projects could not be loaded.'))
      : Promise.resolve(structuredClone(data.projects)),
  listRevisions: () =>
    data.loadFails
      ? Promise.reject(new Error('The projects could not be loaded.'))
      : Promise.resolve(structuredClone(data.rows)),
  projectTimeline: () => Promise.resolve([]),
  getRevision: () =>
    Promise.resolve({
      overall: 3.25,
      steps: [],
      metrics: {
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
      },
      language: 'en',
    }),
  createProject: () => Promise.resolve(1),
  cloneProject: () => {
    data.projects.push({
      id: 9,
      name: 'Thesis copy',
      created_at: '2026-03-01T00:00:00Z',
      revision_count: 0,
      last_revision_at: null,
      latest_overall: null,
    });
    return Promise.resolve(9);
  },
  renameProject: () => Promise.resolve(),
  renameRevision: () => Promise.resolve(),
  moveRevision: (id: number, projectId: number | null) => {
    data.moved.push([id, projectId]);
    const row = data.rows.find((r) => r.revision_id === id);
    if (row) row.project_id = projectId;
    return Promise.resolve();
  },
  deleteRevision: (id: number) => {
    data.rows = data.rows.filter((r) => r.revision_id !== id);
    return Promise.resolve();
  },
  deleteProject: (id: number) => {
    data.projects = data.projects.filter((p) => p.id !== id);
    data.rows = data.rows.filter((r) => r.project_id !== id);
    return Promise.resolve();
  },
}));

const consent = vi.hoisted(() => ({ accepted: true }));

vi.mock('../../src/services/consent', () => ({
  consentAccepted: () => Promise.resolve(consent.accepted),
  acceptConsent: () => Promise.resolve(),
}));

beforeEach(seed);
afterEach(() => {
  cleanup();
  consent.accepted = true;
});

const sidebar = () => screen.getByRole('navigation', { name: 'Projects and revisions' });

/** The sidebar row of a revision, opening its group first when it is collapsed. */
async function row(label: string) {
  const name = new RegExp(`^${label},`);
  await within(sidebar()).findAllByRole('button', { name: /^(Thesis|Unfiled),/ });
  if (!within(sidebar()).queryByRole('button', { name })) {
    const group = label === 'loose' ? /^Unfiled,/ : /^Thesis,/;
    const header = within(sidebar()).getByRole('button', { name: group });
    if (header.getAttribute('aria-expanded') === 'false') fireEvent.click(header);
  }
  return within(sidebar()).findByRole('button', { name });
}

const overview = () =>
  within(sidebar()).findByRole('button', { name: 'Open the overview of Thesis' });

test('the_app_starts_on_new_evaluation_with_the_sidebar_beside_it', async () => {
  render(<App />);
  expect(await screen.findByRole('heading', { name: 'New evaluation' })).toBeTruthy();
  expect(sidebar()).toBeTruthy();
  expect(await overview()).toBeTruthy();
});

test('finishing_an_evaluation_lands_on_the_new_revision_report_selected_in_the_sidebar', async () => {
  render(<App />);
  fireEvent.click(await screen.findByRole('button', { name: 'finish run' }));
  expect(await screen.findByRole('heading', { name: 'v2' })).toBeTruthy();
  expect(screen.getByRole('tab', { name: 'Report' }).getAttribute('aria-selected')).toBe('true');
  expect((await row('v2')).getAttribute('aria-current')).toBe('page');
});

test('the_export_panel_is_offered_on_the_revision_just_evaluated_and_not_on_others', async () => {
  render(<App />);
  fireEvent.click(await screen.findByRole('button', { name: 'finish run' }));
  expect(await screen.findByText('Export panel')).toBeTruthy();
  fireEvent.click(await row('v1'));
  await screen.findByRole('heading', { name: 'v1' });
  expect(screen.queryByText('Export panel')).toBeNull();
});

test('an_unfiled_revision_can_be_moved_into_a_project_and_the_tree_updates', async () => {
  render(<App />);
  fireEvent.click(await row('loose'));
  await screen.findByRole('heading', { name: 'loose' });
  expect(screen.getByLabelText('Revision loose').textContent).toContain('Unfiled');
  fireEvent.click(screen.getByRole('button', { name: 'Move to project' }));
  fireEvent.change(screen.getByRole('combobox'), { target: { value: '7' } });
  fireEvent.click(screen.getByRole('button', { name: 'Move' }));
  await waitFor(() => expect(data.moved).toEqual([[3, 7]]));
  await waitFor(() =>
    expect(screen.getByLabelText('Revision loose').textContent).toContain('Thesis'),
  );
});

test('deleting_the_open_revision_selects_its_project', async () => {
  render(<App />);
  fireEvent.click(await row('v1'));
  await screen.findByRole('heading', { name: 'v1' });
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  fireEvent.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }));
  expect(await screen.findByRole('heading', { name: 'Thesis' })).toBeTruthy();
});

test('deleting_the_open_project_selects_new_evaluation', async () => {
  render(<App />);
  fireEvent.click(await overview());
  await screen.findByRole('heading', { name: 'Thesis' });
  fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
  fireEvent.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }));
  expect(await screen.findByRole('heading', { name: 'New evaluation' })).toBeTruthy();
});

test('cloning_selects_the_copy', async () => {
  render(<App />);
  fireEvent.click(await overview());
  await screen.findByRole('heading', { name: 'Thesis' });
  fireEvent.click(screen.getByRole('button', { name: 'Clone' }));
  fireEvent.click(screen.getByRole('button', { name: 'Create copy' }));
  expect(await screen.findByRole('heading', { name: 'Thesis copy' })).toBeTruthy();
});

test('a_stale_selection_falls_back_to_new_evaluation', async () => {
  render(<App />);
  fireEvent.click(await row('v1'));
  await screen.findByRole('heading', { name: 'v1' });
  data.rows = data.rows.filter((r) => r.revision_id !== 1);
  fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
  fireEvent.change(screen.getByLabelText('New name for v1'), { target: { value: 'x' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save name' }));
  expect(await screen.findByRole('heading', { name: 'New evaluation' })).toBeTruthy();
});

test('new_evaluation_is_behind_the_consent_gate', async () => {
  consent.accepted = false;
  render(<App />);
  expect(await screen.findByRole('dialog')).toBeTruthy();
  expect(screen.queryByRole('heading', { name: 'New evaluation' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'I understand and accept' }));
  expect(await screen.findByRole('heading', { name: 'New evaluation' })).toBeTruthy();
});

test('a_failed_load_shows_load_again_and_keeps_the_last_data', async () => {
  render(<App />);
  await overview();
  data.loadFails = true;
  fireEvent.click(screen.getByRole('button', { name: 'finish run' }));
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toContain('could not be loaded');
  expect(await overview()).toBeTruthy();
  data.loadFails = false;
  fireEvent.click(within(alert).getByRole('button', { name: 'Load again' }));
  await waitFor(() => expect(screen.queryByRole('alert')).toBeNull());
});

test('settings_opens_from_the_sidebar', async () => {
  render(<App />);
  fireEvent.click(await within(sidebar()).findByRole('button', { name: 'Settings' }));
  expect(await screen.findByLabelText('DeepSeek API key')).toBeTruthy();
});

test('the_project_overview_is_not_shown_until_the_list_is_loaded', async () => {
  render(<App />);
  expect(screen.queryByText('No revisions yet.')).toBeNull();
  fireEvent.click(await overview());
  await screen.findByRole('heading', { name: 'Thesis' });
  expect(screen.queryByText('No revisions yet.')).toBeNull();
});

test('choosing_compare_with_in_the_header_moves_the_focus_to_the_compare_picker', async () => {
  render(<App />);
  fireEvent.click(await row('v1'));
  await screen.findByRole('heading', { name: 'v1' });
  fireEvent.click(screen.getByRole('button', { name: 'Compare with…' }));
  await waitFor(() => expect(document.activeElement?.tagName).toBe('SELECT'));
});

test('new_evaluation_from_another_project_preselects_that_project', async () => {
  render(<App />);
  fireEvent.click(await overview());
  await screen.findByRole('heading', { name: 'Thesis' });
  fireEvent.click(screen.getByRole('button', { name: 'New revision' }));
  expect((await screen.findByLabelText('save to')).textContent).toBe('7');
});

test('a_finished_run_whose_reload_failed_keeps_its_landing_until_the_list_loads_again', async () => {
  // The run stores revision 2, which the list read before it does not have.
  const stored = data.rows.find((r) => r.revision_id === 2)!;
  data.rows = data.rows.filter((r) => r.revision_id !== 2);
  render(<App />);
  await overview();
  data.loadFails = true;
  fireEvent.click(screen.getByRole('button', { name: 'finish run' }));
  const alert = await screen.findByRole('alert');
  await act(async () => {
    await new Promise((resolve) => setTimeout(resolve, 50));
  });
  // The new revision is not in the old list, but the screen must not drop back to New evaluation.
  expect(screen.queryByRole('heading', { name: 'New evaluation' })).toBeNull();
  data.loadFails = false;
  data.rows = [...data.rows, stored];
  fireEvent.click(within(alert).getByRole('button', { name: 'Load again' }));
  expect(await screen.findByRole('heading', { name: 'v2' })).toBeTruthy();
});
