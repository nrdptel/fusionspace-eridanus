// Flies the request in the file it is given: node fly.mjs calisto.json
// Prints the flight's main numbers. Its warnings and how far to trust it go to stderr.
import { readFileSync } from "node:fs";
import { simulate } from "@fusionspace/hpr";

const request = JSON.parse(readFileSync(process.argv[2], "utf8"));
const flight = simulate(request); // throws an HprError, which says why, if it can't fly
const { summary, warnings, trust } = flight.report;

// Each of these is null for a flight that has none, such as the apogee of one that never climbs.
const { apogee, landing, max_speed_m_s: speed, max_mach: mach } = summary;
if (!apogee || !landing || !speed || !mach) {
  throw new Error(`the flight has no apogee or no landing: ${summary.termination}`);
}
console.log(
  `Apogee:    ${apogee.gain_m.toFixed(1)} m above the pad at ${apogee.time_s.toFixed(2)} s`,
);
console.log(`Top speed: ${speed.value.toFixed(0)} m/s (Mach ${mach.value.toFixed(2)})`);
console.log(
  `Landing:   ${landing.distance_m.toFixed(0)} m from the pad ` +
    `at ${landing.ground_hit_speed_m_s.toFixed(1)} m/s`,
);
for (const warning of warnings) {
  console.error(`\nWarning: ${warning.message}`);
}
console.error(`\n${trust}`);
flight.free();
