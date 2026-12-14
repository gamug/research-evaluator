import { useEffect, useRef } from 'react';
import type { ProposedHeading, SectionKind } from '../services/evaluation';
import { SECTION_NAMES } from './sectionNames';

type Props = {
  headings: ProposedHeading[];
  onChange: (headings: ProposedHeading[]) => void;
  onEvaluate: () => void;
  onCancel: () => void;
};

const KINDS: [string, string][] = [
  ...Object.entries(SECTION_NAMES),
  ['other', 'Other (only ends the section before)'],
];

/** The headings the model proposed. The user can change a kind or remove one, not add one. */
export default function OutlineReview({ headings, onChange, onEvaluate, onCancel }: Props) {
  const title = useRef<HTMLHeadingElement>(null);
  // The dialog before this screen is gone, so the focus is put where the reading starts.
  useEffect(() => {
    title.current?.focus();
  }, []);

  // A title can repeat (an introduction per chapter), so a repeated one also gives its line.
  const nameOf = ({ title, line }: ProposedHeading) =>
    headings.filter((h) => h.title === title).length > 1 ? `${title} (line ${line + 1})` : title;

  return (
    <section aria-labelledby="review-title" className="flex flex-col gap-3">
      <h2 id="review-title" ref={title} tabIndex={-1} className="text-lg font-semibold">
        Review the proposed sections
      </h2>
      <p className="text-sm">
        Each section runs from its heading to the next one. Removing a heading adds its text to the
        section above; the sizes shown are those of the proposal. A heading the model missed cannot
        be added here: cancel and ask again.
      </p>
      <ul className="flex flex-col gap-2">
        {headings.map((heading) => (
          <li
            key={heading.line}
            className="flex flex-wrap items-center gap-3 rounded border border-border px-3 py-2 text-sm"
          >
            <span className="min-w-0 flex-1 break-words font-medium">{nameOf(heading)}</span>
            <span className="text-muted-foreground">
              {heading.chars.toLocaleString('en-US')} characters
            </span>
            <select
              aria-label={`Section of ${nameOf(heading)}`}
              value={heading.kind}
              onChange={(event) => {
                const kind = event.target.value as SectionKind;
                onChange(headings.map((h) => (h.line === heading.line ? { ...h, kind } : h)));
              }}
              className="rounded border border-border px-2 py-1"
            >
              {KINDS.map(([value, name]) => (
                <option key={value} value={value}>
                  {name}
                </option>
              ))}
            </select>
            <button
              type="button"
              aria-label={`Remove ${nameOf(heading)}`}
              onClick={() => onChange(headings.filter((h) => h.line !== heading.line))}
              className="rounded-md border border-border px-3 py-1 font-medium"
            >
              Remove
            </button>
          </li>
        ))}
      </ul>
      {headings.length === 0 && (
        <p role="status" className="text-sm">
          No heading is left, so there is nothing to evaluate.
        </p>
      )}
      <div className="flex gap-3">
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md border border-border px-4 py-2 text-sm font-medium"
        >
          Cancel
        </button>
        <button
          type="button"
          onClick={onEvaluate}
          disabled={headings.length === 0}
          className="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
        >
          Evaluate these sections
        </button>
      </div>
    </section>
  );
}
