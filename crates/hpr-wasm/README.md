# @fusionspace/hpr

A flight simulator for hobby and high-power rockets, in a web page or in Node.js, with no server.
It's the simulator of [FusionSpace HPR](https://hpr.fusionspace.co), written in Rust and compiled to
WebAssembly.

> **How far to trust it.** Every figure is an estimate from a model, not a measurement. The
> [Accuracy](https://hpr.fusionspace.co/accuracy.html) page says how close the simulator comes to
> logged flights and to other simulators. A request flies the standard atmosphere and one wind at every
> height, so on a warm day the apogee can read low, and in any wind the drift can read short. Show a report's `trust` and `warnings` with its figures,
> and let your range safety officer decide whether to fly.

The package isn't on npm yet. You build it from the repository, as
[C and the browser](https://hpr.fusionspace.co/c-and-the-browser.html) shows.

```js
import { simulate } from "@fusionspace/hpr";

const flight = simulate({
  design, // an HPR design document, parsed: `hpr convert` writes one from a .ork file
  site: { latitude_deg: 32.99, longitude_deg: -106.97, elevation_m: 1400 },
  wind: { speed_m_s: 4, from_deg: 270 },
  rail: { length_m: 5, inclination_deg: 85, heading_deg: 270 }, // leaning west, into the wind
  parachutes: [{ name: "main", cd_s_m2: 0.8, trigger: { kind: "apogee" } }],
});

const { summary, warnings, trust } = flight.report;
console.log(summary.apogee?.gain_m); // meters above the pad
for (const warning of warnings) console.log(warning.message);
console.log(trust);
const height = flight.column("height_above_ground_m"); // a Float64Array, one value a row
flight.free();
```

In a browser, load the module once before the first flight:

```js
import init, { simulate } from "@fusionspace/hpr";
await init();
```

The package carries its own TypeScript types for the request, the report and each function.
[C and the browser](https://hpr.fusionspace.co/c-and-the-browser.html) covers the request, what the package can't fly yet, and how a flight can run in a worker
so the page stays responsive.

The project's own code is MIT OR Apache-2.0. The simulator it is built from also carries OpenRocket's
parts files, which are Apache-2.0, so the package's declared license is `(MIT OR Apache-2.0) AND
Apache-2.0`.
