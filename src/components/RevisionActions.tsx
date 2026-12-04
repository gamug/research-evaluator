import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import {
  createProject,
  deleteRevision,
  moveRevision,
  renameRevision,
  type ProjectSummary,
} from '../services/projects';

type Props = {
  revision: { id: number; label: string | null; projectId: number | null };
  projects: ProjectSummary[];
  /** `bar` shows the actions in a row; `menu` hides them behind one button (a sidebar row). */
  variant: 'bar' | 'menu';
  /** After a rename or a move, so the lists can be read again. */
  onChanged: () => void;
  onDeleted: () => void;
  /** Offers "Compare with…" when given. */
  onCompare?: () => void;
};

type Mode = 'rename' | 'move' | 'delete';

const UNFILED = 'unfiled';
const NEW_PROJECT = 'new';

const button = 'rounded border border-border px-3 py-1 text-sm';

/** Rename, move and delete one revision, with the reason shown when the backend refuses. */
export default function RevisionActions({
  revision,
  projects,
  variant,
  onChanged,
  onDeleted,
  onCompare,
}: Props) {
  const name = revision.label?.trim() || `Revision #${revision.id}`;
  const [mode, setMode] = useState<Mode | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [newName, setNewName] = useState('');
  const [target, setTarget] = useState(UNFILED);
  const [projectName, setProjectName] = useState('');
  // Read by the click handlers, which may run twice before a re-render shows `busy`.
  const working = useRef(false);
  // The project a move created before the move itself failed, so a retry does not make another.
  const created = useRef<{ name: string; id: number } | null>(null);
  const shown = useRef(revision.id);
  shown.current = revision.id;
  const trigger = useRef<HTMLButtonElement>(null);
  const opener = useRef<Partial<Record<Mode, HTMLButtonElement | null>>>({});
  const nameInput = useRef<HTMLInputElement>(null);
  const targetSelect = useRef<HTMLSelectElement>(null);
  const keep = useRef<HTMLButtonElement>(null);
  const firstItem = useRef<HTMLButtonElement>(null);

  // Where the revision can go: Unfiled (unless it is there), the other projects, or a new one.
  const places = [
    ...(revision.projectId === null ? [] : [{ value: UNFILED, text: 'Unfiled' }]),
    ...projects
      .filter((p) => p.id !== revision.projectId)
      .map((p) => ({ value: String(p.id), text: p.name })),
    { value: NEW_PROJECT, text: '+ New project…' },
  ];

  // The open form belongs to one revision: showing another one closes it.
  useEffect(() => {
    setMode(null);
    setMenuOpen(false);
    setError(null);
    created.current = null;
  }, [revision.id]);

  useEffect(() => {
    if (mode === 'rename') nameInput.current?.focus();
    if (mode === 'move') targetSelect.current?.focus();
    if (mode === 'delete') keep.current?.focus();
  }, [mode]);

  useEffect(() => {
    if (menuOpen) firstItem.current?.focus();
  }, [menuOpen]);

  /** Puts the focus back where the person started the action. */
  function giveFocusBack(from: Mode) {
    const started = revision.id;
    queueMicrotask(() => {
      // A call that ends after another revision was shown must not take the focus.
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
    if (next === 'rename') setNewName(revision.label?.trim() ?? '');
    if (next === 'move') {
      setTarget(places[0]!.value);
      setProjectName('');
      created.current = null;
    }
    setMode(next);
  }

  /** Runs one call at a time, shows why it failed, and leaves the form open when it did. */
  async function run(work: () => Promise<void>, done: () => void, fallback: string) {
    if (working.current) return;
    working.current = true;
    setBusy(true);
    setError(null);
    try {
      await work();
      done();
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : fallback);
    } finally {
      working.current = false;
      setBusy(false);
    }
  }

  const finish = (from: Mode, after: () => void) => () => {
    setMode(null);
    after();
    giveFocusBack(from);
  };

  function onRename() {
    void run(
      () => renameRevision(revision.id, newName.trim()),
      finish('rename', onChanged),
      'The revision could not be renamed.',
    );
  }

  function onMove() {
    void run(
      async () => {
        if (target === NEW_PROJECT) {
          const wanted = projectName.trim();
          if (created.current?.name !== wanted) {
            created.current = { name: wanted, id: await createProject(wanted) };
          }
          await moveRevision(revision.id, created.current.id);
        } else {
          await moveRevision(revision.id, target === UNFILED ? null : Number(target));
        }
      },
      finish('move', onChanged),
      'The revision could not be moved.',
    );
  }

  function onDelete() {
    void run(
      () => deleteRevision(revision.id),
      finish('delete', onDeleted),
      'The revision could not be deleted.',
    );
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

  const actions: { label: string; onClick: () => void; mode?: Mode }[] = [
    { label: 'Rename', mode: 'rename', onClick: () => open('rename') },
    { label: 'Move to project', mode: 'move', onClick: () => open('move') },
    ...(onCompare
      ? [
          {
            label: 'Compare with…',
            onClick: () => {
              setMenuOpen(false);
              onCompare();
            },
          },
        ]
      : []),
    { label: 'Delete', mode: 'delete', onClick: () => open('delete') },
  ];

  return (
    <div className="flex flex-col gap-2 text-sm">
      {variant === 'bar' ? (
        <div className="flex flex-wrap gap-2">
          {actions.map((action) => (
            <button
              key={action.label}
              type="button"
              ref={(element) => {
                if (action.mode) opener.current[action.mode] = element;
              }}
              onClick={action.onClick}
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
            aria-label={`Actions for ${name}`}
            aria-haspopup="menu"
            aria-expanded={menuOpen}
            onClick={() => setMenuOpen((now) => !now)}
            className="rounded border border-border px-2 py-0.5"
          >
            …
          </button>
          {menuOpen && (
            <ul role="menu" aria-label={`Actions for ${name}`} className="flex flex-col">
              {actions.map((action, index) => (
                <li key={action.label} role="none">
                  <button
                    type="button"
                    role="menuitem"
                    ref={index === 0 ? firstItem : undefined}
                    onClick={action.onClick}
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
            onRename();
          }}
        >
          <input
            ref={nameInput}
            aria-label={`New name for ${name}`}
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

      {mode === 'move' && (
        <form
          className="flex flex-wrap items-end gap-2"
          onKeyDown={escapeTo('move')}
          onSubmit={(event) => {
            event.preventDefault();
            onMove();
          }}
        >
          <label className="flex flex-col gap-1 font-medium">
            Move to
            <select
              ref={targetSelect}
              value={target}
              onChange={(event) => setTarget(event.target.value)}
              className="rounded border border-border px-2 py-1 font-normal"
            >
              {places.map((place) => (
                <option key={place.value} value={place.value}>
                  {place.text}
                </option>
              ))}
            </select>
          </label>
          {target === NEW_PROJECT && (
            <label className="flex flex-col gap-1 font-medium">
              Name of the new project
              <input
                value={projectName}
                maxLength={120}
                onChange={(event) => setProjectName(event.target.value)}
                className="rounded border border-border px-2 py-1 font-normal"
              />
            </label>
          )}
          <button type="submit" disabled={busy} className={button}>
            Move
          </button>
          <button type="button" onClick={() => close('move')} className={button}>
            Cancel
          </button>
        </form>
      )}

      {mode === 'delete' && (
        <div
          role="alertdialog"
          aria-label="Delete the revision"
          className="flex flex-col gap-2"
          onKeyDown={escapeTo('delete')}
        >
          <p>
            Delete the revision &quot;{name}&quot; and its stored evaluation, text and chat? This
            cannot be undone.
          </p>
          <div className="flex gap-2">
            <button type="button" ref={keep} onClick={() => close('delete')} className={button}>
              Keep it
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={onDelete}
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
