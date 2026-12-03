import { useEffect, useRef, useState } from 'react';
import { pickFolder } from '../services/dialogs';
import {
  checkReportName,
  defaultReportFolder,
  exportReport,
  FILE_EXISTS_MESSAGE,
  suggestReportName,
} from '../services/evaluation';

const messageOf = (reason: unknown, fallback: string) =>
  reason instanceof Error ? reason.message : fallback;

const join = (folder: string, name: string) =>
  /[\\/]$/.test(folder) ? `${folder}${name}` : `${folder}\\${name}`;

/**
 * Saves the report as a PDF: the folder is chosen with a picker (Documents at first), the name
 * starts as `report_YYYY_MM_DD.pdf` and can be replaced, and `.pdf` is added when it is missing.
 * An existing file is replaced only after the user agrees.
 */
export default function ExportPanel() {
  const [folder, setFolder] = useState<string | null>(null);
  const [name, setName] = useState('');
  const [saveAs, setSaveAs] = useState<{ name?: string; reason?: string }>({});
  const [busy, setBusy] = useState(false);
  const [confirmReplace, setConfirmReplace] = useState(false);
  const [status, setStatus] = useState<{ ok: boolean; text: string } | null>(null);
  const nameInput = useRef<HTMLInputElement>(null);

  // The first folder is Documents, and each folder gets a suggested name that is free in it.
  async function useFolder(next: string) {
    setFolder(next);
    setConfirmReplace(false);
    setStatus(null);
    try {
      setName(await suggestReportName(next, new Date()));
    } catch {
      setName('');
    }
  }

  useEffect(() => {
    let active = true;
    defaultReportFolder()
      .then((start) => {
        if (active) void useFolder(start);
      })
      .catch((reason) => {
        if (active) setStatus({ ok: false, text: messageOf(reason, 'Choose a folder.') });
      });
    return () => {
      active = false;
    };
  }, []);

  // The backend owns the name rules; this shows its answer as the user types.
  useEffect(() => {
    let active = true;
    setConfirmReplace(false);
    checkReportName(name)
      .then((final) => active && setSaveAs({ name: final }))
      .catch((reason) => active && setSaveAs({ reason: messageOf(reason, 'Invalid name.') }));
    return () => {
      active = false;
    };
  }, [name]);

  async function choose() {
    try {
      const picked = await pickFolder(folder ?? undefined);
      if (picked) await useFolder(picked);
    } catch (reason) {
      setStatus({ ok: false, text: messageOf(reason, 'The folder picker could not be opened.') });
    }
  }

  async function save(overwrite: boolean) {
    if (!folder || !saveAs.name) return;
    setBusy(true);
    setStatus(null);
    try {
      await exportReport(folder, name, overwrite);
      setConfirmReplace(false);
      setStatus({ ok: true, text: `The report was saved to ${join(folder, saveAs.name)}.` });
    } catch (reason) {
      if (messageOf(reason, '') === FILE_EXISTS_MESSAGE) setConfirmReplace(true);
      else setStatus({ ok: false, text: messageOf(reason, 'The report could not be exported.') });
    } finally {
      setBusy(false);
    }
  }

  const canExport = !busy && folder !== null && saveAs.name !== undefined;

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (canExport) void save(false);
      }}
      className="flex flex-col gap-2"
      aria-label="Export the report"
    >
      <div className="flex items-center gap-2 text-sm">
        <span className="font-medium">Folder:</span>
        <span data-testid="export-folder" className="flex-1 break-all">
          {folder ?? '…'}
        </span>
        <button
          type="button"
          onClick={() => void choose()}
          disabled={busy}
          className="rounded border px-3 py-1 text-sm"
        >
          Choose folder…
        </button>
      </div>
      <label htmlFor="export-name" className="text-sm font-medium">
        File name
      </label>
      <input
        id="export-name"
        ref={nameInput}
        value={name}
        onChange={(event) => setName(event.target.value)}
        disabled={busy}
        className="rounded border border-border px-2 py-1 text-sm"
      />
      {saveAs.reason ? (
        <p role="alert" className="text-sm text-red-700">
          {saveAs.reason}
        </p>
      ) : (
        folder &&
        saveAs.name && <p className="text-sm">Will be saved as: {join(folder, saveAs.name)}</p>
      )}
      {confirmReplace ? (
        <div role="alertdialog" aria-label="Replace the file" className="flex flex-col gap-2">
          <p className="text-sm">A file with this name already exists. Replace it?</p>
          <div className="flex gap-2">
            <button
              type="button"
              onClick={() => void save(true)}
              disabled={busy}
              className="rounded border px-3 py-1 text-sm"
            >
              Replace
            </button>
            <button
              type="button"
              onClick={() => {
                setConfirmReplace(false);
                nameInput.current?.focus();
              }}
              className="rounded border px-3 py-1 text-sm"
            >
              Choose another name
            </button>
          </div>
        </div>
      ) : (
        <button
          type="submit"
          disabled={!canExport}
          className="self-start rounded border px-3 py-1 text-sm"
        >
          {busy ? 'Exporting…' : 'Export PDF'}
        </button>
      )}
      {status && (
        <p
          role={status.ok ? 'status' : 'alert'}
          className={status.ok ? 'text-sm' : 'text-sm text-red-700'}
        >
          {status.text}
        </p>
      )}
    </form>
  );
}
