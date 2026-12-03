import { useEffect, useRef, useState, type FormEvent } from 'react';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { pickDocument } from '../services/dialogs';
import { inspectFile, type FileKind } from '../services/evaluation';

/**
 * Takes a PDF or Word file by drag and drop (or a typed path), checks it locally and passes it on
 * only when it can be evaluated. An invalid file shows its reason and starts nothing.
 */
export default function FileDropZone({
  onFile,
}: {
  onFile: (path: string, kind: FileKind) => void;
}) {
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [path, setPath] = useState('');
  const [over, setOver] = useState(false);
  const onFileRef = useRef(onFile);
  onFileRef.current = onFile;
  // A newer check replaces an older one, so a slow answer never overwrites a newer file's result.
  const latest = useRef(0);

  async function check(candidate: string) {
    const id = ++latest.current;
    setBusy(true);
    setError(null);
    try {
      const kind = await inspectFile(candidate);
      if (id === latest.current) onFileRef.current(candidate, kind);
    } catch (reason) {
      if (id === latest.current) {
        setError(reason instanceof Error ? reason.message : 'The file could not be checked.');
      }
    } finally {
      if (id === latest.current) setBusy(false);
    }
  }

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        const payload = event.payload;
        if (payload.type === 'over') setOver(true);
        else if (payload.type === 'leave') setOver(false);
        else if (payload.type === 'drop') {
          setOver(false);
          const first = payload.paths[0];
          if (first) void check(first);
        }
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {});
    return () => {
      active = false;
      unlisten?.();
    };
    // `check` only uses refs and stable setters.
  }, []);

  async function browse() {
    setError(null);
    let picked: string | null;
    try {
      picked = await pickDocument();
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : 'The file picker could not be opened.');
      return;
    }
    if (picked) void check(picked);
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (path.trim()) void check(path.trim());
  }

  return (
    <section
      aria-label="Choose a file"
      className={`rounded-lg border-2 border-dashed p-6 ${over ? 'border-blue-500' : 'border-gray-300'}`}
    >
      <p className="mb-3 text-sm">
        Drop a PDF or Word (.docx) file here, browse for it, or type its path.
      </p>
      <button
        type="button"
        onClick={() => void browse()}
        disabled={busy}
        className="mb-3 rounded border px-3 py-1 text-sm"
      >
        Browse…
      </button>
      <form onSubmit={submit} className="flex gap-2">
        <label className="sr-only" htmlFor="file-path">
          File path
        </label>
        <input
          id="file-path"
          value={path}
          onChange={(event) => setPath(event.target.value)}
          disabled={busy}
          className="flex-1 rounded border px-2 py-1 text-sm"
        />
        <button type="submit" disabled={busy} className="rounded border px-3 py-1 text-sm">
          Check file
        </button>
      </form>
      {error && (
        <p role="alert" className="mt-3 text-sm text-red-700">
          {error}
        </p>
      )}
    </section>
  );
}
