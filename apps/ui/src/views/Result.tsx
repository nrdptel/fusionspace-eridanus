// What the flight did, and how far to trust it: every number a prediction, with its range, its
// cautions and the trust note beside it.
import type { ReactNode } from 'react';
import type { ApogeeRanges, Flown, OwnLaunch, Problem, Termination } from '../engine/types';
import { Icon } from '../icons';
import {
  diameter,
  distance,
  fixed,
  height,
  line,
  margin,
  railSpeed,
  range,
  station,
  topSpeed,
  wind,
  type Shown,
  type Units,
} from '../units';

/** The ranges as they come: on the way, given, or why there are none. */
export type Ranges =
  | { state: 'flying'; done: number }
  | { state: 'given'; ranges: ApogeeRanges }
  | { state: 'none'; why: string };

/** The scattered flights in all (`hpr::ranges::ScatteredFlights::RUNS`). */
export const FLIGHTS = 1000;

export function Result(props: { flown: Flown; ranges: Ranges; units: Units }) {
  const { flown, ranges, units } = props;
  const { summary, trust, warnings } = flown.report;
  const off = summary.rail_exit_stability;
  const onPad = summary.pad_stability?.static_margin.margin_cal;
  const least = summary.min_static_margin_cal;
  const rail = flown.launch.rail_length_m;
  return (
    <>
      <Apogee flown={flown} ranges={ranges} units={units} />
      {flown.own_launch && <Own launch={flown.own_launch} units={units} />}
      {onPad != null && (
        // The pad's comes first, as in `hpr sim`: a rule for a rocket on the pad asks for that one.
        <Readout label="Static margin, on the pad" shown={margin(onPad)}>
          {off?.static_margin.margin_cal != null && (
            <>
              {line(margin(off.static_margin.margin_cal))} off the rail: CG{' '}
              {line(station(off.cg_station_m, units))}
              {off.static_margin.cp_station_m != null &&
                `, CP ${line(station(off.static_margin.cp_station_m, units))}`}
              .{' '}
            </>
          )}
          {flown.caliber && (
            <b>
              A caliber here is{' '}
              {flown.caliber.nose_base ? 'the nose base’s diameter' : 'the diameter the file gives'},{' '}
              {line(diameter(flown.caliber.diameter_m, units))}, not the widest body’s,{' '}
              {line(diameter(flown.caliber.widest_body_diameter_m, units))}.{' '}
            </b>
          )}
          {least && `Least in flight ${line(margin(least.value))}, at ${line({ value: fixed(least.time_s, 1), unit: 's' })}.`}
          {flown.margin_reads_high.map((why) => (
            <b className="range" key={why}>
              {why}.
            </b>
          ))}
        </Readout>
      )}
      {summary.rail_exit_speed_m_s && (
        <Readout
          label="Speed off the rail"
          shown={railSpeed(summary.rail_exit_speed_m_s.value, units)}
        >
          {/* The earlier, slower instant, as `hpr sim` gives it: some rules count this one. */}
          {summary.tip_off_speed_m_s &&
            `${line(railSpeed(summary.tip_off_speed_m_s.value, units))} with one guide left. `}
          {flown.rail_speed_at_most ? (
            <b>At most: {flown.rail_speed_at_most}.</b>
          ) : (
            <span className="rail-length">{line(distance(rail, units))} of rail</span>
          )}
        </Readout>
      )}
      {/* An unstable rocket's top speed means as little as its height. */}
      {flown.predicts && summary.max_speed_m_s && (
        <Readout label="Top speed" shown={topSpeed(summary.max_speed_m_s.value, units)}>
          {summary.max_mach && `Mach ${fixed(summary.max_mach.value, 2)}, `}
          {line({ value: fixed(summary.max_speed_m_s.time_s, 1), unit: 's' })} after launch
          {flown.top_speed_in_fall && (
            <b className="range">In the fall, with no parachute open: not a prediction.</b>
          )}
        </Readout>
      )}
      {warnings.length > 0 && (
        <Details title={count(warnings.length, 'caution', 'cautions')} caution>
          {warnings.map((warning) => warning.message)}
        </Details>
      )}
      <section className="trust" aria-labelledby="trust">
        <h3 id="trust">How far to trust it</h3>
        <p>{trust}</p>
      </section>
    </>
  );
}

/** Why a flight has no highest point, by how it ended. */
const NO_APOGEE: Record<Termination, string> = {
  no_liftoff: 'The rocket never left the foot of the rail: its motor doesn’t lift it.',
  stalled_on_rail: 'The rocket stopped on the rail: its motor doesn’t carry it off the end.',
  time_cap: 'The flight was stopped on its way up: it took longer than the simulator follows a flight.',
  step_limit: 'The flight was stopped on its way up: it took more steps than the simulator allows a flight.',
  ground_hit: 'The flight came down without a highest point.',
  separated: 'The rocket came apart on its way up.',
};

