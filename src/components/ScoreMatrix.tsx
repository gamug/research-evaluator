import type { StepPayload } from '../types/evaluation';
import { WEIGHTS } from '../types/evaluation';
import { STEP_LABELS } from '../types/progress';

/** One row per step: its weight, its score out of 5 and the reasoning. */
export default function ScoreMatrix({ steps }: { steps: StepPayload[] }) {
  return (
    <table className="w-full border-collapse text-left text-sm">
      <caption className="sr-only">Score per step</caption>
      <thead>
        <tr className="border-b border-border">
          <th scope="col" className="py-2 pr-3">
            Step
          </th>
          <th scope="col" className="py-2 pr-3">
            Weight
          </th>
          <th scope="col" className="py-2 pr-3">
            Score
          </th>
          <th scope="col" className="py-2">
            Justification
          </th>
        </tr>
      </thead>
      <tbody>
        {steps.map(({ step, result, error, not_found }) => (
          <tr key={step} data-step={step} className="border-b border-border align-top">
            <th scope="row" className="py-2 pr-3 font-medium">
              {STEP_LABELS[step]}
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
              {!result && not_found && <p>Not found: left out of the score.</p>}
              {!result && !not_found && <p>{error ?? 'No result.'}</p>}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
