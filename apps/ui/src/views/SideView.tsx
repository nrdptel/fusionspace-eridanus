// The design from the side, to scale, with its center of gravity and center of pressure.
import { useMemo } from 'react';
import type { Drawing } from '../engine/types';
import { side, type Point } from '../side';
import { line, station, type Units } from '../units';
import { useSize } from './useSize';

/** Where the CG and CP are, m aft of the nose tip, as the rocket leaves the rail. */
export interface Centers {
  cg_m: number;
  cp_m: number | null;
}

/** Room around the drawing for line ends, and under it for labels, px. */
const SIDE = 24;
const TOP = 16;
/** A row of labels, and the widest label (`CG 1,234 mm`), as multiples of the text's size. */
const ROW_EM = 1.75;
const LABEL_EM = 7;
/** Under this height, px, what is inside the airframe is too small to read as anything but marks. */
const LEGIBLE = 16;

export function SideView(props: {
  drawing: Drawing;
  centers: Centers | null;
  units: Units;
  selected: string | null;
  select: (part: string | null) => void;
}) {
  const { drawing, centers, units, selected, select } = props;
  const [holder, { width, height, text }] = useSize<HTMLDivElement>();
  const rowPx = ROW_EM * text;
  const { outlines, box } = useMemo(() => side(drawing), [drawing]);

  const [fore, low, aft, high] = box;
  const room = { across: width - 2 * SIDE, up: height - TOP - 5 * rowPx };
  const drawn = room.across > 0 && room.up > 0 && Number.isFinite(aft - fore) && aft > fore;
  const scale = drawn ? Math.min(room.across / (aft - fore), room.up / Math.max(high - low, 1e-6)) : 0;
  const inner = Math.max(
    ...outlines.filter(({ inside }) => inside).flatMap(({ points }) => {
      const ups = points.map(([, up]) => up);
      return scale * (Math.max(...ups) - Math.min(...ups));
    }),
    0,
  );
  const shown = outlines.filter(({ inside, part }) => !inside || inner >= LEGIBLE || part === selected);
  // Centered, and never larger than fits: one scale both ways.
  const left = (width - scale * (aft - fore)) / 2;
  const middle = TOP + room.up / 2 + (scale * (high + low)) / 2;
  const x = (stationM: number) => left + scale * (stationM - fore);
  const y = (upM: number) => middle - scale * upM;
  const path = (points: Point[]) =>
    points.map(([s, up], i) => `${i ? 'L' : 'M'}${x(s).toFixed(2)} ${y(up).toFixed(2)}`).join('');
  // Rows of labels start just under the lowest thing drawn.
  const under = y(low) + rowPx;
  const labelPx = LABEL_EM * text;

  // The forward mark's label goes to its left and the aft one's to its right, each turned over where
  // it would pass the edge. The one turned over sits a row lower, clear of the other's leader.
  const marks = centers
    ? [
        { words: 'CG', at: centers.cg_m },
        ...(centers.cp_m == null ? [] : [{ words: 'CP', at: centers.cp_m }]),
      ].sort((one, other) => one.at - other.at)
    : [];
  const aftTurned = marks.length > 1 && x(marks[1]!.at) + labelPx > width;
  const labels = marks.map((mark, index) => {
    const first = index === 0;
    const turned = first ? x(mark.at) < labelPx : aftTurned;
    return { ...mark, end: first !== turned, down: under + (first !== aftTurned ? 1 : 0) * rowPx };
  });

  const whole = station(drawing.length_m, units);
  const selectedPart = drawing.parts.find((part) => part.id === selected);
  const summary = [
    `Side view, nose to the left. ${line(whole)} long.`,
    centers && `Leaving the rail, center of gravity ${line(station(centers.cg_m, units))} from the nose tip.`,
    centers?.cp_m != null && `Center of pressure ${line(station(centers.cp_m, units))}.`,
    selectedPart && `${selectedPart.name} is selected.`,
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className="picture" ref={holder}>
      {drawn && (
        <svg width={width} height={height} role="img" aria-label={summary} data-side-view>
          <g onClick={() => select(null)}>
            <rect className="paper" width={width} height={height} />
          </g>
          {shown.map((outline, index) => (
            <path
              key={index}
              className={[
                'outline',
                outline.inside && 'inside',
                outline.part === selected && 'selected',
              ]
                .filter(Boolean)
                .join(' ')}
              d={path(outline.points) + (outline.closed ? 'Z' : '')}
              onClick={() => select(outline.part)}
            />
          ))}
          <g className="over">
            <path className="axis" d={`M${x(fore) - 12} ${y(0)}H${x(aft) + 12}`} />
            {labels.map(({ words, at, down }) => (
              <path key={words} className="leader" d={`M${x(at)} ${y(0)}V${down}`} />
            ))}
            {labels.map(({ words, at, end, down }) => (
              <text key={words} x={x(at) + (end ? -6 : 6)} y={down} textAnchor={end ? 'end' : 'start'}>
                {words} {line(station(at, units))}
              </text>
            ))}
            {centers && (
              <g className="mark" transform={`translate(${x(centers.cg_m)} ${y(0)})`}>
                <circle r="7" />
                <path className="solid" d="M0 0V-7A7 7 0 0 1 7 0ZM0 0V7A7 7 0 0 1 -7 0Z" />
              </g>
            )}
            {centers?.cp_m != null && (
              <g className="mark" transform={`translate(${x(centers.cp_m)} ${y(0)})`}>
                <circle r="7" />
                <circle className="solid" r="2.25" />
              </g>
            )}
            {/* From the nose tip to the airframe's aft end: a motor may hang out past it. */}
            <path
              className="dimension"
              d={`M${x(0)} ${under + 2.4 * rowPx}v${rowPx}M${x(drawing.length_m)} ${under + 2.4 * rowPx}v${rowPx}M${x(0)} ${under + 2.9 * rowPx}H${x(drawing.length_m)}`}
            />
            <text className="on-line" x={x(drawing.length_m / 2)} y={under + 2.9 * rowPx} textAnchor="middle">
              {line(whole)}
            </text>
          </g>
        </svg>
      )}
    </div>
  );
}
