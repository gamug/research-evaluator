import { useEffect, useState } from 'react';
import {
  compareRevisions,
  type Comparison,
  type FindingChanges,
  type RevisionRef,
  type SectionChange,
  type SectionDiff,
  type StepState,
} from '../services/projects';
import ChangeReports from './ChangeReports';
import { SECTION_NAMES } from './sectionNames';
import { STEP_LABELS, type StepKey } from '../types/progress';

type Props = {
  /** The older revision first. */
  older: number;
  newer: number;
  onClose: () => void;
};

const nameOf = (ref: RevisionRef) => ref.label?.trim() || `Revision #${ref.revision_id}`;
const stepName = (key: string) => STEP_LABELS[key as StepKey] ?? key;

const METRIC_NAMES: Record<string, string> = {
  pages: 'Pages',
  sections: 'Sections',
  words: 'Words',
  paragraphs: 'Paragraphs',
  tables: 'Tables',
  figures: 'Figures',
  citations: 'Citations',
  references: 'References',
  avg_paragraph_words: 'Average words per paragraph',
  headings: 'Headings',
};

const num = (value: number | null) => (value === null ? '—' : String(value));

/** A score change in words and a symbol, so it does not rest on colour alone. */
function scoreChange(delta: number | null): string {
  if (delta === null) return '—';
  if (delta > 0) return `▲ improved +${delta}`;
  if (delta < 0) return `▼ regressed ${delta}`;
  return '= no change';
}

/** A metric change: a direction only, because more is not always better. */
function metricChange(delta: number | null): string {
  if (delta === null) return '—';
  if (delta > 0) return `▲ +${delta}`;
  if (delta < 0) return `▼ ${delta}`;
  return '= same';
}

const STATE_TEXT: Record<StepState, string> = {
  scored: '',
  not_found: 'section not found',
  failed: 'step failed',
  missing: 'not evaluated',
};
const CHANGE_TEXT: Record<SectionChange, string> = {
  changed: 'changed',
  unchanged: 'unchanged',
  added: 'added in the newer revision',
  removed: 'only in the older revision',
};

const side = (score: number | null, state: StepState) =>
  score !== null ? String(score) : STATE_TEXT[state] || '—';

/** A finding without its case and spacing, to tell a reworded one from a retyped one. */
const sameWords = (text: string) => text.split(/\s+/).filter(Boolean).join(' ').toLowerCase();

/** A symbol that only repeats what the word next to it says, so a screen reader skips it. */
function Mark({ symbol }: { symbol: string }) {
  return <span aria-hidden="true">{symbol} </span>;
}

/** How many paragraphs there were beyond the ones listed. */
const more = (total: number, listed: number) => Math.max(0, total - listed);

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;

/** One list of paragraphs of a section diff, marked by a symbol and a word as well as colour. */
function ParagraphList({
  mark,
  word,
  items,
  total,
  tone,
}: {
  mark: string;
  word: string;
  items: string[];
  total: number;
  tone: string;
}) {
  if (total === 0) return null;
  const left = more(total, items.length);
  return (
    <ul className="flex flex-col gap-1">
      {items.map((text, index) => (
        <li key={index} className={`rounded border-l-4 pl-2 ${tone}`}>
          <span className="font-medium">
            <Mark symbol={mark} />
            <span>{word}</span>
          </span>
          <span className="block whitespace-pre-wrap break-words">{text}</span>
        </li>
      ))}
      {left > 0 && (
        <li className="text-muted-foreground">
          and {left} more {word.toLowerCase()}
        </li>
      )}
    </ul>
  );
}

/** The counts of a section's text diff, in one line. */
function diffSummary(diff: SectionDiff): string {
  return `${plural(diff.paragraphs_added, 'paragraph')} added, ${diff.paragraphs_removed} removed, ${diff.paragraphs_kept} kept · ${diff.words_a} → ${diff.words_b} words (${diff.words_delta > 0 ? '+' : ''}${diff.words_delta})`;
}

/** The findings of the steps whose findings changed, as resolved, new and remaining. */
function Findings({ steps }: { steps: Comparison['steps'] }) {
  const changed = steps.filter(
    (s) => s.findings.resolved.length + s.findings.new.length + s.findings.remaining.length > 0,
  );
  return (
    <div className="flex flex-col gap-2">
      <h3 className="font-medium">Findings</h3>
      {changed.length === 0 ? (
        <p className="text-sm">No findings to compare.</p>
      ) : (
        changed.map((step) => (
          <FindingGroup key={step.step} name={stepName(step.step)} findings={step.findings} />
        ))
      )}
    </div>
  );
}

