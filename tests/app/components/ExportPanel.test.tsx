import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import ExportPanel from '../../../src/components/ExportPanel';

const mocks = vi.hoisted(() => ({
  exportReport: vi.fn(),
  suggest: vi.fn(),
  pickFolder: vi.fn(),
}));

vi.mock('../../../src/services/evaluation', () => ({
  FILE_EXISTS_MESSAGE: 'The file already exists.',
  defaultReportFolder: () => Promise.resolve('C:\\Docs'),
  suggestReportName: (folder: string, date: Date) => mocks.suggest(folder, date),
  checkReportName: (name: string) =>
    name.includes('?')
      ? Promise.reject(new Error('The file name cannot contain the character ?.'))
      : name.trim() === ''
        ? Promise.reject(new Error('Enter a file name.'))
        : Promise.resolve(/\.pdf$/i.test(name) ? name : `${name}.pdf`),
  exportReport: (f: string, n: string, o: boolean) => mocks.exportReport(f, n, o),
}));
vi.mock('../../../src/services/dialogs', () => ({
  pickFolder: (start?: string) => mocks.pickFolder(start),
}));

beforeEach(() => {
  vi.useRealTimers();
  mocks.exportReport.mockReset().mockResolvedValue(undefined);
  mocks.suggest.mockReset().mockImplementation((folder: string, date: Date) => {
    const pad = (n: number) => String(n).padStart(2, '0');
    return Promise.resolve(
      `report_${date.getFullYear()}_${pad(date.getMonth() + 1)}_${pad(date.getDate())}.pdf`,
    );
  });
  mocks.pickFolder.mockReset().mockResolvedValue(null);
});
afterEach(cleanup);

const nameBox = () => screen.getByLabelText('File name') as HTMLInputElement;
const exportButton = () => screen.getByRole('button', { name: 'Export PDF' }) as HTMLButtonElement;

async function ready() {
  render(<ExportPanel />);
  await waitFor(() => expect(nameBox().value).not.toBe(''));
  // The export button turns on once the name check has answered.
  await waitFor(() => expect(exportButton().disabled).toBe(false));
}

test('the_name_starts_as_a_report_name_with_todays_date', async () => {
  await ready();
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, '0');
  expect(nameBox().value).toBe(
    `report_${d.getFullYear()}_${pad(d.getMonth() + 1)}_${pad(d.getDate())}.pdf`,
  );
  expect(screen.getByTestId('export-folder').textContent).toBe('C:\\Docs');
});

test('a_custom_name_is_kept', async () => {
  await ready();
  fireEvent.change(nameBox(), { target: { value: 'thesis' } });
  await screen.findByText('Will be saved as: C:\\Docs\\thesis.pdf');
  fireEvent.click(exportButton());
  await waitFor(() => expect(mocks.exportReport).toHaveBeenCalled());
  expect(nameBox().value).toBe('thesis');
});

test('the_preview_adds_the_pdf_extension', async () => {
  await ready();
  fireEvent.change(nameBox(), { target: { value: 'notes' } });
  expect(await screen.findByText('Will be saved as: C:\\Docs\\notes.pdf')).toBeTruthy();
  fireEvent.change(nameBox(), { target: { value: 'notes.pdf' } });
  expect(await screen.findByText('Will be saved as: C:\\Docs\\notes.pdf')).toBeTruthy();
});

test('choose_folder_changes_the_destination_and_the_suggestion', async () => {
  await ready();
  mocks.pickFolder.mockResolvedValue('D:\\Reports');
  mocks.suggest.mockResolvedValue('report_2026_12_03_2.pdf');
  fireEvent.click(screen.getByRole('button', { name: 'Choose folder…' }));
  await waitFor(() => expect(screen.getByTestId('export-folder').textContent).toBe('D:\\Reports'));
  await waitFor(() => expect(nameBox().value).toBe('report_2026_12_03_2.pdf'));
  expect(mocks.pickFolder).toHaveBeenCalledWith('C:\\Docs');
  expect(mocks.suggest).toHaveBeenLastCalledWith('D:\\Reports', expect.any(Date));
});

test('a_cancelled_folder_picker_changes_nothing', async () => {
  await ready();
  const before = nameBox().value;
  const calls = mocks.suggest.mock.calls.length;
  fireEvent.click(screen.getByRole('button', { name: 'Choose folder…' }));
  await waitFor(() => expect(mocks.pickFolder).toHaveBeenCalled());
  expect(screen.getByTestId('export-folder').textContent).toBe('C:\\Docs');
  expect(nameBox().value).toBe(before);
  expect(mocks.suggest.mock.calls.length).toBe(calls);
});

test('a_refused_name_shows_why_and_disables_export', async () => {
  await ready();
  fireEvent.change(nameBox(), { target: { value: 'what?' } });
  expect((await screen.findByRole('alert')).textContent).toContain('cannot contain');
  await waitFor(() => expect(exportButton().disabled).toBe(true));
  expect(screen.queryByText(/Will be saved as/)).toBeNull();
});

test('an_existing_file_asks_before_replacing', async () => {
  await ready();
  mocks.exportReport.mockRejectedValueOnce(new Error('The file already exists.'));
  fireEvent.click(exportButton());
  await screen.findByText('A file with this name already exists. Replace it?');
  expect(mocks.exportReport).toHaveBeenCalledTimes(1);
  expect(mocks.exportReport.mock.calls[0]?.[2]).toBe(false);

  fireEvent.click(screen.getByRole('button', { name: 'Choose another name' }));
  expect(screen.queryByText(/already exists/)).toBeNull();
  expect(mocks.exportReport).toHaveBeenCalledTimes(1);

  mocks.exportReport.mockRejectedValueOnce(new Error('The file already exists.'));
  fireEvent.click(exportButton());
  fireEvent.click(await screen.findByRole('button', { name: 'Replace' }));
  await screen.findByText(/was saved to/);
  expect(mocks.exportReport).toHaveBeenLastCalledWith('C:\\Docs', nameBox().value, true);
});

test('export_sends_the_folder_the_name_and_the_overwrite_flag', async () => {
  await ready();
  fireEvent.change(nameBox(), { target: { value: 'final' } });
  await screen.findByText(/final\.pdf/);
  fireEvent.click(exportButton());
  await screen.findByText('The report was saved to C:\\Docs\\final.pdf.');
  expect(mocks.exportReport).toHaveBeenCalledWith('C:\\Docs', 'final', false);
});

test('an_export_failure_is_shown', async () => {
  await ready();
  mocks.exportReport.mockRejectedValueOnce(new Error('The folder C:\\Docs does not exist.'));
  fireEvent.click(exportButton());
  expect(await screen.findByText(/does not exist/)).toBeTruthy();
});
