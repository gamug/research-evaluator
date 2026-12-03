import { useEffect, useRef, useState, type FormEvent } from 'react';
import {
  checkStoredApiKey,
  getCostCap,
  getPersistEvaluations,
  getReportLanguage,
  hasApiKey,
  saveApiKey,
  setCostCap,
  setPersistEvaluations,
  setReportLanguage,
  type ReportLanguage,
} from '../services/settings';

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
  const [language, setLanguage] = useState<ReportLanguage>('en');
  const [languageStatus, setLanguageStatus] = useState<{ ok: boolean; text: string } | null>(null);
  const [persist, setPersist] = useState(false);
  const [persistStatus, setPersistStatus] = useState<{ ok: boolean; text: string } | null>(null);
  const [cap, setCap] = useState('');
  const [capStatus, setCapStatus] = useState<{ ok: boolean; text: string } | null>(null);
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

  // The saved cap fills the field when Settings opens.
  useEffect(() => {
    getCostCap()
      .then((value) => setCap(String(value)))
      .catch(() => setCap(''));
  }, []);

  useEffect(() => {
    getReportLanguage()
      .then(setLanguage)
      .catch(() => setLanguage('en'));
  }, []);

  useEffect(() => {
    getPersistEvaluations()
      .then(setPersist)
      .catch(() => setPersist(false));
  }, []);

  async function onTogglePersist(next: boolean) {
    const previous = persist;
    setPersist(next);
    setPersistStatus(null);
    try {
      await setPersistEvaluations(next);
      setPersistStatus({
        ok: true,
        text: next
          ? 'Finished evaluations will be saved on this computer.'
          : 'Evaluations are not saved.',
      });
    } catch (error) {
      // Show what is really saved, not what was clicked.
      setPersist(previous);
      setPersistStatus({ ok: false, text: reasonOf(error) });
    }
  }

  async function onChangeLanguage(next: ReportLanguage) {
    const previous = language;
    setLanguage(next);
    setLanguageStatus(null);
    try {
      await setReportLanguage(next);
      setLanguageStatus({ ok: true, text: 'The report language was saved.' });
    } catch (error) {
      // Show what is really saved, not what was picked.
      setLanguage(previous);
      setLanguageStatus({ ok: false, text: reasonOf(error) });
    }
  }

  async function onSaveCap(event: FormEvent) {
    event.preventDefault();
    const value = Number(cap);
    if (cap.trim() === '' || !Number.isFinite(value) || value < 0) {
      setCapStatus({ ok: false, text: 'Enter an amount in dollars, zero or more.' });
      return;
    }
    try {
      await setCostCap(value);
      setCapStatus({ ok: true, text: 'The cost cap was saved.' });
    } catch (error) {
      setCapStatus({ ok: false, text: reasonOf(error) });
    }
  }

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
      <div className="flex flex-col gap-1">
        <label className="flex flex-col gap-1 text-sm font-medium" htmlFor="report-language">
          Language of the evaluation
          <select
            id="report-language"
            className="rounded-md border border-border px-3 py-2 font-normal"
            value={language}
            onChange={(event) => void onChangeLanguage(event.target.value as ReportLanguage)}
          >
            <option value="en">English</option>
            <option value="es">Español</option>
          </select>
        </label>
        {languageStatus && (
          <p
            role={languageStatus.ok ? 'status' : 'alert'}
            className={languageStatus.ok ? 'text-sm' : 'text-sm text-red-700'}
          >
            {languageStatus.text}
          </p>
        )}
      </div>
      <div className="flex flex-col gap-1">
        <label className="flex items-start gap-2 text-sm font-medium" htmlFor="persist-evaluations">
          <input
            id="persist-evaluations"
            type="checkbox"
            className="mt-1"
            checked={persist}
            onChange={(event) => void onTogglePersist(event.target.checked)}
          />
          <span>
            Save finished evaluations on this computer
            <span className="block font-normal">
              Off by default. Scores, justifications and recommendations are saved; text copied from
              the document is not.
            </span>
          </span>
        </label>
        {persistStatus && (
          <p
            role={persistStatus.ok ? 'status' : 'alert'}
            className={persistStatus.ok ? 'text-sm' : 'text-sm text-red-700'}
          >
            {persistStatus.text}
          </p>
        )}
      </div>
      <form className="flex flex-col gap-3" onSubmit={onSaveCap} noValidate>
        <label className="flex flex-col gap-1 text-sm font-medium" htmlFor="cost-cap">
          Ask before an evaluation that may cost more than (US dollars)
          <input
            id="cost-cap"
            type="number"
            min="0"
            step="0.01"
            className="rounded-md border border-border px-3 py-2 font-normal"
            value={cap}
            onChange={(event) => {
              setCap(event.target.value);
              setCapStatus(null);
            }}
          />
        </label>
        <button
          type="submit"
          className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
        >
          Save cost cap
        </button>
      </form>
      {capStatus && (
        <p
          role={capStatus.ok ? 'status' : 'alert'}
          className={capStatus.ok ? 'text-sm' : 'text-sm text-red-700'}
        >
          {capStatus.text}
        </p>
      )}
    </main>
  );
}
