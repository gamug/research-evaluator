import { useCallback, useEffect, useRef, useState } from 'react';
import {
  estimateChangeReports,
  listChangeReports,
  onReportProgress,
  writeChangeReports,
  type ReportEstimate,
  type ReportStatus,
  type SectionReport,
} from '../services/projects';
import { getReportLanguage } from '../services/settings';
import { SECTION_NAMES } from './sectionNames';

type Props = {
  /** The older revision first, as in the comparison. */
  older: number;
  newer: number;
  /** The changed sections that have text on both sides, in reading order. */
  sections: string[];
};

const LANGUAGE_NAMES: Record<string, string> = { en: 'English', es: 'Spanish' };
const languageName = (code: string) => LANGUAGE_NAMES[code] ?? code;

const nameOf = (section: string) => SECTION_NAMES[section] ?? section;
const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;
const dollars = (usd: number) => (usd > 0 && usd < 0.01 ? 'less than $0.01' : `$${usd.toFixed(2)}`);
const reason = (error: unknown, fallback: string) =>
  error instanceof Error ? error.message : fallback;

/** A list of the report, headed by a word and a symbol so it does not rest on colour. */
function Points({ symbol, title, items }: { symbol: string; title: string; items: string[] }) {
  if (items.length === 0) return null;
  return (
    <div>
      <p className="font-medium">
        <span aria-hidden="true">{symbol} </span>
        {title} ({items.length})
      </p>
      <ul className="list-disc pl-5">
        {items.map((text, index) => (
          <li key={index} className="break-words">
            {text}
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * The change report of each changed section: written by the model on request, one call each,
 * after the person has seen the estimate. Stored reports are shown as soon as the view opens.
 */
export default function ChangeReports({ older, newer, sections }: Props) {
  const [reports, setReports] = useState<Record<string, SectionReport>>({});
  const [progress, setProgress] = useState<Record<string, ReportStatus>>({});
  const [estimate, setEstimate] = useState<ReportEstimate | null>(null);
  const [busy, setBusy] = useState<'estimating' | 'writing' | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [language, setLanguage] = useState<string | null>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const mounted = useRef(true);

  const merge = useCallback((found: SectionReport[]) => {
    setReports((now) => {
      const next = { ...now };
      for (const item of found) next[item.section] = item;
      return next;
    });
  }, []);

  const refresh = useCallback(() => {
    listChangeReports(older, newer)
      .then((found) => mounted.current && merge(found))
      .catch(() => {});
  }, [older, newer, merge]);

  useEffect(() => {
    mounted.current = true;
    setReports({});
    refresh();
    getReportLanguage()
      .then((code) => mounted.current && setLanguage(code))
      .catch(() => {});
    return () => {
      mounted.current = false;
    };
  }, [older, newer, refresh]);

  useEffect(() => {
    let stop: (() => void) | null = null;
    let gone = false;
    onReportProgress((change) => {
      const pair = [change.revision_a, change.revision_b].sort((x, y) => x - y);
      if (pair[0] !== Math.min(older, newer) || pair[1] !== Math.max(older, newer)) return;
      setProgress((now) => ({ ...now, [change.section]: change.status }));
      if (change.status === 'done') refresh();
    }).then((unlisten) => {
      if (gone) unlisten();
      else stop = unlisten;
    });
    return () => {
      gone = true;
      stop?.();
    };
  }, [older, newer, refresh]);

  useEffect(() => {
    if (estimate) cancel.current?.focus();
  }, [estimate]);

  const ask = async () => {
    setError(null);
    setNote(null);
    setBusy('estimating');
    try {
      const found = await estimateChangeReports(older, newer);
      if (!mounted.current) return;
      if (found.calls === 0) setNote('All the change reports are already written.');
      else setEstimate(found);
    } catch (failure) {
      if (mounted.current) setError(reason(failure, 'The cost could not be estimated.'));
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const send = async () => {
    setEstimate(null);
    setProgress({});
    setBusy('writing');
    try {
      const written = await writeChangeReports(older, newer, true);
      if (mounted.current) merge(written);
    } catch (failure) {
      if (mounted.current) setError(reason(failure, 'The reports could not be written.'));
    } finally {
      if (mounted.current) {
        setBusy(null);
        setProgress({});
      }
    }
  };

  const written = sections.filter((s) => reports[s]?.report).length;
  const missing = sections.length - written;
  const failedCount = sections.filter(
    (s) => !reports[s]?.report && reports[s]?.error && !progress[s],
  ).length;

  return (
    <div className="flex flex-col gap-2" aria-labelledby="change-reports-title" role="region">
      <h3 id="change-reports-title" className="font-medium">
        Change reports
      </h3>
      {written === 0 && busy === null && !estimate && (
        <p className="text-sm text-muted-foreground">
          A change report says in words what changed in a section and what is still open. It is
          written by DeepSeek from the two versions of the section, one call each.
        </p>
      )}

      {sections.map((section) => {
        const item = reports[section];
        const status = progress[section];
        if (item?.report) {
          const other = language !== null && item.language !== null && item.language !== language;
          return (
            <article
              key={section}
              aria-label={`Change report: ${nameOf(section)}`}
              className="flex flex-col gap-1 rounded border p-2 text-sm"
            >
              <h4 className="font-medium">{nameOf(section)}</h4>
              <p className="break-words">{item.report.summary}</p>
              <Points symbol="✔" title="Improvements" items={item.report.improvements} />
              <Points symbol="▼" title="Regressions" items={item.report.regressions} />
              <Points symbol="?" title="Open issues" items={item.report.open_issues} />
              {other && item.language && (
                <p className="text-xs text-muted-foreground">
                  Written in {languageName(item.language)}; the report language is now{' '}
                  {languageName(language)}. It is kept as it was written.
                </p>
              )}
            </article>
          );
        }
        if (status === 'pending' || status === 'running') {
          return (
            <p key={section} role="status" className="text-sm">
              <strong>{nameOf(section)}:</strong>{' '}
              {status === 'running' ? 'Writing the report…' : 'Waiting to be written…'}
            </p>
          );
        }
        if (item?.error) {
          return (
            <p key={section} role="alert" className="text-sm text-red-700">
              <strong>{nameOf(section)}:</strong> the report could not be written. {item.error}
            </p>
          );
        }
        return null;
      })}

      {failedCount > 0 && busy === null && !estimate && (
        <button type="button" onClick={ask} className="w-fit rounded border px-3 py-1 text-sm">
          {failedCount === 1 ? 'Retry the failed section' : 'Retry the failed sections'}
        </button>
      )}

      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
      {note && (
        <p role="status" className="text-sm">
          {note}
        </p>
      )}
      {busy === 'estimating' && <p role="status">Estimating the cost…</p>}

      {estimate && (
        <div
          role="alertdialog"
          aria-labelledby="change-reports-confirm"
          onKeyDown={(event) => {
            if (event.key === 'Escape') setEstimate(null);
          }}
          className="flex flex-col gap-2 rounded border p-3 text-sm"
        >
          <h4 id="change-reports-confirm" className="font-medium">
            Send these sections to DeepSeek?
          </h4>
          <p>
            Writing the change reports sends both versions of{' '}
            {plural(estimate.sections.length, 'section')} (
            {estimate.sections.map(nameOf).join(', ')}) to DeepSeek:{' '}
            {plural(estimate.calls, 'call')}, an estimated <strong>{dollars(estimate.usd)}</strong>,
            from about {estimate.input_tokens.toLocaleString('en-US')} input tokens.
            {estimate.reused > 0 &&
              ` ${plural(estimate.reused, 'report')} already written will not be sent again.`}
          </p>
          <p className="text-muted-foreground">
            The real cost can differ, because the text is counted without DeepSeek&apos;s own
            tokenizer.
          </p>
          <div className="flex gap-3">
            <button
              ref={cancel}
              type="button"
              onClick={() => setEstimate(null)}
              className="rounded border px-3 py-1"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={send}
              className="rounded bg-primary px-3 py-1 text-white"
            >
              Send to DeepSeek
            </button>
          </div>
        </div>
      )}

      {missing > 0 && busy === null && !estimate && !Object.values(progress).length && (
        <button type="button" onClick={ask} className="w-fit rounded border px-3 py-1 text-sm">
          {written > 0 ? 'Write the missing change reports' : 'Write change reports'}
        </button>
      )}
    </div>
  );
}
