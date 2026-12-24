# Architecture (initial, revisable through ADRs)

This is the starting design. The maintainer owns it. Any change to the crate map, a core dependency,
or a public trait gets an entry in `DECISIONS.md` first.

## Principles

- **A pure core.** Physics crates hold data plus functions: no filesystem, network, threads or
  clocks. That keeps them testable, deterministic, WASM-ready and embeddable.
- **One canonical model.** Every importer maps into the `hpr-design` model, and every exporter maps
  out of it. The solver only ever sees the canonical model, never a foreign file. (Loft proved
  this pattern works.)
- **Traits at the seams.** Atmosphere, wind, aerodynamics, motor, integrator, event trigger,
  recovery device and observer/recorder are all traits. Built-in implementations are defaults,
  not the only option.
- **Features for weight.** `net`, `python`, `ffi`, `parallel` and `serde` are cargo features, so a
  minimal embed stays small.
- **Analyzing a flight stands on its own.** Reading a flight log and working out what it says is a
  use of this project in its own right: someone with a log, no design file and no wish to simulate
  anything is a first-class user. So `hpr-flightdata` must not depend on `hpr-sim`, which its
  manifest states as `forbids = ["fusionspace-hpr-sim"]` and `cargo xtask wasm-check` enforces. Anything that
  needs both a flight and a simulation of it lives in `hpr-forensics` (ADR-046).

## Crate map (workspace members under `crates/`; `xtask/` sits at the root, per ADR-001)

| crate | role | depends on |
|---|---|---|
| `hpr-core` | math (`glam` f64: `DVec3`/`DQuat`/`DMat3`), unit helpers, frames, Earth/gravity models, geodesics (`geographiclib-rs`, ADR-127), the magnetic field (WMM2025, ADR-125), interpolation tables, error types | none |
| `hpr-atmos` | USSA76/ISA, custom soundings, wind models (profiles, turbulence) | core |
| `hpr-motor` | solid-motor model (thrust, mass, CG and inertia over time), `.eng`/`.rse` I/O, catalog types | core |
| `hpr-design` | component tree, shapes, materials, mass properties, configurations/stages, design checks | core, motor |
| `hpr-aero` | Barrowman plus extensions, drag buildup, compressibility, damping, override tables | core, design |
| `hpr-sim` | 6-DOF engine: state, rail phase, integrators, events, recovery, staging, recorder | core, atmos, motor, design, aero |
| `hpr-analysis` | Monte Carlo, sensitivity, optimization, challenge specs (`parallel` feature uses rayon) | sim |
| `hpr-flightdata` | flight-log importers, the canonical flight record, filtering and smoothing, time alignment, and the readings taken from a flight with the provenance of each | core, atmos |
| `hpr-forensics` | a flight against a simulation of it: residuals, parameter identification, fault diagnosis | flightdata, sim, analysis |
| `hpr-format` | the new open design format: types, JSON Schema, versioning and migrations, container | design, io (ADR-111) |
| `hpr-io` | foreign formats: `.ork`, `.rkt`, `.CDX1`, RocketPy export, `.orc` parts DB; netCDF classic and ERA5 weather (ADR-081); GRIB2 (ADR-121); GeoTIFF elevation (ADR-128) | design, motor (ADR-055), atmos (ADR-081) |
| `hpr-net` | optional online sources plus the on-disk cache: Open-Meteo, NOAA GFS/RAP, soundings, elevation, ThrustCurve, motor.fusionspace.co | atmos, motor, core (standard gravity, ADR-120), io (GRIB2, ADR-121) |
| `hpr` (facade) | re-exports plus a RocketPy-like builder API (`Environment`, `Motor`, `Rocket`, `Flight`) | the crates above |
| `hpr-cli` | `hpr` binary: `sim`, `convert`, `motors`, `weather`, `mc`, `optimize`, `compare`, `analyze`, `diagnose`, `completions` (ADR-105; `validate` left it for `cargo xtask validate --check`, ADR-187) | facade with `net` (ADR-122); not validate (ADR-187) |
| `hpr-py` | PyO3/maturin bindings (abi3 wheels), with numpy outputs | facade |
| `hpr-ffi` | the C interface over `hpr::request`, its header written by `cargo xtask bindings` (ADR-460) | facade |
| `hpr-wasm` | wasm-bindgen package over `hpr::request`, its TypeScript types from the JSON Schemas (ADR-460) | facade (no net) |
| `hpr-validate` | validation harness: cases, oracle references, metrics, reports | facade, flightdata |
| `xtask` | dev automation: `wasm-check`, `refs`, `validate`, `site` (the documentation site, ADR-016), `schema`, `bench`, `notices` | none |

