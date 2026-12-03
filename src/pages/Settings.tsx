import { useRef, useState, type FormEvent } from 'react';
import { validateApiKey } from '../services/settings';

type Status =
  { kind: 'idle' } | { kind: 'checking' } | { kind: 'valid' } | { kind: 'invalid'; reason: string };

export default function Settings() {
  const [key, setKey] = useState('');
  const [status, setStatus] = useState<Status>({ kind: 'idle' });
  // Identifies the latest check, so a result for a key that was since edited is ignored.
  const latestCheck = useRef(0);

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (key.trim() === '') {
      setStatus({ kind: 'invalid', reason: 'Enter the API key first.' });
      return;
    }
    const check = ++latestCheck.current;
    setStatus({ kind: 'checking' });
    try {
      await validateApiKey(key);
      if (check === latestCheck.current) setStatus({ kind: 'valid' });
    } catch (error) {
      const reason = error instanceof Error ? error.message : 'The key could not be validated.';
      if (check === latestCheck.current) setStatus({ kind: 'invalid', reason });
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
            className="rounded-md border border-border px-3 py-2 font-normal"
            value={key}
            onChange={(event) => {
              latestCheck.current++;
              setKey(event.target.value);
              setStatus({ kind: 'idle' });
            }}
          />
        </label>
        <button
          type="submit"
          disabled={status.kind === 'checking'}
          className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-60"
        >
          Validate key
        </button>
      </form>
      <p role="status" className="min-h-6 text-sm">
        {status.kind === 'checking' && 'Checking the key�'}
        {status.kind === 'valid' && 'The API key is valid.'}
      </p>
      {status.kind === 'invalid' && (
        <p role="alert" className="text-sm text-red-700">
          {status.reason}
        </p>
      )}
    </main>
  );
}