function FindingGroup({ name, findings }: { name: string; findings: FindingChanges }) {
  return (
    <div role="group" aria-label={name} className="flex flex-col gap-1 text-sm">
      <h4 className="font-medium">{name}</h4>
      {findings.resolved.length > 0 && (
        <div>
          <p className="font-medium">
            <Mark symbol="✔" />
            <span>Resolved ({findings.resolved.length})</span>
          </p>
          <ul className="list-disc pl-5">
            {findings.resolved.map((text, index) => (
              <li key={index} className="break-words">
                {text}
              </li>
            ))}
          </ul>
        </div>
      )}
      {findings.new.length > 0 && (
        <div>
          <p className="font-medium">
            <Mark symbol="＋" />
            <span>New ({findings.new.length})</span>
          </p>
          <ul className="list-disc pl-5">
            {findings.new.map((text, index) => (
              <li key={index} className="break-words">
                {text}
              </li>
            ))}
          </ul>
        </div>
      )}
      {findings.remaining.length > 0 && (
        <div>
          <p className="font-medium">
            <Mark symbol="↻" />
            <span>Remaining ({findings.remaining.length})</span>
          </p>
          <p className="text-muted-foreground">
            The same topic was raised again; the advice may differ.
          </p>
          <ul className="list-disc pl-5">
            {findings.remaining.map((pair, index) => (
              <li key={index}>
                <span>{pair.b}</span>
                {sameWords(pair.a) !== sameWords(pair.b) && (
                  <span className="block break-words text-muted-foreground">Before: {pair.a}</span>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

/** Two revisions side by side: what changed in the scores, the metrics and the sections. */
export default function CompareView({ older, newer, onClose }: Props) {
  const [result, setResult] = useState<Comparison | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setResult(null);
    setError(null);
    compareRevisions(older, newer)
      .then((found) => active && setResult(found))
      .catch(
        (reason) =>
          active &&
          setError(
            reason instanceof Error ? reason.message : 'The revisions could not be compared.',
          ),
      );
    return () => {
      active = false;
    };
  }, [older, newer]);

  const changedSections = result?.sections.filter((s) => s.change !== 'unchanged') ?? [];

  return (
    <section aria-labelledby="compare-title" className="flex flex-col gap-3 rounded border p-4">
      <div className="flex items-center gap-3">
        <h2 id="compare-title" className="flex-1 text-lg font-semibold">
          Comparison
        </h2>
        <button type="button" onClick={onClose} className="rounded border px-3 py-1 text-sm">
          Close comparison
        </button>
      </div>
      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
      {!result && !error && <p role="status">Comparing…</p>}
      {result && (
        <>
          <table className="w-full text-sm">
            <thead>
              <tr className="text-left">
                <th scope="col"> </th>
                <th scope="col">
                  Older: {nameOf(result.a)} ({result.a.created_at.slice(0, 10)})
                </th>
                <th scope="col">
                  Newer: {nameOf(result.b)} ({result.b.created_at.slice(0, 10)})
                </th>
                <th scope="col">Change</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <th scope="row" className="text-left">
                  Overall score
                </th>
                <td>{num(result.overall_a)}</td>
                <td>{num(result.overall_b)}</td>
                <td>{scoreChange(result.overall_delta)}</td>
              </tr>
              {result.steps.map((step) => (
                <tr key={step.step}>
                  <th scope="row" className="text-left">
                    {stepName(step.step)}
                  </th>
                  <td>{side(step.a_score, step.a)}</td>
                  <td>{side(step.b_score, step.b)}</td>
                  <td>{scoreChange(step.delta)}</td>
                </tr>
              ))}
            </tbody>
          </table>

          <h3 className="font-medium">Metrics</h3>
          <table className="w-full text-sm">
            <tbody>
              {result.metrics.map((metric) => (
                <tr key={metric.metric}>
                  <th scope="row" className="text-left">
                    {METRIC_NAMES[metric.metric] ?? metric.metric}
                  </th>
                  <td>{num(metric.a)}</td>
                  <td>{num(metric.b)}</td>
                  <td>{metricChange(metric.delta)}</td>
                </tr>
              ))}
            </tbody>
          </table>

          <h3 className="font-medium">Sections that changed</h3>
          {!result.text_available && result.text_note && (
            <p role="note" className="rounded border p-2 text-sm">
              {result.text_note}
            </p>
          )}
          {changedSections.length === 0 ? (
            <p className="text-sm">No section changed.</p>
          ) : (
            <>
              <ul className="flex flex-col gap-1 text-sm">
                {changedSections.map((section) => (
                  <li key={section.section}>
                    {section.diff ? (
                      <details>
                        <summary className="cursor-pointer">
                          <span>
                            {SECTION_NAMES[section.section] ?? section.section}:{' '}
                            {CHANGE_TEXT[section.change]}
                          </span>{' '}
                          <span className="text-muted-foreground">{diffSummary(section.diff)}</span>
                        </summary>
                        <div className="mt-1 flex flex-col gap-2">
                          {section.diff.approximate && (
                            <p className="text-muted-foreground">
                              This section is very long, so its paragraphs were matched without
                              regard to their order.
                            </p>
                          )}
                          <ParagraphList
                            mark="−"
                            word="Removed"
                            items={section.diff.removed}
                            total={section.diff.paragraphs_removed}
                            tone="border-red-700"
                          />
                          <ParagraphList
                            mark="+"
                            word="Added"
                            items={section.diff.added}
                            total={section.diff.paragraphs_added}
                            tone="border-green-700"
                          />
                        </div>
                      </details>
                    ) : (
                      <span>
                        {SECTION_NAMES[section.section] ?? section.section}:{' '}
                        {CHANGE_TEXT[section.change]}
                      </span>
                    )}
                  </li>
                ))}
              </ul>
              {changedSections.some((s) => s.diff) && (
                <p className="text-xs text-muted-foreground">
                  Paragraphs are counted as stored: a very long paragraph is split, so the counts
                  show how much moved, not an exact number of edits.
                </p>
              )}
            </>
          )}

          {result.text_available && changedSections.some((s) => s.diff) && (
            <ChangeReports
              older={older}
              newer={newer}
              sections={changedSections.filter((s) => s.diff).map((s) => s.section)}
            />
          )}

          <Findings steps={result.steps} />
        </>
      )}
    </section>
  );
}
