import type { KeyboardEvent } from 'react';
import type { TimelinePoint } from '../services/projects';

type Props = {
  points: TimelinePoint[];
  /** The selected revision ids, at most two. */
  selected: number[];
  onToggle: (revisionId: number) => void;
};

const WIDTH = 640;
const HEIGHT = 220;
const LEFT = 40;
const RIGHT = 40;
const TOP = 16;
const BOTTOM = 70;
const MAX_SCORE = 5;

const dayOf = (iso: string) => iso.slice(0, 10);
const nameOf = (point: TimelinePoint) => point.label?.trim() || `Revision #${point.revision_id}`;

/**
 * The revisions of a project as dated points: time left to right, the overall score up. Each
 * point can be reached and chosen with the keyboard. No chart library.
 */
export default function Timeline({ points, selected, onToggle }: Props) {
  const times = points.map((p) => Date.parse(p.created_at));
  const first = Math.min(...times);
  const span = Math.max(...times) - first;
  const x = (index: number) =>
    span > 0
      ? LEFT + (((times[index] ?? first) - first) / span) * (WIDTH - LEFT - RIGHT)
      : WIDTH / 2;
  const plotHeight = HEIGHT - TOP - BOTTOM;
  const y = (score: number | null) => TOP + plotHeight - ((score ?? 0) / MAX_SCORE) * plotHeight;

  const press = (event: KeyboardEvent, id: number) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onToggle(id);
    }
  };

  const scored = points
    .map((p, i) => ({ p, i }))
    .filter(({ p }) => p.overall !== null)
    .map(({ p, i }) => `${x(i)},${y(p.overall)}`)
    .join(' ');

  return (
    <svg
      role="group"
      aria-label="Revision timeline"
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      className="w-full"
    >
      <line x1={LEFT} y1={y(0)} x2={WIDTH - RIGHT} y2={y(0)} stroke="currentColor" opacity={0.3} />
      <line x1={LEFT} y1={y(5)} x2={WIDTH - RIGHT} y2={y(5)} stroke="currentColor" opacity={0.15} />
      <text x={4} y={y(0) + 4} fontSize={11}>
        0
      </text>
      <text x={4} y={y(5) + 4} fontSize={11}>
        5
      </text>
      {scored && <polyline points={scored} fill="none" stroke="currentColor" opacity={0.4} />}
      {points.map((point, index) => {
        const chosen = selected.includes(point.revision_id);
        const score = point.overall === null ? 'no score' : `${point.overall.toFixed(1)} of 5`;
        return (
          <g
            key={point.revision_id}
            role="button"
            tabIndex={0}
            aria-pressed={chosen}
            aria-label={`${nameOf(point)}, ${dayOf(point.created_at)}, ${score}`}
            onClick={() => onToggle(point.revision_id)}
            onKeyDown={(event) => press(event, point.revision_id)}
            className="cursor-pointer outline-none focus-visible:outline-2"
          >
            <circle
              cx={x(index)}
              cy={y(point.overall)}
              r={chosen ? 9 : 6}
              fill={point.overall === null ? 'none' : 'currentColor'}
              stroke="currentColor"
              strokeWidth={chosen ? 3 : 1.5}
            />
            <text x={x(index)} y={HEIGHT - BOTTOM + 18} fontSize={11} textAnchor="middle">
              {nameOf(point)}
            </text>
            <text x={x(index)} y={HEIGHT - BOTTOM + 32} fontSize={10} textAnchor="middle">
              {dayOf(point.created_at)}
            </text>
          </g>
        );
      })}
    </svg>
  );
}
