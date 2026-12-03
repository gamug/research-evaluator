import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import FileDropZone from '../../../src/components/FileDropZone';

const mocks = vi.hoisted(() => ({
  inspect: (() => Promise.resolve('pdf')) as (path: string) => Promise<string>,
  pick: (() => Promise.resolve(null)) as () => Promise<string | null>,
  drop: null as null | ((event: { payload: { type: string; paths?: string[] } }) => void),
}));

vi.mock('../../../src/services/evaluation', () => ({
  inspectFile: (path: string) => mocks.inspect(path),
}));
vi.mock('../../../src/services/dialogs', () => ({
  pickDocument: () => mocks.pick(),
}));
vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: (handler: NonNullable<typeof mocks.drop>) => {
      mocks.drop = handler;
      return Promise.resolve(() => {
        mocks.drop = null;
      });
    },
  }),
}));

beforeEach(() => {
  mocks.inspect = () => Promise.resolve('pdf');
  mocks.pick = () => Promise.resolve(null);
  mocks.drop = null;
});
afterEach(cleanup);

async function dropFile(path: string) {
  await waitFor(() => expect(mocks.drop).not.toBeNull());
  mocks.drop!({ payload: { type: 'drop', paths: [path] } });
}

test('drop_zone_shows_the_reason_for_an_invalid_file', async () => {
  mocks.inspect = () => Promise.reject(new Error('The file has no text to evaluate.'));
  render(<FileDropZone onFile={() => {}} />);
  await dropFile('C:/scan.pdf');
  expect((await screen.findByRole('alert')).textContent).toContain('no text to evaluate');
});

test('drop_zone_starts_nothing_for_an_invalid_file', async () => {
  const onFile = vi.fn();
  mocks.inspect = () =>
    Promise.reject(new Error('Only PDF and Word (.docx) files can be evaluated.'));
  render(<FileDropZone onFile={onFile} />);
  await dropFile('C:/notes.txt');
  await screen.findByRole('alert');
  expect(onFile).not.toHaveBeenCalled();
});

test('a_valid_file_is_passed_on_with_its_kind', async () => {
  const onFile = vi.fn();
  render(<FileDropZone onFile={onFile} />);
  await dropFile('C:/paper.pdf');
  await waitFor(() => expect(onFile).toHaveBeenCalledWith('C:/paper.pdf', 'pdf'));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('only_the_first_of_several_dropped_files_is_checked', async () => {
  const seen: string[] = [];
  mocks.inspect = (path) => {
    seen.push(path);
    return Promise.resolve('pdf');
  };
  render(<FileDropZone onFile={() => {}} />);
  await waitFor(() => expect(mocks.drop).not.toBeNull());
  mocks.drop!({ payload: { type: 'drop', paths: ['C:/a.pdf', 'C:/b.pdf'] } });
  await waitFor(() => expect(seen).toEqual(['C:/a.pdf']));
});

test('a_typed_path_is_checked_too', async () => {
  const onFile = vi.fn();
  render(<FileDropZone onFile={onFile} />);
  fireEvent.change(screen.getByLabelText('File path'), { target: { value: 'C:/paper.docx' } });
  fireEvent.click(screen.getByRole('button', { name: 'Check file' }));
  await waitFor(() => expect(onFile).toHaveBeenCalledWith('C:/paper.docx', 'pdf'));
});

test('a_cancelled_picker_changes_nothing', async () => {
  const inspect = vi.fn(() => Promise.resolve('pdf'));
  mocks.inspect = inspect;
  const onFile = vi.fn();
  render(<FileDropZone onFile={onFile} />);
  fireEvent.click(screen.getByRole('button', { name: 'Browse…' }));
  await waitFor(() =>
    expect((screen.getByRole('button', { name: 'Browse…' }) as HTMLButtonElement).disabled).toBe(
      false,
    ),
  );
  expect(inspect).not.toHaveBeenCalled();
  expect(onFile).not.toHaveBeenCalled();
  expect(screen.queryByRole('alert')).toBeNull();
});

test('a_picked_file_goes_through_the_same_check_as_a_dropped_one', async () => {
  mocks.pick = () => Promise.resolve('C:/docs/thesis.docx');
  const inspect = vi.fn(() => Promise.resolve('docx'));
  mocks.inspect = inspect;
  const onFile = vi.fn();
  render(<FileDropZone onFile={onFile} />);
  fireEvent.click(screen.getByRole('button', { name: 'Browse…' }));
  await waitFor(() => expect(onFile).toHaveBeenCalledWith('C:/docs/thesis.docx', 'docx'));
  expect(inspect).toHaveBeenCalledWith('C:/docs/thesis.docx');
});

test('a_picked_invalid_file_shows_its_reason', async () => {
  mocks.pick = () => Promise.resolve('C:/scan.pdf');
  mocks.inspect = () => Promise.reject(new Error('The file has no text to evaluate.'));
  const onFile = vi.fn();
  render(<FileDropZone onFile={onFile} />);
  fireEvent.click(screen.getByRole('button', { name: 'Browse…' }));
  expect((await screen.findByRole('alert')).textContent).toContain('no text to evaluate');
  expect(onFile).not.toHaveBeenCalled();
});

test('a_picker_failure_is_shown', async () => {
  mocks.pick = () => Promise.reject(new Error('The picker could not be opened.'));
  render(<FileDropZone onFile={() => {}} />);
  fireEvent.click(screen.getByRole('button', { name: 'Browse…' }));
  expect((await screen.findByRole('alert')).textContent).toContain('picker could not be opened');
});
