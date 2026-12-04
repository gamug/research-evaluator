import { useEffect, useState } from 'react';
import { listProjects, type ProjectSummary } from '../services/projects';

type Props = {
  projectId: number | null;
  label: string;
  onProject: (id: number | null) => void;
  onLabel: (label: string) => void;
};

/**
 * The project an evaluation is stored in, and an optional label for the revision. Without a
 * project the evaluation is stored as an Unfiled revision (FR-032).
 */
export default function ProjectPicker({ projectId, label, onProject, onLabel }: Props) {
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    listProjects()
      .then((found) => active && setProjects(found))
      .catch((reason) => active && setProblem(reason instanceof Error ? reason.message : null));
    return () => {
      active = false;
    };
  }, []);

  return (
    <div className="flex flex-col gap-2 text-sm">
      <label htmlFor="project-select" className="font-medium">
        Project
      </label>
      <select
        id="project-select"
        value={projectId ?? ''}
        onChange={(event) =>
          onProject(event.target.value === '' ? null : Number(event.target.value))
        }
        className="rounded border border-border px-2 py-1"
      >
        <option value="">Unfiled (no project)</option>
        {projects.map((project) => (
          <option key={project.id} value={project.id}>
            {project.name}
          </option>
        ))}
      </select>
      {problem && (
        <p role="alert" className="text-red-700">
          {problem}
        </p>
      )}
      {projectId !== null && (
        <>
          <label htmlFor="revision-label" className="font-medium">
            Revision label (optional)
          </label>
          <input
            id="revision-label"
            type="text"
            value={label}
            maxLength={120}
            onChange={(event) => onLabel(event.target.value)}
            placeholder="For example: after advisor comments"
            className="rounded border border-border px-2 py-1"
          />
        </>
      )}
    </div>
  );
}
