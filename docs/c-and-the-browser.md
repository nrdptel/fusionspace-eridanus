# C and the browser

Fly a rocket from a C program, a web page or Node.js by handing the simulator one JSON request.

HPR Sim has a C interface and a [WebAssembly](https://webassembly.org/) package. With them, a program
that isn't in Rust or Python can fly a rocket, with no server and no network. Both take the same request:
a design, a launch site, a rail and the parachutes. Both give back the same report. Any language
that can call C, such as C++, C#, Swift or Julia, can use the C interface.

> **How far to trust it.** Neither adds any physics: a test holds a request's flight to
> [the builder's](the-builder.md), bit for bit. On every change, both fly RocketPy's example rocket
> Calisto. The apogee comes out 0.05% above RocketPy's. All sixteen numbers
> [the validation suite](accuracy.md) scores on that flight are inside its bounds. Both simulators fly
> the same drag there, so that doesn't test HPR Sim's own, and neither is a real flight. For those, rely
> on [Accuracy](accuracy.md#real-flights). On a warm day the apogee can read low, and in any wind the drift
> can read short ([what is not here yet](#what-is-not-here-yet)). Show a report's `trust` and
> `warnings` beside its figures.

Your rocket flies HPR Sim's own drag, unless you give a table of your own. With HPR Sim on its own drag
and RocketPy on its examples', six apogees run from more than 7% below RocketPy's to more than 10% above
([Accuracy](accuracy.md)).

Neither is published yet, so you build them from this repository. Clone it, and install the Rust
toolchain ([what you need](getting-started.md#what-you-need)).

## From C

Build the library, link it, and call one function to fly.

### Build the library

From the repository's root:

```bash
cargo build --release -p hpr-ffi
```

This writes a shared library and a static one into `target/release`. The shared one is
`libhpr_ffi.so` on Linux, `libhpr_ffi.dylib` on a Mac and `hpr_ffi.dll` on Windows, where you link
`hpr_ffi.dll.lib`. The header is
[`crates/hpr-ffi/include/hpr.h`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-ffi/include/hpr.h),
and it compiles as C and as C++.

### Fly from a C program

[`fly.c`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-ffi/examples/fly.c)
reads a request from a file, flies it and prints a few numbers. Every warning, and how far to trust
the flight, go to the error stream:

<!-- quote: crates/hpr-ffi/examples/fly.c -->
```c
/* Flies the request in the file it is given, and prints the flight's main numbers. Its warnings and
 * how far to trust it go to stderr.
 */
#include <stdio.h>
#include <stdlib.h>

#include "hpr.h"

/* A number of the report, by its place there. A flight that never climbs has no apogee, so check. */
static double number(const hpr_flight *flight, const char *pointer)
{
    double value = 0.0;
    if (hpr_flight_number(flight, pointer, &value) != HPR_OK) {
        fprintf(stderr, "the report has no number at %s\n", pointer);
        exit(EXIT_FAILURE);
    }
    return value;
}

int main(int argc, char **argv)
{
    static char request[4000000]; /* all zero bytes, so the text read into it ends in one */
    char *error = NULL, *message = NULL, pointer[64];
    hpr_flight *flight = NULL;
    FILE *file = argc == 2 ? fopen(argv[1], "rb") : NULL;
    size_t length = 0;
    int index;

    if (file == NULL) {
        fprintf(stderr, "usage: fly request.json\n");
        return EXIT_FAILURE;
    }
    length = fread(request, 1, sizeof request, file);
    fclose(file);
    if (length == sizeof request) {
        fprintf(stderr, "the request is longer than this program reads\n");
        return EXIT_FAILURE;
    }

    if (hpr_fly(request, NULL, NULL, &flight, &error) != HPR_OK) {
        fprintf(stderr, "it didn't fly: %s\n", error);
        hpr_string_free(error);
        return EXIT_FAILURE;
    }

    printf("Apogee:    %.1f m above the pad at %.2f s\n",
           number(flight, "/summary/apogee/gain_m"),
           number(flight, "/summary/apogee/time_s"));
    printf("Top speed: %.0f m/s (Mach %.2f)\n", number(flight, "/summary/max_speed_m_s/value"),
           number(flight, "/summary/max_mach/value"));
    printf("Landing:   %.0f m from the pad at %.1f m/s\n",
           number(flight, "/summary/landing/distance_m"),
           number(flight, "/summary/landing/ground_hit_speed_m_s"));

    for (index = 0;; index++) {
        snprintf(pointer, sizeof pointer, "/warnings/%d/message", index);
        if (hpr_flight_text(flight, pointer, &message) != HPR_OK) {
            break;
        }
        fprintf(stderr, "\nWarning: %s\n", message);
        hpr_string_free(message);
    }
    if (hpr_flight_text(flight, "/trust", &message) == HPR_OK) {
        fprintf(stderr, "\n%s\n", message);
        hpr_string_free(message);
    }
    hpr_flight_free(flight);
    return EXIT_SUCCESS;
}
```

Compile it and fly Calisto, whose request is beside it:

```bash
cc crates/hpr-ffi/examples/fly.c -I crates/hpr-ffi/include -L target/release -lhpr_ffi -o fly
LD_LIBRARY_PATH=target/release ./fly crates/hpr-ffi/examples/calisto.json
```

On a Mac the variable is `DYLD_LIBRARY_PATH`. On Windows, put `hpr_ffi.dll` beside the program, and
compile from Visual Studio's developer command line:

```text
cl /I crates\hpr-ffi\include crates\hpr-ffi\examples\fly.c target\release\hpr_ffi.dll.lib
fly.exe crates\hpr-ffi\examples\calisto.json
```

It prints:

<!-- quote: crates/hpr-ffi/examples/fly.output.txt -->
```text
Apogee:    2613.7 m above the pad at 22.88 s
Top speed: 244 m/s (Mach 0.73)
Landing:   1279 m from the pad at 7.7 m/s
```

After them come Calisto's warnings and the report's `trust` text. Some warnings name known issues the
flight meets. One says the wind is flown at one speed at every height. Another says the drogue opens
1.5 s after apogee, so the landing isn't a prediction. The project's automatic checks (CI) compare only the numbers, because the
warnings' text changes as the known issues do. In your own program, show the warnings where the
numbers are.

A longer program, `calisto.c`, checks eight of the suite's sixteen numbers against RocketPy's, but
not the two drifts.

CI compiles both programs on Linux, macOS and Windows, on x86-64 and ARM, and fails if either
prints other numbers.

### The rules of the interface

- Text is UTF-8 and ends in a zero byte. A string you get through a `char **` is yours to free, with
  `hpr_string_free` and nothing else. A string returned as `const char *` isn't yours to free.
- `hpr_fly`, `hpr_simulate_json`, `hpr_flight_number` and `hpr_flight_text` return a status. It's
  `HPR_OK`, or a code for the kind of failure. The first two also say why a call failed, through the
  `error` argument, which may be null.
- `hpr_flight_column` returns null for a name that is no column's, and `hpr_column_name` for a place
  past the last one, so check. A column belongs to its flight, and freeing the flight frees it.
- You name a place in the report by its [JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901), such
  as `/summary/apogee/gain_m`, so you need no JSON reader. `HPR_NOT_FOUND` means the report has no
  number there. A flight that never climbs has no apogee, so check for it.
- Threads can each fly their own flights at the same time.
- A flight always ends: the simulator stops at an hour of flight or a million steps. A request that
  takes it that far, such as a huge parachute, can use a lot of memory. To stop one sooner,
  return a nonzero value from the function `hpr_fly` calls with each row.

| function | what it does |
|---|---|
| `hpr_fly` | flies a request and keeps the flight; it can call a function of yours with each row |
| `hpr_simulate_json` | flies a request and gives the whole report as JSON text |
| `hpr_flight_number`, `hpr_flight_text` | read one value of a kept flight's report |
| `hpr_flight_report` | gives a kept flight's report as JSON text |
| `hpr_flight_row_count`, `hpr_flight_column` | give the recording, a column at a time, as an array of `double` |
| `hpr_column_count`, `hpr_column_name` | list the recording's columns |
| `hpr_flight_free`, `hpr_string_free` | free a flight, and a string |
| `hpr_version`, `hpr_abi_version` | give the library's version and the interface's |

The interface's version, `HPR_ABI_VERSION`, goes up when a change would break a program that's
already built. Compare it with `hpr_abi_version()` when your program starts. Until release 1.0, a new
minor version may change the interface.

## From JavaScript

Build the package, then call `simulate` with a request.

### Build the package

The package needs [`wasm-bindgen`](https://github.com/wasm-bindgen/wasm-bindgen)'s command, at the
version `Cargo.lock` names. The build tells you the version, and how to install it, if yours isn't
that one.

From the repository's root:

```bash
cargo xtask bindings --package
```

This writes the package, `@fusionspace/hpr`, into `target/npm/hpr`. It carries TypeScript types for
the request, the report and every function. From your own project's folder, pack it into one file and
install that:

```bash
npm pack ../fusionspace-eridanus/target/npm/hpr
npm install ./fusionspace-hpr-*.tgz
```

Do both again after a rebuild. Installing the folder itself works in Node.js, but npm only links to it,
and Vite's development server won't serve a file from outside the project.

### Fly in Node.js

[`fly.mjs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-wasm/examples/fly.mjs)
does what the C program does. It needs Node.js 24 or later, the version CI runs. Copy it into your
project, with
[`calisto.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-ffi/examples/calisto.json),
the request it flies:

<!-- quote: crates/hpr-wasm/examples/fly.mjs -->
```js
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
```

`node fly.mjs calisto.json` prints the same numbers as the C program, and CI checks that it does.

### Fly in a web page

In a browser, load the module once, then fly as often as you like:

```js
import init, { simulate } from "./hpr/hpr.js";

await init();
const request = await (await fetch("calisto.json")).json();
const flight = simulate(request);
```

Here `target/npm/hpr` is copied beside the page as `hpr`. The page has to come from a web server, as a
browser won't load a module for a page opened from a file. With a bundler, import from
`"@fusionspace/hpr"` instead.

`simulate` returns when the flight has landed, so a page that calls it can't redraw until then. Call
it from a [web worker](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API) to keep the
page responsive. Give it a function as its second argument to see each row as it's made, and return
`true` from that function to stop the flight.

A flight holds memory outside JavaScript's own, which a browser may free late, so call `free()` when
you're done with it. A request that can't be flown throws an `HprError`. Its `code` is `"request"`, `"flight"` or
`"stopped"`, and its message says why.

The module is about 3 MB. CI runs the package in Node.js, not in a browser. The last digits can differ from the C library's,
since WebAssembly brings its own `sin`, `exp` and the like. CI holds Calisto's numbers to within
0.001% of the suite's.

## The request

A request is one JSON object, in SI units, with its angles in degrees. Only `design`, `site` and
`rail` are required:

```json
{
  "design": { "format": "hpr-design", "…": "…" },
  "site": { "latitude_deg": 32.99, "longitude_deg": -106.97, "elevation_m": 1400 },
  "wind": { "speed_m_s": 4, "from_deg": 270 },
  "rail": { "length_m": 5, "inclination_deg": 85, "heading_deg": 270 },
  "parachutes": [
    { "name": "drogue", "diameter_m": 0.5, "trigger": { "kind": "apogee" }, "released_by": 1 },
    { "name": "main", "cd_s_m2": 1.8,
      "trigger": { "kind": "altitude", "height_above_ground_m": 200 } }
  ],
  "record": { "interval_s": 0.1 }
}
```

`design` is the whole content of a `.hpr` file in [the HPR design format](format/hpr.md), not its
path. Inside it, a key that ends in `_rad` is an angle in radians. To fly an OpenRocket `.ork`
file, convert it with [`hpr convert`](cli.md#hpr-convert)
([install `hpr`](getting-started.md#install-a-release)) and put the result in a request. The
command [`jq`](https://jqlang.org/) can do that from a shell:

```bash
hpr convert my-rocket.ork my-rocket.hpr
jq -n --slurpfile design my-rocket.hpr '{
  design: $design[0],
  site: {latitude_deg: 32.99, longitude_deg: -106.97, elevation_m: 1400},
  rail: {length_m: 5}
}' > request.json
```

A rocket alone, as the files in
[`validation/designs/`](https://github.com/nrdptel/fusionspace-eridanus/tree/main/validation/designs)
hold it, works too.

| key | what it sets | when you leave it out |
|---|---|---|
| `configuration` | the motor configuration to fly, by its id | the design's default, or its only one |
| `site` | latitude (north positive), longitude (east positive, so negative in the Americas) and height above sea level | required |
| `wind` | a wind that is the same at every height, by the direction it blows from | no wind |
| `rail` | its length, its angle above the horizon and the direction it leans toward | the length is required; the rail is vertical, and a tilted one with no heading leans north |
| `parachutes` | each one's drag area or diameter, when it opens, and which one's opening cuts it away | a `.hpr` file's own fly, and a rocket alone has none; an empty list flies none |
| `drag_table` | a drag coefficient against Mach number, in place of HPR Sim's own drag | HPR Sim's drag |
| `record` | seconds between the recording's rows | a row at every step the simulator takes |

A parachute's `trigger` has a `kind`: `apogee`, `altitude`, `time` (with `time_s`, seconds after
launch) or `motor_delay`, which is the motor's own ejection charge. For that one, the motor in the
design needs a delay in seconds. Calisto's has none, so a request that asks for it there is refused.
`lag_s` adds seconds before it opens. `released_by` counts the list from 0, so `1` above names the
main: when it opens, it cuts the drogue away. In place of `cd_s_m2`, you can give `diameter_m`, with
a `canopy` kind or a `drag_coefficient` if you know one:

```json
{ "name": "main", "diameter_m": 0.9, "trigger": { "kind": "motor_delay" } }
```

A drag table is rows of Mach number and drag coefficient, with a second list, `power_on`, for while
the motor burns. Start it at Mach 0, because below its first row that row's drag is flown:

```json
{
  "power_off": [[0, 0.5], [0.8, 0.52], [1.1, 0.7]],
  "power_on": [[0, 0.45], [0.8, 0.47], [1.1, 0.65]]
}
```

A key the request doesn't know is refused, by name. If it weren't, a misspelled `inclination_deg`
would fly a vertical rail and say nothing. A key given twice is refused too. So is a JavaScript `NaN`,
which JSON would turn into a key left out. A JavaScript `undefined` isn't: like any key left out, it
flies the default. The full list of keys is the
[request's JSON Schema](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/bindings/flight-request.schema.json).

## The report

The report holds the flight's numbers, what happened and when, and where to trust it less:

- `summary` has the flight's numbers: the apogee, the top speed, the stability margins, the landing
  and the rest. One that a flight doesn't have is `null`.
- `events` lists liftoff, rail exit, burnout, apogee, each parachute's opening and the ground hit,
  each with its time, position and velocity.
- `warnings` says in words where the numbers deserve less trust. It might be a known issue the flight
  meets, a parachute that never opened, or a wind flown at one speed at every height. Show them
  beside the numbers.
- `trust` says what kind of figures these are, how simulated apogees compare with logged ones and
  what to rely on instead. Show it with any of them.

`summary.termination` says how the flight ended. It's `ground_hit` for one that came down. For any
other ending, such as a rocket that never lifted off, a warning says why there is no landing.

Two heights are easy to mix up. `height_above_ground_m` is where the rocket's center of gravity is
above the launch site, so it isn't zero on the rail. `gain_m` is how far that point has risen since
launch, which is what an altimeter and OpenRocket count from.

The recording holds the flight row by row. Its columns are the ones
[`hpr sim` exports](exporting-a-flight.md), in SI units: `time_s`, `height_above_ground_m`, `mach`
and the others. `hpr_column_name` lists them in C, and `columnNames()` in JavaScript.
`hpr_simulate_json` puts the recording in the report when the request has a `record`. A flight you
keep, in C or JavaScript, gives you its columns as arrays instead. The report's shape is the
[report's JSON Schema](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/bindings/flight-report.schema.json),
and a later version may add keys to it.

## What is not here yet

A request leaves these out. The first five can make a flight look safer than it is.

- The pad's own temperature and pressure. A flight uses the 1976 standard atmosphere at your site's
  height. On a day warmer than that the air is thinner, so a rocket can go higher than the report
  says. That's the side that matters for a waiver. `hpr sim` can shift the air to the pad's
  temperature, or fly the day's own air ([Launch-day weather](weather.md)).
- Wind that changes with height, and forecasts or soundings. By day the wind usually blows harder
  aloft than at the field. So with a ground reading flown at every height the drift reads short, and
  the rocket can land farther away than the report says.
- The slower fall with the airframe's own drag. `hpr sim` adds how much longer a fall under a small
  parachute could take, and where the rocket would then land. A report gives only the
  shorter fall.
- Stages that separate. A `.hpr` file with a stage that drops away on the climb is refused, and `hpr sim`
  flies most of them. One whose stages part at the top or after it flies as one stack, and so does a
  rocket alone with several stages. A real rocket that drops a stage usually climbs higher. Once it comes
  apart, one part can land faster and another can drift farther. The report warns of both.
- A check of the fins for flutter. The report says nothing of it, where `hpr sim` notes that it
  doesn't check them. Check them yourself: [When fins flutter](when-fins-flutter.md).
- The ranges that [`hpr sim` prints](cli.md#the-apogees-ranges) around its apogee.
- Reading a `.ork` file. Convert it with `hpr convert` first.
- Flying a design past an error its checks find, or one whose file wasn't read as written. It is
  refused. `hpr sim` can fly some of these, with `--accept-design-errors`.
- Monte Carlo runs and flight logs. The [command line](cli.md) and
  [Python](python.md) have them.
- A published package. Neither the C library nor `@fusionspace/hpr` is on a package index or in a
  release.
