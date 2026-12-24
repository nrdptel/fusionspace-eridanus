// The npm package in Node.js: RocketPy's Calisto flown from the request the C example flies, held
// to RocketPy's numbers and to the digits the C example prints, and what the package refuses.
// `cargo xtask bindings --node` type-checks this file against the package's types and runs it.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";

import { columnNames, simulate, version } from "@fusionspace/hpr";
import type { Flight, FlightReport, FlightRequest, HprError } from "@fusionspace/hpr";

const REPOSITORY = process.env.HPR_REPOSITORY ?? ".";
const read = (path: string): string => readFileSync(`${REPOSITORY}/${path}`, "utf8");
const calisto = (): FlightRequest => JSON.parse(read("crates/hpr-ffi/examples/calisto.json"));

/** Where RocketPy's heights start above the ground, m: `START_M` in the C example. */
const START_M = 1.25;

/** The validation suite's row for one metric: HPR Sim's number, RocketPy's, and the bound. */
interface Row {
  case: string;
  metric: string;
  measured: number;
  reference: number;
  tolerance: { relative?: number };
}
const ROWS: Row[] = JSON.parse(read("validation/reports/latest.json")).comparisons.filter(
  (row: Row) => row.case === "flight-calisto-tests-motor-at-minus-1.373",
);

const thrown =
  (code: HprError["code"], says: string) =>
  (error: unknown): boolean => {
    const { name, code: found, message } = error as HprError;
    assert.equal(name, "HprError");
    assert.equal(found, code);
    assert.ok(message.includes(says), message);
    return true;
  };

function column(flight: Flight, name: string): Float64Array {
  const values = flight.column(name);
  assert.ok(values, name);
  assert.equal(values.length, flight.rows);
  return values;
}

/** The flight measured as RocketPy defines each number, as the C example does. */
function measure(flight: Flight): Record<string, number> {
  const { summary, events }: FlightReport = flight.report;
  const burnout = events.find((event) => event.kind === "burnout");
  assert.ok(summary.apogee && summary.max_mach && summary.max_acceleration_m_s2 && burnout);
  const time = column(flight, "time_s");
  const height = column(flight, "height_above_ground_m");
  const climb = column(flight, "vertical_speed_m_s");
  const row = height.findLastIndex((value) => value > START_M);
  const share = (height[row] - START_M) / (height[row] - height[row + 1]);
  return {
    apogee_agl_m: summary.apogee.height_above_ground_m - START_M,
    apogee_time_s: summary.apogee.time_s,
    max_mach: summary.max_mach.value,
    max_acceleration_m_s2: summary.max_acceleration_m_s2.value,
    burnout_altitude_agl_m: burnout.height_above_ground_m - START_M,
    burnout_speed_m_s: Math.hypot(...burnout.cg_velocity_enu_m_s),
    flight_time_s: time[row] + share * (time[row + 1] - time[row]),
    impact_speed_m_s: -(climb[row] + share * (climb[row + 1] - climb[row])),
  };
}

test("Calisto flies within the suite's bounds of RocketPy, and prints what the C example does", () => {
  const names = columnNames();
  const [timeAt, heightAt] = [names.indexOf("time_s"), names.indexOf("height_above_ground_m")];
  let passed = -1;
  let watched = 0;
  const flight = simulate(calisto(), (row) => {
    watched += 1;
    if (passed < 0 && row[heightAt] > 1000) {
      passed = row[timeAt];
    }
  });
  assert.equal(watched, flight.rows);

  const lines = [`Climbed past 1000 m at ${passed.toFixed(2)} s.`, ""];
  const cells = (...[metric, ...rest]: string[]): string =>
    metric.padEnd(24) + rest.map((cell, i) => cell.padStart([10, 10, 12, 9][i])).join("");
  lines.push(cells("metric", "HPR Sim", "RocketPy", "difference", "allowed"));
  for (const [name, ours] of Object.entries(measure(flight))) {
    const row = ROWS.find((row) => row.metric === name);
    assert.ok(row?.tolerance.relative, name);
    const difference = (ours - row.reference) / row.reference;
    assert.ok(Math.abs(difference) <= row.tolerance.relative, `${name}: ${ours}`);
    // The suite's own flight, not only one inside its bounds.
    assert.ok(Math.abs(ours - row.measured) <= 1e-5 * row.measured, `${name}: ${ours}`);
    const percent = (value: number): string => `${(100 * value).toFixed(2)}%`;
    lines.push(
      cells(
        name,
        ours.toPrecision(5),
        row.reference.toPrecision(5),
        (difference < 0 ? "" : "+") + percent(difference),
        percent(row.tolerance.relative),
      ),
    );
  }
  lines.push("", "Every difference is within its bound: yes", "");
  writeFileSync(process.env.HPR_PRINTED ?? "printed.txt", lines.join("\n"));
  flight.free();
});

test("a report says how far to trust it, and where less", () => {
  const { report } = simulate(calisto());
  assert.equal(report.version, version());
  assert.ok(report.trust.includes("never a go/no-go verdict"));
  assert.ok(report.warnings.length > 0);
  assert.ok(report.warnings.every((warning) => warning.message.length > 0));
});

test("the same request gives the same numbers, to the last bit", () => {
  assert.deepEqual(simulate(calisto()).report, simulate(calisto()).report);
});

test("the watching function can stop the flight, and what it throws comes back", () => {
  let rows = 0;
  assert.throws(() => simulate(calisto(), () => ++rows === 3), thrown("stopped", "stopped"));
  assert.equal(rows, 3);
  const mine = new RangeError("mine");
  assert.throws(
    () =>
      simulate(calisto(), () => {
        throw mine;
      }),
    (error) => error === mine,
  );
});

test("a request that can't be flown is refused, and says why", () => {
  const { rail, ...rest } = calisto();
  // A misspelled key, which must not fly a vertical rail instead.
  const misspelled = { ...rest, rail: { length_m: rail.length_m, inclination: 85 } };
  assert.throws(
    () => simulate(misspelled as unknown as FlightRequest),
    thrown("request", "rail"),
  );
  assert.throws(
    () => simulate({ ...rest, rail: { ...rail, length_m: NaN } }),
    thrown("request", "`length_m` is NaN"),
  );
  // JavaScript writes NaN as null, and a null here would fly the canopy's own coefficient.
  const canopy = {
    name: "main",
    diameter_m: 1.1,
    drag_coefficient: Number.parseFloat(""),
    trigger: { kind: "apogee" as const },
  };
  assert.throws(
    () => simulate({ ...rest, rail, parachutes: [canopy] }),
    thrown("request", "`drag_coefficient` is NaN"),
  );
  assert.throws(
    () => simulate({ ...rest, rail: { ...rail, length_m: -1 } }),
    thrown("flight", "rail"),
  );
  const boxed = { ...rail, length_m: new Number(NaN) as number };
  assert.throws(
    () => simulate({ ...rest, rail: boxed }),
    thrown("request", "`length_m` is NaN"),
  );
  const big = { ...rail, length_m: 5n as unknown as number };
  assert.throws(() => simulate({ ...rest, rail: big }), thrown("request", "isn't JSON"));
  assert.throws(() => simulate("{}" as unknown as FlightRequest), thrown("request", "object"));
});

test("a column no recording has is undefined", () => {
  assert.equal(simulate(calisto()).column("height"), undefined);
});