**Pure core** (ADR-001): the crates that do no I/O and must build for `wasm32-unknown-unknown`
declare `[package.metadata.hpr] wasm = true`. They are `hpr-core`, `hpr-atmos`, `hpr-motor`,
`hpr-design`, `hpr-aero`, `hpr-sim`, `hpr-analysis`, `hpr-flightdata`, `hpr-format`, `hpr-io`,
`hpr-forensics`, `hpr` (without `net`) and `hpr-wasm`. `cargo xtask wasm-check` enforces both the
build and the rule that they depend on no workspace crate outside the core; `clippy.toml` bans the
I/O, clock and thread APIs.

**Layering rules within the core** (ADR-046): a crate that has to be usable on its own names, in
its own manifest, the crates **it** must never reach, directly or through anything else:

```toml
[package.metadata.hpr]
forbids = ["fusionspace-hpr-sim"]
```

`cargo xtask wasm-check` walks the workspace graph (the same walk that enforces the pure core,
which is why the rule lives under that command) and fails with the path it found, so it catches a
forbidden crate arriving through an innocent-looking helper and not just a direct dependency.
Dev-dependencies are excluded, since they never reach a dependent. `hpr-flightdata` is the crate
this was written for.

Crate names on crates.io are **not** reserved yet. Publishing them is the maintainer's call.

## Recommended dependencies

Check each one on crates.io before adding it, and record any change in an ADR.

- **Math:** `glam` (f64 types) for state; `nalgebra` or `faer` only where real linear algebra is
  needed (estimation, optimization).
- **Integration:** in-house adaptive Dormand–Prince 5(4) with dense output and event
  root-finding, plus fixed-step RK4. Integration is core IP and needs event handling tuned for
  flight phases. `diffsol` or `ode_solvers` can serve as cross-checks in tests.
- **Serialization:** `serde`, `serde_json`, `toml`, `schemars` (JSON Schema), `quick-xml` or
  `roxmltree` (XML), `zip`, `csv`; Parquet is written in-house, with Apache's `parquet` crate as
  its test reader (ADR-080).
- **Errors, logging, CLI:** `thiserror`, `anyhow` (binaries only), `tracing`, `clap`.
- **Parallelism and bindings:** `rayon`; `pyo3` + `maturin` + `numpy`; `wasm-bindgen`;
  the C header by `cargo xtask bindings`, since `cbindgen` is MPL-2.0 (ADR-460); later `uniffi`
  for native mobile bindings.
- **Networking:** `ureq` 3 with `rustls` only, behind `hpr-net`'s `http` feature (ADR-118). GRIB2
  is decoded in-house in `hpr-io` (ADR-121): the `grib` crate decodes to `f32`.
- **Cache and platform:** plain files for the cache (ADR-117); platform paths written by hand,
  since `directories` pulls in MPL-2.0 (ADR-118).
- **Testing:** `proptest`, `insta`, `criterion`, `approx`, `cargo-nextest`, `cargo-deny`.
- **Optimization:** CMA-ES, NSGA-II and EGO in-house (ADR-138, 141, 142); `egobox` not used
  (ADR-142: a large linear-algebra tree for a few hundred lines).
- **Avoid:** `serde_yaml`/`serde_yml`, `hdf5` (abandoned; use `hdf5-metno` only if netCDF4 is
  truly needed), and GPL crates.

## Physics scope (target fidelity)

