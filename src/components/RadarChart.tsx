import type { StepPayload } from '../types/evaluation';
import { STEP_LABELS } from '../types/progress';

const SIZE = 320;
const CENTER = SIZE / 2;
const RADIUS = 100;
const MAX_SCORE = 5;

/** The point at `value` out of 5 on the axis `index` of `count`, starting at the top. */
function point(index: number, count: number, value: number, radius = RADIUS): [number, number] {
  const angle = (2 * Math.PI * index) / count - Math.PI / 2;
  const r = (radius * value) / MAX_SCORE;
  return [CENTER + r * Math.cos(angle), CENTER + r * Math.sin(angle)];
}

const path = (points: [number, number][]) =>
  points.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');

/**
 * The scores on one axis per step, drawn as plain SVG so it needs no charting library. A step
 * without a score sits at the centre and its label says so.
 */
export default function RadarChart({ steps }: { steps: StepPayload[] }) {
  const count = steps.length;
  const description = steps
    .map(
      ({ step, result }) => `${STEP_LABELS[step]}: ${result ? `${result.score} of 5` : 'no score'}`,
    )
    .join('; ');

  return (
    <svg
      role="img"
      aria-label={`Radar chart of the scores. ${description}`}
      viewBox={`0 0 ${SIZE} ${SIZE}`}
      className="h-auto w-full max-w-sm"
    >
      {[1, 2, 3, 4, 5].map((ring) => (
        <polygon
          key={ring}
          points={path(steps.map((_, i) => point(i, count, ring)))}
          className="fill-none stroke-border"
        />
      ))}
      {steps.map((_, i) => {
        const [x, y] = point(i, count, MAX_SCORE);
        return <line key={i} x1={CENTER} y1={CENTER} x2={x} y2={y} className="stroke-border" />;
      })}
      <polygon
        data-testid="radar-area"
        points={path(steps.map(({ result }, i) => point(i, count, result?.score ?? 0)))}
        className="fill-primary/20 stroke-primary"
      />
      {steps.map(({ step, result }, i) => {
        const [x, y] = point(i, count, MAX_SCORE, RADIUS + 26);
        return (
          <text key={step} x={x} y={y} textAnchor="middle" className="fill-current text-[10px]">
            {STEP_LABELS[step]}
            {result ? '' : ' (n/a)'}
          </text>
        );
      })}
    </svg>
  );
}
