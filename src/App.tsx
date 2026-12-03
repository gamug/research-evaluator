import { useState } from 'react';
import ConsentGate from './components/ConsentGate';
import { cn } from './lib/utils';
import Home from './pages/Home';
import ProjectDetail from './pages/ProjectDetail';
import Projects from './pages/Projects';
import Settings from './pages/Settings';

type Page = 'home' | 'projects' | 'settings';

const PAGES: { id: Page; label: string }[] = [
  { id: 'home', label: 'Home' },
  { id: 'projects', label: 'Projects' },
  { id: 'settings', label: 'Settings' },
];

export default function App() {
  const [page, setPage] = useState<Page>('home');
  // The project open in the project page, and the project Home starts with.
  const [openProject, setOpenProject] = useState<number | null>(null);
  const [homeProject, setHomeProject] = useState<number | null>(null);
  const go = (next: Page) => {
    setPage(next);
    setOpenProject(null);
    setHomeProject(null);
  };
  return (
    <>
      <nav className="flex gap-2 border-b border-border p-2">
        {PAGES.map(({ id, label }) => (
          <button
            key={id}
            aria-current={page === id ? 'page' : undefined}
            className={cn('rounded px-3 py-1 text-sm', page === id && 'bg-primary text-white')}
            onClick={() => go(id)}
          >
            {label}
          </button>
        ))}
      </nav>
      {page === 'home' ? (
        <ConsentGate>
          <Home initialProjectId={homeProject} />
        </ConsentGate>
      ) : page === 'projects' ? (
        openProject === null ? (
          <Projects onOpen={setOpenProject} />
        ) : (
          <ProjectDetail
            projectId={openProject}
            onBack={() => setOpenProject(null)}
            onNewRevision={(id) => {
              setHomeProject(id);
              setOpenProject(null);
              setPage('home');
            }}
          />
        )
      ) : (
        <Settings />
      )}
    </>
  );
}