- **Dynamics:** 6-DOF rigid body with variable mass and inertia, including jet damping. Launch
  rail/tower phase with guide geometry and friction. Optional rotating Earth
  (Coriolis/centrifugal). WGS84 gravity (Somigliana) varying with altitude. A launch-site
  local-tangent-plane (ENU) frame with geodetic conversion.
- **Atmosphere:** USSA76 up to 86 km, ISA offsets, measured or forecast profiles (pressure,
  temperature, humidity, wind vs altitude), seeded turbulence (Dryden).
- **Aerodynamics:**
  - Barrowman component normal force and CP, with Mach corrections.
  - Body lift at angle of attack.
  - Fin–body interference.
  - Pitch, yaw and roll damping; roll forcing from fin cant.
  - Component drag buildup (skin friction with Reynolds number and roughness, nose and
    transition pressure drag, base drag power-on and power-off, fin profile, protuberances).
  - Transonic drag rise and supersonic wave drag.
  - Override tables (Cd/CNα/CP vs Mach and AoA) from RASAero exports, CFD or wind-tunnel data.
- **Motors:**
  - Thrust curve with interpolation.
  - Propellant mass tracking impulse fraction (the default) or a grain-geometry model.
  - CG and inertia evolution; nozzle exit area for power-on base drag.
  - Ejection delay; ambient-pressure correction as an option.
  - Clusters and staging/airstarts (COTS only).
- **Recovery:** drogue and main, streamers, deployment triggers (apogee, altitude, timer, motor
  delay, barometric), inflation dynamics, drift with the wind profile, tumble recovery, separate
  bodies after separation.
- **Outputs:** full time series; event log; static and dynamic stability margin; derived metrics;
  optimum delay; landing point; flutter margin (NACA TN 4197 family). Exports to CSV, JSON,
  Parquet, KML and GeoJSON.

## The new design format (brief for M3.3)

**Goals:**

- Open and language-neutral: a JSON Schema published with the spec.
- Lossless for everything `.ork` expresses; a superset where `.ork` is weak.
- Git-friendly: canonical key order, pretty-printed, stable UUIDv7 component ids.
- Versioned, with automatic migrations.
- Offline-complete: can embed thrust curves, part data and override tables.
- Records provenance: tool, version, source-file hash.
- Extensible through namespaced `extensions` (for example `x-openrocket`) that keep foreign data
  we don't model, so export back to the source format is lossless.

**Two forms:**

- A plain `.json` design.
- A zip container for design plus attachments: flight logs, results, images. Name both extensions
  in an ADR.

**Beyond `.ork`:**

- Explicit units (SI only, documented).
- Multiple configurations and a design-check history.
- References to catalog parts (manufacturer + part number) and motors (ThrustCurve id), with an
  embedded snapshot.
- Simulation cases with their environment and seeds, and optional attached flight data.
- Generated types for TypeScript and Python.

**Deliverables:** a spec in `docs/format/`, compared against `.ork`, `.rkt`, `.CDX1` and RocketPy
`.rpy`, including why we didn't simply adopt one of them.

## Interfaces for "plug it into anything"

| surface | contents |
|---|---|
| Rust | `hpr` facade (package `fusionspace-hpr`) with a stable builder API; traits for custom models; observers for streaming state |
| CLI | every command has `--json` output; stdin/stdout friendly; exit codes documented |
| Python | `from fusionspace import hpr`; RocketPy-flavored classes; numpy arrays; callbacks for custom models |
| C ABI | opaque handles, a JSON-in/JSON-out simulate call, and a streaming callback; for C/C++/C#/MATLAB/Julia/LabVIEW |
| WASM | an npm-style package for the future web UI and third-party pages |
| Files | the published JSON Schema for designs, simulation cases and results |

## The app's stack

Decided by [ADR-456](decisions/0456-the-app-is-a-web-ui-on-the-engine-in-a-tauri-shell.md), from a
trial of each option. The first window is built ([The app](app.md)).

- **One interface,** in TypeScript with React, and three.js on WebGL2 for 3D, with a flat side view
  and map for a machine whose 3D is missing or slow.
- **The desktop and the phones** wrap it in **Tauri 2**. The engine runs there as native code, and
  its results cross to the interface as raw bytes.
