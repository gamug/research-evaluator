import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import FileDropZone from '../../../src/components/FileDropZone';

const mocks = vi.hoisted(() => ({
  inspect: (() => Promise.resolve('pdf')) as (path: string) => Promise<string>,
  drop: null as null | ((event: { payload: { type: string; paths?: string[] } }) => void),
}));

vi.mock('../../../src/services/evaluation', () => ({
  inspectFile: (path: string) => mocks.inspect(path),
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
