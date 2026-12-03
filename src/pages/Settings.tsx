import { useEffect, useRef, useState, type FormEvent } from 'react';
import { checkStoredApiKey, hasApiKey, saveApiKey } from '../services/settings';

type Status =
  | { kind: 'idle' }
  | { kind: 'checking' }
  | { kind: 'none-saved' }
  | { kind: 'stored-valid' }
  | { kind: 'saved' }
  | { kind: 'invalid'; reason: string };

function reasonOf(error: unknown): string {
  return error instanceof Error ? error.message : 'The key could not be validated.';
}

export default function Settings() {
  const [key, setKey] = useState('');
  const [status, setStatus] = useState<Status>({ kind: 'idle' });
  // True while a save is in flight: the field and the button are locked so saves cannot race.
  const [saving, setSaving] = useState(false);
  // Identifies the latest check, so a result for a key that was since edited is ignored.
  const latestCheck = useRef(0);

  // On open, tell whether a key is saved and whether DeepSeek still accepts it.
  useEffect(() => {
    const check = ++latestCheck.current;
    const current = () => check === latestCheck.current;
    hasApiKey()
      .then(async (saved) => {
        if (!saved) {
          if (current()) setStatus({ kind: 'none-saved' });
          return;
        }
        if (current()) setStatus({ kind: 'checking' });
        await checkStoredApiKey();
        if (current()) setStatus({ kind: 'stored-valid' });
      })
      .catch((error: unknown) => {
        if (current()) setStatus({ kind: 'invalid', reason: reasonOf(error) });
      });
    return () => {
      latestCheck.current++;
    };
  }, []);

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (key.trim() === '') {
      latestCheck.current++;
      setStatus({ kind: 'invalid', reason: 'Enter the API key first.' });
      return;
    }
    const check = ++latestCheck.current;
    setSaving(true);
    setStatus({ kind: 'checking' });
    try {
      await saveApiKey(key);
      if (check === latestCheck.current) setStatus({ kind: 'saved' });
    } catch (error) {
      if (check === latestCheck.current) setStatus({ kind: 'invalid', reason: reasonOf(error) });
    } finally {
      setSaving(false);
    }
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-4 p-8">
      <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>
      <form className="flex flex-col gap-3" onSubmit={onSubmit}>
        <label className="flex flex-col gap-1 text-sm font-medium" htmlFor="api-key">
          DeepSeek API key
          <input
            id="api-key"
            type="password"
            autoComplete="off"
            disabled={saving}
            className="rounded-md border border-border px-3 py-2 font-normal"
            value={key}
            onChange={(event) => {
              if (saving) return;
              latestCheck.current++;
              setKey(event.target.value);
              setStatus({ kind: 'idle' });
            }}
          />
        </label>
        <button
          type="submit"
          disabled={saving}
          className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-60"
        >
          Validate and save key
        </button>
      </form>
      <p role="status" className="min-h-6 text-sm">
        {status.kind === 'checking' && 'Checking the key�'}
        {status.kind === 'none-saved' && 'No API key is saved yet.'}
        {status.kind === 'stored-valid' && 'An API key is saved and accepted by DeepSeek.'}
        {status.kind === 'saved' && 'The API key was validated and saved.'}
      </p>
      {status.kind === 'invalid' && (
        <p role="alert" className="text-sm text-red-700">
          {status.reason}
        </p>
      )}
    </main>
  );
}
