import { beforeEach, expect, test, vi } from 'vitest';

const open = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/plugin-dialog', () => ({ open }));

import { pickDocument } from '../../../src/services/dialogs';

beforeEach(() => open.mockReset());

test('browse_opens_the_picker_with_pdf_and_word_filters', async () => {
  open.mockResolvedValue('C:/docs/a.pdf');
  expect(await pickDocument()).toBe('C:/docs/a.pdf');
  expect(open).toHaveBeenCalledWith({
    multiple: false,
    directory: false,
    filters: [{ name: 'PDF and Word documents', extensions: ['pdf', 'docx'] }],
  });
});

test('a_cancelled_picker_resolves_to_null', async () => {
  open.mockResolvedValue(null);
  expect(await pickDocument()).toBeNull();
});
