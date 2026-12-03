import { useEffect, useState } from 'react';
import {
  cloneProject,
  createProject,
  deleteProject,
  listProjects,
  renameProject,
  type ProjectSummary,
} from '../services/projects';

const messageOf = (reason: unknown, fallback: string) =>
  reason instanceof Error ? reason.message : fallback;

const day = (iso: string | null) => (iso ? iso.slice(0, 10) : 'no revisions yet');

/** The project manager: list, create, rename and delete (FR-019). */
export default function Projects({ onOpen }: { onOpen: (id: number) => void }) {
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [name, setName] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<{ id: number; name: string } | null>(null);
  const [cloning, setCloning] = useState<{ id: number; name: string } | null>(null);
  const [deleting, setDeleting] = useState<ProjectSummary | null>(null);

  async function reload() {
    try {
      setProjects(await listProjects());
    } catch (reason) {
      setError(messageOf(reason, 'The projects could not be loaded.'));
    }
  }

  useEffect(() => {
    void reload();
  }, []);

  /** Runs `work`, shows why it failed, and reloads the list when it worked. */
  async function act(work: () => Promise<void>, fallback: string): Promise<boolean> {
    setError(null);
    try {
      await work();
      await reload();
      return true;
    } catch (reason) {
      setError(messageOf(reason, fallback));
      return false;
    }
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-4 p-8">
      <h1 className="text-3xl font-semibold tracking-tight">Projects</h1>
      <p className="text-muted-foreground">
        A project keeps the revisions of one document, each with its scores.
      </p>

      <form
        className="flex items-end gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          void act(() => createProject(name).then(() => setName('')), 'Not created.');
        }}
      >
        <div className="flex flex-1 flex-col gap-1">
          <label htmlFor="new-project" className="text-sm font-medium">
            New project name
          </label>
          <input
            id="new-project"
            value={name}
            onChange={(event) => setName(event.target.value)}
            className="rounded border border-border px-2 py-1 text-sm"
          />
        </div>
        <button
          type="submit"
          className="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
        >
          Create project
        </button>
      </form>

      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}

      {deleting && (
        <div role="alertdialog" aria-label="Delete the project" className="flex flex-col gap-2">
          <p className="text-sm">
            Delete the project &quot;{deleting.name}&quot; and its {deleting.revision_count}{' '}
            revisions? This cannot be undone.
          </p>
          <div className="flex gap-2">
            <button
              type="button"
              onClick={() => setDeleting(null)}
              className="rounded-md border border-border px-3 py-1 text-sm"
            >
              Keep it
            </button>
            <button
              type="button"
              onClick={() => {
                const target = deleting;
                setDeleting(null);
                void act(() => deleteProject(target.id), 'Not deleted.');
              }}
              className="rounded-md bg-primary px-3 py-1 text-sm text-white"
            >
              Delete
            </button>
          </div>
        </div>
      )}

      {projects.length === 0 ? (
        <p className="text-sm">No projects yet.</p>
      ) : (
        <ul className="flex flex-col gap-2">
          {projects.map((project) => (
            <li
              key={project.id}
              className="flex items-center gap-3 rounded border border-border p-3 text-sm"
            >
              {cloning?.id === project.id ? (
                <form
                  className="flex flex-1 gap-2"
                  onSubmit={(event) => {
                    event.preventDefault();
                    void act(
                      async () => void (await cloneProject(project.id, cloning.name)),
                      'Not cloned.',
                    ).then((ok) => ok && setCloning(null));
                  }}
                >
                  <input
                    aria-label={`Name of the copy of ${project.name}`}
                    value={cloning.name}
                    onChange={(event) => setCloning({ id: project.id, name: event.target.value })}
                    className="flex-1 rounded border border-border px-2 py-1"
                  />
                  <button type="submit" className="rounded border px-2 py-1">
                    Create copy
                  </button>
                  <button
                    type="button"
                    onClick={() => setCloning(null)}
                    className="rounded border px-2 py-1"
                  >
                    Cancel
                  </button>
                </form>
              ) : renaming?.id === project.id ? (
                <form
                  className="flex flex-1 gap-2"
                  onSubmit={(event) => {
                    event.preventDefault();
                    void act(() => renameProject(project.id, renaming.name), 'Not renamed.').then(
                      (ok) => ok && setRenaming(null),
                    );
                  }}
                >
                  <input
                    aria-label={`New name for ${project.name}`}
                    value={renaming.name}
                    onChange={(event) => setRenaming({ id: project.id, name: event.target.value })}
                    className="flex-1 rounded border border-border px-2 py-1"
                  />
                  <button type="submit" className="rounded border px-2 py-1">
                    Save name
                  </button>
                  <button
                    type="button"
                    onClick={() => setRenaming(null)}
                    className="rounded border px-2 py-1"
                  >
                    Cancel
                  </button>
                </form>
              ) : (
                <>
                  <div className="flex flex-1 flex-col">
                    <button
                      type="button"
                      onClick={() => onOpen(project.id)}
                      className="self-start font-medium underline"
                    >
                      {project.name}
                    </button>
                    <span className="text-muted-foreground">
                      {project.revision_count} revisions · last {day(project.last_revision_at)}
                      {project.latest_overall !== null &&
                        ` · latest score ${project.latest_overall.toFixed(1)} / 5`}
                    </span>
                  </div>
                  <button
                    type="button"
                    onClick={() => setRenaming({ id: project.id, name: project.name })}
                    className="rounded border px-2 py-1"
                    aria-label={`Rename ${project.name}`}
                  >
                    Rename
                  </button>
                  <button
                    type="button"
                    onClick={() => setCloning({ id: project.id, name: `${project.name} copy` })}
                    className="rounded border px-2 py-1"
                    aria-label={`Clone ${project.name}`}
                  >
                    Clone
                  </button>
                  <button
                    type="button"
                    onClick={() => setDeleting(project)}
                    className="rounded border px-2 py-1"
                    aria-label={`Delete ${project.name}`}
                  >
                    Delete
                  </button>
                </>
              )}
            </li>
          ))}
        </ul>
      )}
    </main>
  );
}
