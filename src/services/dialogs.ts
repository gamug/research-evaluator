import { open } from '@tauri-apps/plugin-dialog';

/**
 * Opens the native file picker for a PDF or Word document. Resolves to the chosen path, or
 * `null` when the user cancels. The path still has to pass `inspectFile`.
 */
export async function pickDocument(): Promise<string | null> {
  const picked = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'PDF and Word documents', extensions: ['pdf', 'docx'] }],
  });
  return typeof picked === 'string' ? picked : null;
}

/**
 * Opens the native folder picker, starting at `start` when given. Resolves to the chosen folder,
 * or `null` when the user cancels.
 */
export async function pickFolder(start?: string): Promise<string | null> {
  const picked = await open({ multiple: false, directory: true, defaultPath: start });
  return typeof picked === 'string' ? picked : null;
}