- **The web** gets the same interface as a static page that installs and works offline, on the
  engine as WebAssembly (`apps/engine-web`) in a worker.
- **The interface computes nothing.** Every number on a screen comes from the engine; the interface
  converts its units and rounds it.
- **`apps/` holds its own workspaces,** each with its own lock file, `deny.toml` and license
  (`FSL-1.1-ALv2`). No crate of the root workspace depends on it.
- **Its pieces** ([ADR-461](decisions/0461-m9-1-the-desktop-app-in-six-increments.md)):
  `apps/engine` answers the interface on `hpr::request` and does no I/O; `apps/desktop` is the Tauri
  shell, which reads the files and owns the menus; `apps/engine-web` is the same engine as
  WebAssembly; `apps/bindgen` writes that one's JavaScript; `apps/ui` is the interface, with one
  TypeScript contract that both engines meet.
- **The apogee's ranges are one piece of code** for `hpr sim` and the app, `hpr::ranges`, with the
  counts of logged flights behind them.
- **A phone's native shell owns the watch link,** through a Swift and a Kotlin plugin.

The 3D "ghost" replay consumes the M7.2 data product.

## The suite's planned crates (ADR-162; none exists yet)

The new product lines join this repository after release 1.0, one at a time, and share its formats
rather than converting between them. Names are provisional until each line starts.

| crate or directory | for | depends on | joins the rest through |
|---|---|---|---|
| `hpr-propulsion` | motor design: grain regression, burn rate, nozzle; later tanks, hybrids, liquids (M11.1 to M11.5) | core, motor | a designed motor is an `hpr-motor` curve and mass model; an hpr format motor document |
| `hpr-chute` | canopy design: gore geometry, drag and opening-load ranges, 1:1 patterns (M12.1, M12.2) | core | a canopy flies as `hpr-sim`'s parachute; an hpr format canopy document |
| `hpr-embedded` | `no_std`, no-heap estimator, atmosphere and deployment logic, shared by firmware and simulator (M13.3) | none (`libm` only) | the simulator runs it in the loop on simulated sensors |
| `hpr-telemetry` | the radio packet codec and ground-station decoding (M13.1, M13.2) | flightdata | packets decode to the canonical flight record (M7.1) |
| `firmware/` | tracker and flight-computer binaries (M13.2, M13.3, M13.5); its own workspace | embedded, telemetry | logs in the canonical flight record |
| `hardware/` | KiCad sources and printable CAD, ERC and DRC in CI (M13.4); license Neer's call | none | none |
| `apps/` | the web app, the desktop shell and the mobile apps (M9.x), its own workspaces and license (ADR-456); the rebuilt web tools as screens (M9.6) | the library crates on the desktop and phones, wasm on the web | the same library crates |

The repository stays one repository with several workspaces
([ADR-191, the 2026-10-06 ideas](decisions/0191-the-2026-10-06-ideas-web-tools-watches-repo-layout-hardware.md),
amending ADR-162's "one workspace"). A part moves to its own workspace or repository only when a
measured trigger in [the repo layout note](research/repo-layout.md) fires. Motor Finder's
scraper already lives in its own repository, as a hosted service hpr reads through `hpr-net`.

Before 1.0, `hpr-motor` may gain extension points for these, such as a motor's mass held in parts
at their own positions, but nothing that flies a hybrid or a liquid
([CONTRIBUTING.md's rule 6](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CONTRIBUTING.md#6-scope-until-10)).

## Testing layers

1. Unit and analytic tests.
2. Property tests.
3. Snapshot tests for I/O.
4. Component-level references (tables and worked examples from papers).
5. Code-to-code against RocketPy and OpenRocket, and against MAPLEAF on three subsonic flights
   straight up in calm air ([the decision that added MAPLEAF](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0378-mapleaf-as-a-second-open-oracle-flown-on-three-public-designs.md)).
6. Real flights.
7. Benchmarks and performance budgets.

`docs/VALIDATION.md` has the details. CI runs 1–4 plus the stored-reference comparisons for 5–6.
Regenerating the references (Python/Java) is a separate, manually triggered workflow.
