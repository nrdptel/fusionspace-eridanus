// One suite for both engines: what the interface counts on, asked of whichever is running. The
// self-test runs it in the desktop window, and `tests/app.spec.ts` in each browser.
import { problem, replaced, type Engine } from './engine';

/** The Level 1 guide's rocket, in its file's own units, and what `hpr sim` prints for it. */
const EXAMPLE = { name: 'Level 1 guide rocket', motor: /H170/, length_m: 1.18 };
const PRINTED = {
  apogee_m: 1065.1,
  pad_margin_cal: 1.63,
  off_margin_cal: 1.69,
  cg_m: 0.811,
  cp_m: 0.923,
  rail_speed_m_s: 26.3,
  half_m: [988.3, 1139.4],
  most_m: [915.9, 1281.4],
};

/** Whether `value` is the one printed as `printed`, whichever way its last digit was rounded. */
const reads = (value: number | null | undefined, printed: number, digit: number) =>
  value != null && Math.abs(value - printed) < digit;

/** Everything that isn't as the interface counts on it: none for an engine that keeps to it. */
export async function contract(engine: Engine): Promise<string[]> {
  const wrong: string[] = [];
  const hold = (what: string, held: boolean) => held || wrong.push(what);

  const { launch } = await engine.start();
  hold('a launch from a vertical rail in no wind', launch.inclination_deg === 90 && launch.wind_speed_m_s === 0);

  const document = await engine.open({ from: 'example' });
  if (!document) return ['the example opens'];
  const { id, opened } = document;
  hold('the example by its name', opened.name === EXAMPLE.name);
  const first = opened.choices.find((choice) => choice.id === opened.first);
  hold('its motor chosen first', EXAMPLE.motor.test(first?.label ?? ''));
  if (!first) return wrong;

  const drawing = await engine.drawing(id, first.id);
  hold('its length', Math.abs(drawing.length_m - EXAMPLE.length_m) < 1e-9);
  hold('its motor drawn', drawing.parts.some((part) => part.kind === 'motor'));
  const bare = await engine.drawing(id, null);
  hold('and left out where no configuration is asked for', !bare.parts.some((p) => p.kind === 'motor'));
  hold('its mass at liftoff', (drawing.liftoff_mass_kg ?? 0) > 0);
  hold('and none given without a motor', bare.liftoff_mass_kg === null);

  const flown = await engine.fly(id, first.id, launch);
  const apogee_m = flown.report.summary.apogee?.height_above_ground_m ?? NaN;
  hold('an apogee', apogee_m > 0 && flown.predicts);
  const { summary } = flown.report;
  const off = summary.rail_exit_stability;
  hold('hpr sim’s apogee', reads(apogee_m, PRINTED.apogee_m, 0.1));
  hold('its margin on the pad', reads(summary.pad_stability?.static_margin.margin_cal, PRINTED.pad_margin_cal, 0.01));
  hold('its margin off the rail', reads(off?.static_margin.margin_cal, PRINTED.off_margin_cal, 0.01));
  hold('its CG', reads(off?.cg_station_m, PRINTED.cg_m, 0.001));
  hold('its CP', reads(off?.static_margin.cp_station_m, PRINTED.cp_m, 0.001));
  hold('its speed off the rail', reads(summary.rail_exit_speed_m_s?.value, PRINTED.rail_speed_m_s, 0.1));
  hold('its rail speed’s limit: it has no rail buttons', flown.rail_speed_at_most?.includes('rail button') === true);
  hold('a trust note', flown.report.trust.length > 0);

  let last = 0;
  let rising = true;
  const ranges = await engine.ranges(id, first.id, launch, (done) => {
    rising &&= done > last;
    last = done;
  });
  // The last count may come a moment after the answer.
  for (let look = 0; look < 50 && last < 1000; look += 1) {
    await new Promise((resume) => setTimeout(resume, 20));
  }
  hold('progress that only rises, to a thousand', rising && last === 1000);
  const [half, most] = ranges.ranges;
  hold(
    'the 50% range inside the 90%, with the counts of logged flights',
    !!half && !!most && most.low_m <= half.low_m && half.high_m <= most.high_m && most.logs === 60,
  );

  for (const [range, [low, high]] of [[half, PRINTED.half_m], [most, PRINTED.most_m]] as const) {
    hold('hpr sim’s ranges', reads(range?.low_m, low!, 0.1) && reads(range?.high_m, high!, 0.1));
  }

  // A run stopped halfway answers that it stopped, and gives no range over part of the flights.
  let halted = false;
  const stopped = engine.ranges(id, first.id, launch, () => {
    if (!halted) engine.stopRanges();
    halted = true;
  });
  hold('a stopped run says so', await failure(stopped).then((why) => why !== null && replaced(why)));

  const refused = await failure(engine.fly(id, 'no such configuration', launch));
  hold('a problem in three parts', !!refused?.what && !!refused.why && !!refused.fix);
  const second = await engine.open({ from: 'example' });
  hold('a new number for each open file', second !== null && second.id !== id);
  const late = await failure(engine.drawing(id, null));
  hold('no answer about a file no longer open', late !== null && replaced(late));
  return wrong;
}

async function failure(answer: Promise<unknown>) {
  try {
    await answer;
    return null;
  } catch (thrown) {
    return problem(thrown);
  }
}
