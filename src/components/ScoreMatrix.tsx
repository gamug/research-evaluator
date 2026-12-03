import type { StepPayload } from '../types/evaluation';
import { WEIGHTS } from '../types/evaluation';
import { STEP_LABELS, type StepKey } from '../types/progress';

export type ScoreMatrixText = {
  caption: string;
  step: string;
  weight: string;
  score: string;
  justification: string;
  notFound: string;
  noResult: string;
  labels: Record<StepKey, string>;
};

const ENGLISH: ScoreMatrixText = {
  caption: 'Score per step',
  step: 'Step',
  weight: 'Weight',
  score: 'Score',
  justification: 'Justification',
  notFound: 'Not found: left out of the score.',
  noResult: 'No result.',
  labels: STEP_LABELS,
};

/** One row per step: its weight, its score out of 5 and the reasoning. */
export default function ScoreMatrix({
  steps,
  text = ENGLISH,
}: {
  steps: StepPayload[];
  text?: ScoreMatrixText;
}) {
  return (
    <table className="w-full border-collapse text-left text-sm">
      <caption className="sr-only">{text.caption}</caption>
      <thead>
        <tr className="border-b border-border">
          <th scope="col" className="py-2 pr-3">
            {text.step}
          </th>
          <th scope="col" className="py-2 pr-3">
            {text.weight}
          </th>
          <th scope="col" className="py-2 pr-3">
            {text.score}
          </th>
          <th scope="col" className="py-2">
            {text.justification}
          </th>
        </tr>
      </thead>
      <tbody>
        {steps.map(({ step, result, error, not_found }) => (
          <tr key={step} data-step={step} className="border-b border-border align-top">
            <th scope="row" className="py-2 pr-3 font-medium">
              {text.labels[step]}
            </th>
            <td className="py-2 pr-3">{Math.round(WEIGHTS[step] * 100)}%</td>
            <td className="py-2 pr-3">{result ? `${result.score} / 5` : '—'}</td>
            <td className="py-2">
              {result && (
                <>
                  <p>{result.justification}</p>
                  {result.recommendations.length > 0 && (
                    <ul className="mt-1 list-disc pl-5">
                      {result.recommendations.map((item) => (
                        <li key={item}>{item}</li>
                      ))}
                    </ul>
                  )}
                </>
              )}
              {!result && not_found && <p>{text.notFound}</p>}
              {!result && !not_found && <p>{error ?? text.noResult}</p>}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