function Apogee({ flown, ranges, units }: { flown: Flown; ranges: Ranges; units: Units }) {
  const { apogee } = flown.report.summary;
  if (!flown.predicts) {
    return (
      <section className="readout" data-apogee="none">
        <h3>Apogee</h3>
        <p className="refused">Not a prediction</p>
        <p>
          The rocket is unstable under power, so a height worked out for it would mean nothing. The
          cautions below say when.
        </p>
      </section>
    );
  }
  if (!apogee) {
    return (
      <section className="readout" data-apogee="none">
        <h3>Apogee</h3>
        <p className="refused">None</p>
        <p>{NO_APOGEE[flown.report.summary.termination]}</p>
        {['no_liftoff', 'stalled_on_rail'].includes(flown.report.summary.termination) && (
          <p>
            Check the masses and sizes in the file: one that is far from the real rocket’s does this.
            Another motor may fly it.
          </p>
        )}
      </section>
    );
  }
  const notes = ranges.state === 'given' ? ranges.ranges.issues.map((issue) => issue.message) : [];
  if (notes.length > 0 && flown.ranges_apart) notes.unshift(flown.ranges_apart);
  return (
    <Readout label="Apogee, predicted" shown={height(apogee.height_above_ground_m, units)} large>
      <span aria-live="polite" data-range={ranges.state}>
        {ranges.state === 'flying' && (
          <>
            {/* The number stays out of the announcement: it changes twenty times. */}
            Working out its range
            <span aria-hidden="true"> ({Math.round((100 * ranges.done) / FLIGHTS)}%)</span>
          </>
        )}
        {ranges.state === 'none' && `No range: ${ranges.why}.`}
        {ranges.state === 'given' && <Given ranges={ranges.ranges} units={units} />}
      </span>
      {notes.length > 0 && (
        <Details title={count(notes.length, 'note on this range', 'notes on this range')}>{notes}</Details>
      )}
    </Readout>
  );
}

/** The launch the file's own simulations were set to, where it isn't the one flown here. */
function Own({ launch, units }: { launch: OwnLaunch; units: Units }) {
  // Where there are several, the shortest rod, the largest lean and the strongest wind come first, so
  // that "or 2 more" never stands for one of them. The sites keep the file's order.
  const least = (values: number[]) => values.toSorted((a, b) => a - b);
  const most = (values: number[]) => values.toSorted((a, b) => b - a);
  const parts = [
    either(least(launch.rod_length_m), (m) => line(distance(m, units, 2)), 'a rod of '),
    either(most(launch.rod_lean_deg), (deg) => `${fixed(deg, 1)}°`, 'a lean of '),
    either(launch.elevation_m, (m) => line(distance(m, units, 0)), 'a site at '),
    either(most(launch.wind_speed_m_s), (mPerS) => line(wind(mPerS, units)), 'a wind of '),
  ].filter((part) => part !== null);
  return (
    <p className="own" data-own-launch>
      <b>This file was set to fly another launch: {parts.join(', ')}.</b> These figures are for the
      launch at the window’s foot, and that one would change them.
    </p>
  );
}

/** `what` and its values, `1.00 m`, `1.00 m or 1.20 m`, or the first two and how many more. */
function either(values: number[], show: (value: number) => string, what: string): string | null {
  if (values.length === 0) return null;
  const [one, two, ...rest] = values.map(show);
  const more = rest.length > 0 ? ` or ${rest.length} more` : '';
  return what + (two === undefined ? one : more ? `${one}, ${two}${more}` : `${one} or ${two}`);
}

function Given({ ranges, units }: { ranges: ApogeeRanges; units: Units }) {
  if (ranges.ranges.length === 0) return <>No range: {ranges.not_given}.</>;
  const given = [...ranges.ranges].reverse();
  const percent = (level: number) => `${fixed(100 * level, 0)}% range`;
  // Those with no apogee to rank: none reached, or one that says nothing of how high the flight goes.
  const beyond = ranges.without_apogee + ranges.unstable + ranges.motor_lit_after_apogee;
  // What a range is worth stands with it, always: how many logged flights such a range held.
  const held = given.map(({ level, logs_held }) => `${logs_held} fell inside such a ${percent(level)}`);
  return (
    <>
      {given.map(({ level, low_m, high_m }) => (
        <b className="range" key={level}>
          {percent(level)} {range(low_m, high_m, units)}
        </b>
      ))}
      <span className="held">
        Of {given[0]!.logs} logged flights, {held.join(' and ')}.
      </span>
      {beyond > 0 && (
        <span className="range">
          {beyond} of the {ranges.runs} scattered flights reached no apogee, or one that is no
          prediction. Each is counted beyond both ends of a range.
        </span>
      )}
    </>
  );
}

function Readout(props: { label: string; shown: Shown; large?: boolean; children: ReactNode }) {
  const { label, shown, large, children } = props;
  return (
    <section className="readout" data-large={large || undefined}>
      <h3>{label}</h3>
      <p className="number">
        <span className="value">{shown.value}</span> <span className="unit">{shown.unit}</span>
      </p>
      <div className="under">{children}</div>
    </section>
  );
}

/** A list behind its count, open at a click. */
export function Details(props: { title: string; caution?: boolean; children: ReactNode[] }) {
  return (
    <details className="notes">
      <summary>
        {props.caution && <Icon name="caution" />} {props.title}
      </summary>
      <ul>
        {props.children.map((each, index) => (
          <li key={index}>{each}</li>
        ))}
      </ul>
    </details>
  );
}

export function count(number: number, one: string, more: string): string {
  return `${number} ${number === 1 ? one : more}`;
}

/** A problem in its three parts: what happened, why, and what to do. */
export function ProblemNote(props: { problem: Problem; close?: () => void }) {
  const { problem, close } = props;
  return (
    <section className="problem" role="alert">
      <Icon name="caution" />
      <div>
        <h2>{problem.what}</h2>
        <p>{problem.why}.</p>
        {problem.fix && <p>{problem.fix}</p>}
      </div>
      {close && (
        <button type="button" onClick={close}>
          Close
        </button>
      )}
    </section>
  );
}
