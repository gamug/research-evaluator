import { useState } from 'react';
import Home from './pages/Home';
import Settings from './pages/Settings';

type Page = 'home' | 'settings';

export default function App() {
  const [page, setPage] = useState<Page>('home');
  return (
    <>
      <nav className="flex gap-2 border-b border-border p-2">
        <button className="rounded px-3 py-1 text-sm" onClick={() => setPage('home')}>
          Home
        </button>
        <button className="rounded px-3 py-1 text-sm" onClick={() => setPage('settings')}>
          Settings
        </button>
      </nav>
      {page === 'home' ? <Home /> : <Settings />}
    </>
  );
}
