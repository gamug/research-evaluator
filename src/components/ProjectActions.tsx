import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import {
  cloneProject,
  deleteProject,
  renameProject,
  type ProjectSummary,
} from '../services/projects';

type Props = {
  project: ProjectSummary;
  /** `bar` shows the actions in a row; `menu` hides them behind one button (a sidebar row). */
  variant: 'bar' | 'menu';
  /** After a rename, so the lists can be read again. */
  onChanged: () => void;
  onDeleted: () => void;
  /** After a clone, with the id of the new project. */
  onCloned: (newId: number) => void;
};

type Mode = 'rename' | 'clone' | 'delete';

const button = 'rounded border border-border px-3 py-1 text-sm';

/** What goes with a project when it is deleted, in words. */
function deletion(project: ProjectSummary) {
  const count = project.revision_count;
  const what = count === 0 ? '' : ` and its ${count} ${count === 1 ? 'revision' : 'revisions'}`;
  return `Delete the project "${project.name}"${what}? This cannot be undone.`;
}

/** Rename, clone and delete one project, with the reason shown when the backend refuses. */
export default function ProjectActions({
  project,
  variant,
  onChanged,
  onDeleted,
  onCloned,
}: Props) {
  const [mode, setMode] = useState<Mode | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [newName, setNewName] = useState('');
  const [copyName, setCopyName] = useState('');
  // Read by the click handlers, which may run twice before a re-render shows `busy`.
  const working = useRef(false);
  const shown = useRef(project.id);
  shown.current = project.id;
  const trigger = useRef<HTMLButtonElement>(null);
  const opener = useRef<Partial<Record<Mode, HTMLButtonElement | null>>>({});
  const renameInput = useRef<HTMLInputElement>(null);
  const cloneInput = useRef<HTMLInputElement>(null);
  const keep = useRef<HTMLButtonElement>(null);
  const firstItem = useRef<HTMLButtonElement>(null);

  // The open form belongs to one project: showing another one closes it.
  useEffect(() => {
    setMode(null);
    setMenuOpen(false);
    setError(null);
  }, [project.id]);

  useEffect(() => {
    if (mode === 'rename') renameInput.current?.focus();
    if (mode === 'clone') cloneInput.current?.focus();
    if (mode === 'delete') keep.current?.focus();
  }, [mode]);

  useEffect(() => {
    if (menuOpen) firstItem.current?.focus();
  }, [menuOpen]);

  /** Puts the focus back where the person started the action. */
  function giveFocusBack(from: Mode) {
    const started = project.id;
    queueMicrotask(() => {
      // A call that ends after another project was shown must not take the focus.
      if (shown.current !== started) return;
      (variant === 'menu' ? trigger.current : opener.current[from])?.focus();
    });
  }

  function close(from: Mode) {
    setMode(null);
    setError(null);
    giveFocusBack(from);
  }

  function open(next: Mode) {
    setMenuOpen(false);
    setError(null);
    if (next === 'rename') setNewName(project.name);
    if (next === 'clone') setCopyName(`${project.name} copy`);
    setMode(next);
  }

  /** Runs one call at a time, shows why it failed, and leaves the form open when it did. */
  async function run(work: () => Promise<void>, from: Mode, fallback: string) {
    if (working.current) return;
    working.current = true;
    setBusy(true);
    setError(null);
    try {
      await work();
      setMode(null);
      giveFocusBack(from);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : fallback);
    } finally {
      working.current = false;
      setBusy(false);
    }
  }

  const escapeTo = (from: Mode) => (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.stopPropagation();
      close(from);
    }
  };

  function onMenuKey(event: KeyboardEvent<HTMLElement>) {
    if (event.key === 'Escape') {
      event.stopPropagation();
      setMenuOpen(false);
      trigger.current?.focus();
      return;
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    const items = Array.from(
      event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="menuitem"]'),
    );
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    const step = event.key === 'ArrowDown' ? 1 : -1;
    items[(at + step + items.length) % items.length]?.focus();
  }

  const actions: { label: string; mode: Mode }[] = [
    { label: 'Rename', mode: 'rename' },
    { label: 'Clone', mode: 'clone' },
    { label: 'Delete', mode: 'delete' },
  ];

  return (
    <div className="flex flex-col gap-2 text-sm">
      {variant === 'bar' ? (
        <div className="flex flex-wrap gap-2">
          {actions.map((action) => (
            <button
              key={action.mode}
              type="button"
              ref={(element) => {
                opener.current[action.mode] = element;
              }}
              onClick={() => open(action.mode)}
              className={button}
            >
              {action.label}
            </button>
          ))}
        </div>
      ) : (
        <div onKeyDown={menuOpen ? onMenuKey : undefined}>
          <button
            type="button"
            ref={trigger}
            aria-label={`Actions for ${project.name}`}
            aria-haspopup="menu"
            aria-expanded={menuOpen}
            onClick={() => setMenuOpen((now) => !now)}
            className="rounded border border-border px-2 py-0.5"
          >
            …
          </button>
          {menuOpen && (
            <ul role="menu" aria-label={`Actions for ${project.name}`} className="flex flex-col">
              {actions.map((action, index) => (
                <li key={action.mode} role="none">
                  <button
                    type="button"
                    role="menuitem"
                    ref={index === 0 ? firstItem : undefined}
                    onClick={() => open(action.mode)}
                    className="w-full px-2 py-1 text-left"
                  >
                    {action.label}
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {mode === 'rename' && (
        <form
          className="flex flex-wrap gap-2"
          onKeyDown={escapeTo('rename')}
          onSubmit={(event) => {
            event.preventDefault();
            void run(
              async () => {
                await renameProject(project.id, newName.trim());
                onChanged();
              },
              'rename',
              'Not renamed.',
            );
          }}
        >
          <input
            ref={renameInput}
            aria-label={`New name for ${project.name}`}
            value={newName}
            maxLength={120}
            onChange={(event) => setNewName(event.target.value)}
            className="flex-1 rounded border border-border px-2 py-1"
          />
          <button type="submit" disabled={busy} className={button}>
            Save name
          </button>
          <button type="button" onClick={() => close('rename')} className={button}>
            Cancel
          </button>
        </form>
      )}

      {mode === 'clone' && (
        <form
          className="flex flex-wrap gap-2"
          onKeyDown={escapeTo('clone')}
          onSubmit={(event) => {
            event.preventDefault();
            void run(
              async () => onCloned(await cloneProject(project.id, copyName.trim())),
              'clone',
              'Not cloned.',
            );
          }}
        >
          <input
            ref={cloneInput}
            aria-label={`Name of the copy of ${project.name}`}
            value={copyName}
            maxLength={120}
            onChange={(event) => setCopyName(event.target.value)}
            className="flex-1 rounded border border-border px-2 py-1"
          />
          <button type="submit" disabled={busy} className={button}>
            Create copy
          </button>
          <button type="button" onClick={() => close('clone')} className={button}>
            Cancel
          </button>
        </form>
      )}

      {mode === 'delete' && (
        <div
          role="alertdialog"
          aria-label="Delete the project"
          className="flex flex-col gap-2"
          onKeyDown={escapeTo('delete')}
        >
          <p>{deletion(project)}</p>
          <div className="flex gap-2">
            <button type="button" ref={keep} onClick={() => close('delete')} className={button}>
              Keep it
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() =>
                void run(
                  async () => {
                    await deleteProject(project.id);
                    onDeleted();
                  },
                  'delete',
                  'Not deleted.',
                )
              }
              className="rounded-md bg-primary px-3 py-1 text-white"
            >
              Delete
            </button>
          </div>
        </div>
      )}

      {error && (
        <p role="alert" className="text-red-700">
          {error}
        </p>
      )}
    </div>
  );
}
