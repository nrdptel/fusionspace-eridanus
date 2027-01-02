# Third-party notices

FusionSpace HPR is licensed under either of MIT or Apache-2.0, at your option. This file records every
outside source the project uses, its license, and how it is used. Update it in the same PR that
adds a source.

**Usage modes:**

- **bundled:** copied into this repository or into built artifacts. Needs a compatible license and
  its notice reproduced below.
- **dependency:** a Rust crate from crates.io. `cargo deny check` enforces the license allow list
  in `deny.toml`; copyleft licenses are rejected.
- **fetched:** downloaded into the gitignored `refs/` by tooling (or, on CI's runners, into
  `target/`), and never committed.
- **run-only:** executed as an external oracle. Its source code is never read or ported.
- **ported:** code or methods ported from a permissively licensed source, with attribution here.

## Bundled

- **FusionSpace brand files** (`.github/brand/`): the README banners, the social preview and
  `project.json`, made by `tools/build/project.py` of
  [fusionspace-design](https://github.com/nrdptel/fusionspace-design) at `f45454f` (product system
  Rev A) for `FS-ACHERNAR · SW · TOOL 001`
  (`--star Achernar --tag SW --kind Tool --name "FusionSpace HPR" --desc "Open-source flight
  simulator for hobby and high-power rockets."`, the public name of ADR-199). They are the project owner's, Neer
  Patel's, under fusionspace-design's `LICENSE` and `TRADEMARKS.md`: all rights reserved, and
  **not** covered by this repository's MIT or Apache-2.0 license. A fork that isn't a FusionSpace project removes them
  (ADR-164).

- **The code of conduct** (`CODE_OF_CONDUCT.md`): the
  [Contributor Covenant 3.0](https://www.contributor-covenant.org/version/3/0/), stewarded by the Organization for
  Ethical Source, licensed CC BY-SA 4.0 (<https://creativecommons.org/licenses/by-sa/4.0/>). The file keeps that
  license, **not** this repository's MIT or Apache-2.0 license. Changed here: the ways to report were filled in, and
  the template's note above the remedies was taken out. The text was fetched 2026-12-26.

- **The FusionSpace copy icon** (`docs/images/copy.svg`, the documentation site's copy button):
  `product/icons/copy.svg` of [fusionspace-design](https://github.com/nrdptel/fusionspace-design)
  at `9e06699` (product system Rev E), its `currentColor` stroke set to `#0B0F1C` (Void, the system's darkest ink). Like the
  brand files above, it is the project owner's, Neer Patel's, under fusionspace-design's `LICENSE`:
  all rights reserved, and **not** covered by this repository's MIT or Apache-2.0 license. A fork
  that isn't a FusionSpace project removes it or draws its own (ADR-164).

- **The FusionSpace HPR link preview card** (`docs/images/og-image-dark.png`, the image every page
  of the documentation site names in its Open Graph tags, served at
  `https://hpr.fusionspace.co/images/og-image-dark.png`): `kit/projects/achernar/og-image-dark.png`
  of [fusionspace-design](https://github.com/nrdptel/fusionspace-design) at `9e06699` (product
  system Rev E; the same file at `075d567`), made by its `tools/build/project.py` for
  `FS-ACHERNAR · SW · TOOL 001` like the brand files above, unchanged, compared with that revision
  by `cargo xtask site` when `refs/fusionspace-design` is checked out. Like the brand files above,
  it is the project owner's, Neer Patel's, under fusionspace-design's `LICENSE` and
  `TRADEMARKS.md`: all rights reserved, and **not** covered by this repository's MIT or Apache-2.0
  license. A fork that isn't a FusionSpace project removes it (ADR-164): it replaces the file, the
  tags in `theme/head.hbs` and `CARD` in `xtask/src/site/theme.rs`.

- **The FusionSpace icons and favicon** (`theme/icons/*.svg`, drawn inline in the documentation
  site's menu bar, page arrows, search field, code buttons and status chips; `theme/favicon.svg` and
  `theme/favicon.png`, its favicon): `product/icons/` and `kit/web/favicon.svg` and
  `kit/web/favicon-32.png` of [fusionspace-design](https://github.com/nrdptel/fusionspace-design)
  at `9e06699` (product system Rev E), unchanged, compared with that revision by `cargo xtask site`
  when `refs/fusionspace-design` is checked out (ADR-228). Like the brand files above, they are the
  project owner's, Neer Patel's, under fusionspace-design's `LICENSE`: all rights reserved, and
  **not** covered by this repository's MIT or Apache-2.0 license. A fork that isn't a FusionSpace
  project removes them or draws its own (ADR-164): it replaces the files and their entries in
  `COPIED` (`xtask/src/site/theme.rs`) and `ICONS` (`xtask/src/site/chrome.rs`).

- **The app's FusionSpace icons** (`apps/ui/src/icons/*.svg` except `tube.svg`, which this project
  drew; built into the app's page): `product/icons/` of
  [fusionspace-design](https://github.com/nrdptel/fusionspace-design) at `9e06699` (product system
  Rev E), unchanged. A test in `apps/ui/tests/unit/scripts.test.ts` compares them with that revision
  when `refs/fusionspace-design` is checked out. They are the project owner's, Neer Patel's, under
  fusionspace-design's `LICENSE`: all rights reserved, and **not** covered by the app's license. A
  fork that isn't a FusionSpace project draws its own (ADR-164).

- **The app's FusionSpace tokens** (`apps/ui/src/tokens.css`, built into the app's page):
  `product/tokens/fusionspace-ui.css` at `9e06699`, unchanged, held by the same test. Copyright 2026
  Neer Patel, Apache-2.0.

- **The FusionSpace lockup and mark** (`theme/logo/fusion-space-horizontal-void.svg` and
  `theme/logo/fusion-space-mark-void.svg`, whose paths the documentation site draws inline, in the
  text's color, in every page's header, in the footer line of every page but the print page, and in the print page's title block): `kit/logo/svg/` of
  [fusionspace-design](https://github.com/nrdptel/fusionspace-design) at `9e06699`, unchanged,
  compared with that revision by `cargo xtask site` when `refs/fusionspace-design` is checked out
  (ADR-229). They are the FusionSpace trademarks, the project owner's, Neer Patel's, under
  fusionspace-design's `LICENSE` and `TRADEMARKS.md`: all rights reserved, and **not** covered by
  this repository's MIT or Apache-2.0 license. A fork that isn't a FusionSpace project removes
  them (ADR-164): it replaces the files, their entries in `COPIED` (`xtask/src/site/theme.rs`)
  and the header code in `xtask/src/site/frame.rs`.

- **The FusionSpace mdBook theme** (`theme/fusionspace-mdbook.css`, served by the documentation
  site): `product/web/mdbook/fusionspace-mdbook.css` of
  [fusionspace-design](https://github.com/nrdptel/fusionspace-design) at `9e06699` (product system
  Rev E), unchanged, with its `SPDX-License-Identifier: Apache-2.0` line. Copyright 2026 Neer
  Patel, Apache-2.0 alone inside this MIT-or-Apache-2.0 project; the license grants no rights to
  the FusionSpace name or logo. `cargo xtask site` compares it with the pinned revision when
  `refs/fusionspace-design` is checked out (ADR-164).

- **The FusionSpace page check** (`xtask/src/site/fusionspace-check.js`, which the documentation
  site's page check runs, not shipped): `product/web/check/fusionspace-check.js` of
  [fusionspace-design](https://github.com/nrdptel/fusionspace-design) at `9e06699` (product system
  Rev E), unchanged, with its `SPDX-License-Identifier: Apache-2.0` line: the numbers the system's
  web rules set (the type scale, the reading scale, the widths) and the code that measures
  them. Copyright 2026 Neer Patel, Apache-2.0 alone inside this MIT-or-Apache-2.0
  project. `cargo xtask site` compares it with the pinned revision when `refs/fusionspace-design`
  is checked out (ADR-250).

- **The FusionSpace terminal styles** (`crates/hpr-cli/src/fs_style.rs`, compiled into `hpr`):
  `product/cli/fs_style.rs` of [fusionspace-design](https://github.com/nrdptel/fusionspace-design)
  at `9e06699` (product system Rev E), unchanged, with its `SPDX-License-Identifier: Apache-2.0`
  line. Copyright 2026 Neer Patel, Apache-2.0 alone inside this MIT-or-Apache-2.0 project; the
  license grants no rights to the FusionSpace name or logo. A test in `crates/hpr-cli/tests/style.rs`
  compares it with the pinned revision when `refs/fusionspace-design` is checked out (ADR-174).

- **Archivo and Cascadia Mono** (`theme/fonts/*.woff2`, served by the documentation site and built
  into the app's page): the
  product system's WOFF2 subsets, Archivo's wide semibold cut among them, from `product/web/fonts/` at `9e06699`, unchanged, under the SIL
  Open Font License 1.1, whose texts sit beside them (`OFL-Archivo.txt`: The Archivo Project
  Authors; `OFL-CascadiaMono.txt`: Microsoft Corporation, Reserved Font Name Cascadia Code). The
  `@font-face` rules in `theme/fonts/fonts.css` are the product system's `product/web/fonts.css`
  at `9e06699` (Apache-2.0), each address without its `fonts/` folder, as mdBook serves the file
  beside the fonts.

- **New Computer Modern Math, subset** (`theme/fonts/NewCMMathSubset-Book.woff2`, served by the
  documentation site to draw its equations): the product system's WOFF2 subset from
  `product/web/fonts/` at `9e06699`, unchanged, of New Computer Modern Math Book 8.1.1 by Antonis
  Tsolomitis (CTAN `fonts/newcomputermodern`). It is under the GUST Font License, which is the
  LaTeX Project Public License 1.3c; both texts sit beside it (`GUST-FONT-LICENSE-NewCMMath.txt`,
  `LPPL-1.3c.txt`). The subset keeps fewer characters and maps each prime to its script-size
  glyph, outlines unchanged, and is renamed *NewCM Math Subset*, as the license asks of a changed
  font; the font's own name table says what changed and where the original is.

- **ThrustCurve.org's solid motor catalog** (committed under `crates/hpr-motor/data/thrustcurve/`,
  the index and the curve files it indexes compiled into `hpr-motor`), as [ADR-288](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md)
  takes it in, from a snapshot of ThrustCurve.org's API taken 2026-10-28 by
  `validation/oracles/thrustcurve/snapshot.py`
  ([ADR-301](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0301-the-whole-catalog-in-two-increments.md)):
  - `records.json`: every single-use and reload motor's API record, 1,004, copied unchanged.
    ThrustCurve.org grants no license for them and reserves copyright; the project uses them as
    published facts, with this credit
    ([ADR-287](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0287-thrustcurve-orgs-motor-records-used-as-published-facts.md)).
  - `files.json`: every data file the download answers list for those motors, 1,706, each entry
    copied unchanged but for the file's bytes, with its license label.
  - `curves/`: each file's bytes, unchanged: 589 that ThrustCurve.org marks public domain
    (`PD`), 33 marked free to use (`free`) and 1,084 with no license. A file marked `other`
    (restricted by its uploader) is never bundled; this snapshot has none. The bundle uses each
    file's measured points as facts, as ADR-287 uses the records; each file's label is kept beside
    it, so a file can be found and taken out if its uploader asks (ADR-288 §2, the project's own
    reading, not legal advice).
    `validation/fixtures/ork/guides/two-stage.hpr`, an invented design for the docs, embeds two
    of these curves as a design file carries its motors': the H170M's and the 141G78-15A's.
  - `catalog.json`: the index `cargo xtask motor-catalog` writes from those. Each motor's names
    and stated figures are its record's; its size, masses, delays, impulse class, total impulse,
    average and peak thrust and burn time are its default file's own, worked out from its header
    and curve (issue #295); each file's 1% check against its record is stored with it
    ([ADR-298](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0298-every-solid-motor-in-four-increments.md)).
    The index holds nothing by hand: each file's URLs and download date come from the file list
    and the snapshot, and its SHA-256 is computed.

  Data courtesy of ThrustCurve.org, https://www.thrustcurve.org/.

- **World Magnetic Model WMM2025** (`crates/hpr-core/data/wmm2025/`, its coefficients compiled
  into `hpr-core` as `hpr_core::magnetic::WMM2025`): `WMM2025.COF` and `WMM2025_TestValues.txt`
  from NCEI's `WMM2025COF.zip` (2024-12-17), and the report's Table 6 test values
  `WMM2025_TEST_VALUES.txt`, all unchanged. The World Magnetic Model is produced by the U.S.
  National Oceanic and Atmospheric Administration's National Centers for Environmental Information
  (NOAA NCEI) and the British Geological Survey for the U.S. National Geospatial-Intelligence
  Agency and the U.K. Defence Geographic Centre. NCEI states that the WMM is in the public domain
  and not licensed or under copyright, and may be used freely by the public. As 17 U.S.C. § 403
  requires, this notice identifies that U.S. Government material, which is not subject to
  copyright protection. <https://www.ncei.noaa.gov/products/world-magnetic-model>

- **OpenRocket's parts catalogue** (`crates/hpr-io/data/openrocket-database/`, compiled into
  `hpr-io` as `hpr_io::orc::BUNDLED_FILES`): the 16 `.orc` files of the `openrocket-database`
  project (<https://github.com/openrocket/openrocket-database>) at commit `1512874a` (2025-07-27),
  unchanged, with the project's `LICENSE` beside them. Licensed under the Apache License 2.0; the
  project has no `NOTICE` file. Because they ship inside it, `fusionspace-hpr-io` and the Python
  package declare `(MIT OR Apache-2.0) AND Apache-2.0`. Created by Dave Cook and maintained by the OpenRocket team. Their
  part data is the makers'; the project's README warns that it may be wrong and that real parts
  should be weighed. OpenRocket 24.12's reading of every part (and of each file with its stated
  masses removed), and of 37 probe files written by `validation/oracles/openrocket/orc_presets.py`,
  is recorded in `crates/hpr-io/tests/fixtures/orc/openrocket-presets.json` (M5.5a, ADR-132).
  The mass and centre of mass OpenRocket 24.12 gives each part, and 6 probe parts, applied to a
  new component, with the dimensions it chose for what the file leaves unsaid, are recorded by
  `validation/oracles/openrocket/orc_built.py` in `crates/hpr/tests/fixtures/orc/openrocket-built.json`
  (M5.5b, ADR-133).

- **RocketPy example rocket inputs** (MIT, RocketPy v1.13.0): the masses, inertias, positions,
  motor dimensions and aerodynamic-surface dimensions of twelve example rockets (thirteen cases,
  with Calisto at two motor positions), taken from RocketPy's notebooks and test code (never from its
  data files). Cavour, Genesis, Lince, Astra, Andromeda and Erebus 11 have no motor dry mass; their
  designs give it 1e-15 kg, since HPR Sim needs a positive one. The inputs are recorded
  in `validation/fixtures/design/rocketpy-rocket-mass.json` with RocketPy's outputs (and, for
  Calisto, Bella Lui, NDRT 2020, Valetudo, Juno III and Prometheus, the rail length, inclination and
  heading in
  `validation/fixtures/flight/rocketpy-whole-flight.json`, whose drag is declared by the generator
  rather than taken from RocketPy's exports), and turned into
  `validation/designs/rocketpy-*.json` by `cargo xtask designs`. RocketPy's motor thrust files carry
  their own terms and are **not** committed; the fixture pairs each example with a bundled
  public-domain curve instead (ADR-007). RocketPy's license, quoted under Ported, applies.
  `validation/benchmark/designs/*.ork` (ADR-471) are ten of those designs' airframes, written as
  OpenRocket files with no motor. `validation/benchmark/cases.json` links RocketPy's thrust files
  and flight logs at a pinned commit, with each one's SHA-256, and commits none of them.
- **Whole flights on RocketPy's own drag** (ADR-023): `flight.py --own-drag` flies the Calisto,
  Valetudo and Juno III curves from the `refs/rocketpy` checkout and commits only the flights'
  results, each curve's path and sha256, to
  `validation/fixtures/flight/rocketpy-whole-flight-own-drag.json`; the curves are **not**
  committed. Prometheus 2022's drag function is ported under Ported, below.
- **RocketPy's tip-off phase** (MIT; ADR-357): `validation/oracles/rocketpy/tip_off.py` flies
  RocketPy's development branch at the merge of its pull request #1217
  (`65b9838f23f62ce6155ac712798ccab01c45ea47`, pinned as `rocketpy-tip-off` in
  `validation/refs.lock.toml` and fetched under the gitignored `refs/`), from the committed
  example inputs above. Only the flights' results are committed, in
  `validation/reports/tip-off.json`, with what each flight carried: its parachutes, dry mass,
  reference radius, motor figures and RocketPy's normal-force slope and center of pressure
  against Mach number (ADR-358). The oracle copies no RocketPy code; the phase's form is ported
  into `hpr_sim::rail` (see Ported). Each example's rail and site
  are RocketPy's own, from its notebooks and test code, as `flight.py` and `tip_off.py` cite
  them.
- **Comparisons with RocketPy's drag curves** (ADR-009): `cargo xtask aero` reads the Calisto,
  Juno III, Cavour and Valetudo curves from the `refs/rocketpy` checkout and commits only derived
  numbers to `validation/fixtures/aero/rocketpy-drag-curves.json` (each curve's value at Mach 0.3,
  HPR Sim's drag coefficients, the relative errors and each file's sha256; from Mach 0.1 to 2.0, HPR Sim's
  values and the errors, which together give each curve's value back at the sampled Mach numbers,
  147 in all, ADR-029). The curve files themselves carry
  their own terms and are **not** committed. The designs' drag inputs cite RASAero II's Users
  Manual (2019, p. 53) for its default surface finish, and `hpr_aero`'s reader of RASAero II's
  export cites it for the export's units and datum (pp. 13, 72, 76, 114); Projeto Jupiter's
  rocket page (projetojupiter.com/foguetes) gives Juno III's fin profile. Neither is
  redistributed.
- **GeoJSON schema** (MIT, `geojson/schema` at commit 268ba0af, Copyright (c) 2018 Tim Schaub):
  `FeatureCollection.json` as published at https://geojson.org/schema/FeatureCollection.json,
  unchanged, in `crates/hpr-sim/tests/data/geojson-feature-collection.schema.json`. Tests only:
  exported GeoJSON is checked against it (ADR-079). Its license:

  > MIT License. Copyright (c) 2018 Tim Schaub. Permission is hereby granted, free of charge, to
  > any person obtaining a copy of this software and associated documentation files (the
  > "Software"), to deal in the Software without restriction, including without limitation the
  > rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the
  > Software, and to permit persons to whom the Software is furnished to do so, subject to the
  > following conditions: The above copyright notice and this permission notice shall be included
  > in all copies or substantial portions of the Software. THE SOFTWARE IS PROVIDED "AS IS",
  > WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
  > MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
  > AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN
  > ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE
  > OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

- **ERA5 weather extracts** (Copernicus Climate Change Service, via RocketPy v1.13.0's
  `data/weather/`): `validation/fixtures/weather/era5/bella-lui.nc` and `ndrt-2020.nc` are 4 × 4-point cuts (every time and
  level) of RocketPy's Bella Lui and NDRT 2020 ERA5 files, made by
  `validation/oracles/netcdf/era5.py`, which also records RocketPy's reading of the full files
  in `validation/fixtures/weather/era5-rocketpy.json`. The dataset is Hersbach, H. et al. (2023):
  ERA5 hourly data on pressure levels from 1940 to present, Copernicus Climate Change Service
  (C3S) Climate Data Store (CDS), DOI 10.24381/cds.bd0915c6, licensed CC BY 4.0
  (<https://creativecommons.org/licenses/by/4.0/>; the Data Store's record is pinned as
  `copernicus-era5-pressure-levels`). The extracts are cut from it (modified): each says so in its
  `comment` attribute, "Contains modified Copernicus Climate Change Service information 2020",
  and so does this notice. Neither the European Commission nor ECMWF is responsible for any use
  that may be made of the Copernicus information or data it contains. The full files stay in
  `refs/`. The example `crates/hpr/examples/era5_weather.rs` reads the Bella Lui extract.
  `validation/fixtures/weather/era5/descent-wind-*.nc` are cuts of the same dataset downloaded
  from the Climate Data Store for the descent-wind report's team logs (issues #1605 and #1613:
  Itzamna's and Testbed 2's), made by `validation/oracles/netcdf/descent_wind_era5.py`, which
  records the request, both files' SHA-256 and ERA5's pressure at the pad on the log's day and on
  each other day its date could be, with those downloads' SHA-256, in
  `validation/fixtures/weather/descent-wind-era5.json`. Each says in its `comment`
  attribute "Contains modified Copernicus Climate Change Service information 2026"; the
  downloads stay in `refs/`.
  RocketPy's EuRoC 2022 file, which three predicted flights fly in (M2.3d3, the EuRoC 2022
  predictions), is converted from
  netCDF-4 by `validation/oracles/netcdf/euroc_2022.py` into `refs/` and is **not** committed.
  `validation/fixtures/weather/euroc-2022-conversion.json` holds both files' SHA-256 and RocketPy's
  reading of the file at each flight's site and hour: 37 levels of pressure, height, temperature
  and wind, values of the same dataset under the same license as RocketPy reads them at the site
  (bilinear in latitude and longitude, the geopotential turned into a height: modified). The
  record says so in its `notice`: "Contains modified Copernicus Climate Change
  Service information 2022".
  The open benchmark's weather tables (`validation/benchmark/weather/*.csv`, ADR-471) are the air
  and wind at each of ten flights' sites, at the time its example flies it (for Prometheus, a year
  after the flight), read from RocketPy's ERA5 files (the EuRoC 2022 one converted, as above) and
  rounded: modified. Each table opens with the credit and the license, and
  `validation/benchmark/cases.json` repeats them.
  The real-flight and flight-residual reports (`validation/reports/real-flights.md` and
  `validation/reports/flight-residuals.md`) publish results computed in that weather, a product
  derived from the dataset: the real-flights report in RocketPy's full ERA5 files (its seven
  flights compared first) and the EuRoC 2022 file (three predicted flights), the flight-residuals
  report in the full files (the same seven), and the descent-wind report
  (`validation/reports/descent-wind.md`) in the full files of Juno III, Genesis, Camões and
  Halcyon and the cuts for Itzamna and Testbed 2, its compared flights. The ghost-file report
  (`validation/reports/ghost-files.md`) publishes the tops of the flight-residuals report's seven
  simulated flights, flown in the same full files.
  Each report ends with the attribution under *Sources*: "generated using Copernicus Climate
  Change Service information 2026, and contains modified Copernicus Climate Change Service
  information 2026", the statement that neither the European Commission nor ECMWF is responsible,
  and the dataset's citation and license as above (`ERA5_CREDIT` in
  `crates/hpr-validate/src/real_flight.rs`).
- **Open-Meteo weather answers** (<https://open-meteo.com>):
  `crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json` and `open-meteo-forecast.json`
  are two answers recorded unchanged on 2026-09-30 from Open-Meteo's historical-forecast and
  forecast APIs, for 32.99° N, 106.97° W and two hours each; the example
  `crates/hpr/examples/open_meteo_weather.rs` reads the first.
  `open-meteo-historical-prometheus.json` was recorded unchanged on 2026-11-25 (UTC) from the
  historical-forecast API for 32.9395° N, 106.91145° W, 2022-06-24 15:00 to 16:00 UTC, the site
  and hour of a public flight's log, for `hpr compare --launch-time log`'s test. Weather data by
  Open-Meteo.com, licensed CC BY 4.0
  (<https://creativecommons.org/licenses/by/4.0/>). `hpr_net::open_meteo` also fetches such
  answers at run time, when a program asks, and caches them on the user's disk; each answer
  carries this credit for the program to show.
- **Open-Meteo elevation answers** (<https://open-meteo.com/en/docs/elevation-api>):
  `crates/hpr-net/tests/fixtures/replay/open-meteo-elevation.json` and
  `open-meteo-elevation-three.json` are two answers recorded unchanged on 2026-10-01 (UTC) from
  Open-Meteo's elevation API: four heights in all, for 32.99° N, 106.97° W; 31.5° N, 35.5° E; and
  0°, 30° W. The example `crates/hpr/examples/site_elevation.rs` reads the second. Open-Meteo
  offers its API data under CC BY 4.0 (<https://creativecommons.org/licenses/by/4.0/>). The heights
  are its reading of the Copernicus DEM GLO-90, whose licence is free and asks for this credit:
  © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by
  the European Union and ESA; all rights reserved. Open-Meteo asks for a credit to Copernicus and
  to itself. `hpr_net::elevation` also fetches such answers at run time, when a program asks, and
  caches them on the user's disk; each answer carries the credit for the program to show.
- **motor.fusionspace.co answers** (<https://motor.fusionspace.co/api>):
  `crates/hpr-net/tests/fixtures/replay/motor-finder-meta.json`, `motor-finder-motors.json`,
  `motor-finder-in-stock.json`, `motor-finder-vendors.json` and the four `motor-finder-<maker>-<motor>.json`
  files are eight answers recorded unchanged from one build of the site's public API, 2026-10-01
  07:07:29 UTC (one file renamed: the site's `F27R~L.json` is stored as `F27R_L`). Motor stock
  data from motor.fusionspace.co, licensed under Creative Commons Attribution 4.0 International
  (CC BY 4.0, <https://creativecommons.org/licenses/by/4.0/>); the site's API page
  (<https://motor.fusionspace.co/api>, "Data licence", checked 2026-10-03 and 2026-11-03) licenses its responses,
  and the compilation of motor, listing, stock and price data in them, under CC BY 4.0, asks for
  the credit "Motor stock data from motor.fusionspace.co", and permits storing recorded responses
  as software test fixtures. The recordings (2026-09-17 under `refs/`, 2026-10-01 here) predate
  that licence statement; the site's owner licenses them under CC BY 4.0 too (live page, fetched
  2026-10-03). The files are unchanged but for the one rename. The site is the
  project owner's; the data is gathered from public vendor listings and ThrustCurve.org and
  provided as is, with no warranty. The motor figures in it are ThrustCurve.org's published
  values (credit above, under the bundled curves)
  ([ADR-129](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0129-m5-4-split-and-m5-4a-the-motor-finders-api.md)).
  The example `crates/hpr/examples/motor_stock.rs` reads the build and in-stock files.
  From 2026-11-01 to 2026-11-03 the live API's data was under narrower terms. The site withdrew
  them on 2026-11-03, and the API's data, including what was published in those days, is under
  CC BY 4.0 again
  ([ADR-315's amendment of 2026-11-03](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0315-the-2026-11-01-licensing-layers.md)).
  `hpr_net::motor_finder` also fetches such answers at run time, when a program asks, and caches
  them on the user's disk; each answer carries the credit for the program to show.
- **OpenRocket's curves by ThrustCurve file** (`crates/hpr-motor/data/openrocket-curves.json`,
  2026-12-16): for each solid motor of OpenRocket 24.12's motor database, the digest a `.ork`
  records for it, its maker and designation, the id of the bundled ThrustCurve.org data file whose
  curve matches OpenRocket's, and the largest differences in thrust and mass, as fractions; or why
  no file matches. It holds no curve, record or file text from either source, only ids and figures worked
  out by comparing them (`cargo xtask ork-curves`,
  [ADR-161](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0161-openrocket-curves-by-digest.md),
  [ADR-434](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0434-m10-2b17-in-three-and-the-motors-a-file-names.md)).
- **ThrustCurve.org API answers** (<https://www.thrustcurve.org/info/api.html>):
  `crates/hpr-net/tests/fixtures/replay/thrustcurve-download-J450DM.json` and
  `thrustcurve-download-F27R_L-rocksim.json` are two download answers recorded unchanged on
  2026-10-01 08:22 UTC, each holding one data file that ThrustCurve.org marks public domain
  (license `PD`). Data courtesy of ThrustCurve.org, https://www.thrustcurve.org/
  ([ADR-130](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0130-m5-4b-thrustcurve-searches-and-curves-through.md)).
  `thrustcurve-search-aerotech.json`, `thrustcurve-search-cesaroni.json` and
  `thrustcurve-search-loki.json` are ThrustCurve.org's answers to its search for each maker,
  recorded unchanged on 2026-10-29 08:16:44 UTC (307, 296 and 60 records). Each solid motor's
  record in them is the record of the 2026-10-28 snapshot in `crates/hpr-motor/data/thrustcurve/`.
  `thrustcurve-search-all.json` (ThrustCurve.org's whole catalog, 1,156 records),
  `thrustcurve-search-ROS-40-5.json`, `thrustcurve-search-zeveta-ROS-40-5.json`,
  `thrustcurve-search-aerotech-H128W.json` and the four `thrustcurve-download-ROS-40-5*.json` and
  `thrustcurve-download-H128W*.json` answers were recorded unchanged on 2026-10-29 at 12:47 UTC
  for the tests of `hpr motors update`, which fetches motors newer than the bundle (M5.7d). Three of the downloads hold one data file each, two
  that ThrustCurve.org marks public domain and one with no license stated, each also in the
  2026-10-28 snapshot; the fourth holds none.
  ThrustCurve.org's site states no license for its motor records ("All rights under copyright
  reserved"); the project uses them as published facts, with the credit "Motor data and
  thrust curves courtesy of ThrustCurve.org"
  ([ADR-287](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0287-thrustcurve-orgs-motor-records-used-as-published-facts.md),
  [ADR-305](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0305-the-2026-10-28-licensing-calls.md)).
  Searches of the same makers recorded on 2026-10-01 were replaced on 2026-10-03 by stand-ins
  ([ADR-145](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0145-recorded-answers-and-their-licences-stand-in.md)).
  `thrustcurve-standin-*.json` (2026-10-04, M4.5b) are not ThrustCurve.org's answers but invented
  test shapes in its API's form, for cases the real records don't hold: searches holding invented
  motors (designations ending `-INVENTED`, `-OTHER` or `-HYBRID`, some under invented makers) and
  one record naming AeroTech's F27R/L by its maker, designation, common name, class and type with
  the F27R/L download's id; an empty search; a download of four invented curve files for the
  invented Z10-INVENTED, with a RockSim download of two invented files for it (M4.5g2), one under
  the id of the Estes A8 file HPR Sim's table of OpenRocket's curves names; and an
  empty download answer, in place of F27R/L's RASP files so the RockSim answer above is read
  ([ADR-154](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0154-motors-fetched-from-thrustcurve-by-name.md)).
  The example `crates/hpr/examples/motor_stock.rs` reads the searches and the J450DM answer.
  `hpr_net::thrustcurve` also fetches such answers at run time, when a program asks, and caches
  them on the user's disk; each answer carries the credit for the program to show.
- **IGRA 2.2 soundings** (NOAA NCEI's Integrated Global Radiosonde Archive,
  <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>): the period-of-record
  files of nine US stations (USM00072364, 72365, 72265, 72489, 72469, 72274, 72388, 72451 and
  72572, dated 2026-11-04) were read for the day's-air study
  ([known-air-height-error](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/known-air-height-error.md)).
  Cited as NCEI asks: Durre, I., X. Yin, R. S. Vose, S. Applequist, J. Arnfield, B. Korzeniewski
  and B. Hundermark (2016), *Integrated Global Radiosonde Archive (IGRA), Version 2*, NOAA National
  Centers for Environmental Information, doi:10.7289/V5X63K0Q
  (<https://doi.org/10.7289/V5X63K0Q>); the subset used is those nine stations' soundings, 1995 to
  2026, accessed 2026-11-05. NCEI's metadata record for the archive (gov.noaa.ncdc:C00975,
  <https://www.ncei.noaa.gov/metadata/geoportal/rest/metadata/item/gov.noaa.ncdc:C00975/xml>,
  read 2026-12-09) names no license. It asks for that citation and disclaims liability for the data's
  distribution and for its use. The soundings are observations by the U.S. National Weather
  Service, a work of the United States government. The files stay cached under
  the gitignored `refs/`; only statistics derived from them are committed: the error percentiles
  in `crates/hpr-forensics/src/synthetic/intervals.rs` (`LAPSE_ERROR_PERCENT`) and the research
  notes' tables
  ([ADR-409](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md)).
- **University of Wyoming soundings** (<https://weather.uwyo.edu/upperair/sounding.shtml>):
  `crates/hpr-net/tests/fixtures/replay/wyoming-72364-fm35.csv`, `wyoming-72364-bufr.csv` and
  `wyoming-72572-fm35.csv` are three answers recorded unchanged on 2026-09-30 from the University
  of Wyoming's radiosonde archive: the Santa Teresa, New Mexico, sounding of 21 June 2025, 12 UTC,
  as the coded message and as the BUFR file, and the Salt Lake City, Utah, sounding of 15 January
  2025, 12 UTC. The archive states no terms of use (checked 2026-09-30). The soundings are
  observations by the U.S. National Weather Service, a work of the United States government,
  which is not subject to copyright in the United States (17 U.S.C. § 105), and weather services
  exchange them freely under WMO Resolution 40; Unidata's `siphon` (BSD-3-Clause) likewise
  commits recorded answers from this archive as test fixtures. Only soundings from U.S. stations
  are committed
  ([ADR-120](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0120-university-of-wyoming-soundings.md)). The example `crates/hpr/examples/wyoming_sounding.rs` reads the Santa Teresa pair.
  `hpr_net::wyoming` also fetches soundings at run time, when a program asks, and caches them on
  the user's disk; each carries a credit to the archive for the program to show.
- **NOAA GFS and RAP forecast cuts** (<https://nomads.ncep.noaa.gov>):
  `crates/hpr-net/tests/fixtures/replay/nomads-gfs.grib2` and `nomads-rap.grib2` are two GRIB2
  answers recorded unchanged on 2026-09-30 from NOMADS' grib filter around 32.99° N, 106.97° W:
  the GFS 0.25° run of 2026-09-30 00 UTC at hour 18 and the RAP 13 km run of 12 UTC at hour 6.
  They are output of NOAA's National Centers for Environmental Prediction, a work of the United
  States government, not subject to copyright in the United States (17 U.S.C. § 105).
  `crates/hpr-net/tests/fixtures/nomads-eccodes.json` is what ECMWF's ecCodes 2.49.0
  (Apache-2.0, <https://github.com/ecmwf/eccodes>) decodes from them, written by
  `validation/oracles/grib2/eccodes_dump.py`; ecCodes is run as an outside decoder and none of its
  code is used or ported
  ([ADR-121](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0121-gfs-and-rap-from-nomads-grib-filter-read-by-an.md)).
  `crates/hpr-net/tests/fixtures/nomads-gfs-complex.grib2` is the GFS cut as ecCodes packs it
  again (`validation/oracles/grib2/repack.py`), ecCodes run as an outside encoder.
  `hpr_net::nomads` also fetches such cuts at run time, when a program asks, and caches them on
  the user's disk; each carries a credit to NOAA/NCEP for the program to show.
- **NOAA GFS whole-file messages** (<https://registry.opendata.aws/noaa-gfs-bdp-pds/>):
  `crates/hpr-io/tests/fixtures/gfs-messages.grib2` is eight messages cut unchanged from
  `gfs.t00z.pgrb2.0p25.f018` of 2026-09-30, fetched from NOAA's open data bucket on AWS. NCEP's
  output is a work of the United States government, not subject to copyright in the United
  States (17 U.S.C. § 105). `gfs-messages-eccodes.json` beside it is ecCodes 2.49.0's reading of
  them, written by `validation/oracles/grib2/whole_file.py`
  ([ADR-123](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0123-complex-packing-and-a-whole-gfs-file.md)).
- **NOAA RAP messages in JPEG 2000** (<https://nomads.ncep.noaa.gov>):
  `crates/hpr-io/tests/fixtures/rap-jpeg2000.grib2` is four messages cut unchanged, by byte
  range, from `rap.t00z.awp200f00.grib2` and `rap.t00z.awp130pgrbf00.grib2` of 2026-09-30, a
  work of the United States government (17 U.S.C. § 105). `rap-jpeg2000-eccodes.json` beside it
  is ecCodes 2.49.0's reading of them, written by `validation/oracles/grib2/whole_file.py cut-rap`
  ([ADR-124](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0124-jpeg-2000-packing-through-hayro-jpeg2000.md)).
- **netCDF test files** (`validation/fixtures/weather/netcdf/*.nc`): written by
  `validation/oracles/netcdf/write_cases.py` with the Unidata netCDF C library, holding values
  invented for the tests (one variable borrows the packing scale and offset of an extract).
- **Karney's test set for geodesics** (`crates/hpr-core/tests/fixtures/geodtest-*.dat`): lines
  of C. F. F. Karney, *Test set for geodesics*, `GeodTest.dat` (doi:10.5281/zenodo.32156), each
  under a three-line header naming the source: every 500th line, 1,000 of its 500,000 WGS 84
  geodesics, unchanged; and its 21 mirror lines, each unchanged after its line number. Karney dedicates the set to the public domain under CC0 1.0
  (<https://creativecommons.org/publicdomain/zero/1.0/>); the whole file stays in `refs/`.
- **An excerpt of Hyperion-II's Blue Raven log**
  (`crates/hpr-flightdata/tests/samples/blueraven-low-rate-hyperion-main.csv`): the header and
  the 101 rows from 47.40 to 49.40 s of `flight-data/2025-08-21_primary_blueraven_lr.csv` in
  [`werocketry/Hyperion-II`](https://github.com/werocketry/Hyperion-II) at `efda132f`, unchanged,
  around the main charge, for the smoother's charge-window test
  ([#1933](https://github.com/nrdptel/fusionspace-eridanus/issues/1933)), under the repository's
  MIT License (<https://github.com/werocketry/Hyperion-II/blob/efda132f/LICENSE>):

  > MIT License
  >
  > Copyright (c) 2024 Western Engineering Rocketry Team
  >
  > Permission is hereby granted, free of charge, to any person obtaining a copy of this
  > software and associated documentation files (the "Software"), to deal in the Software
  > without restriction, including without limitation the rights to use, copy, modify, merge,
  > publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons
  > to whom the Software is furnished to do so, subject to the following conditions:
  >
  > The above copyright notice and this permission notice shall be included in all copies or
  > substantial portions of the Software.
  >
  > THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
  > INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
  > PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE
  > FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
  > OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
  > DEALINGS IN THE SOFTWARE.

- **USGS terrain cut into GeoTIFF fixtures** (`crates/hpr-io/tests/fixtures/geotiff/usgs-*.tif`):
  70 by 50 pixels around Spaceport America from the USGS 3D Elevation Program's 1-arc-second tile
  `USGS_1_n33w107.tif`, written in seven encodings (and some pixels blanked as nodata) by
  `validation/oracles/geotiff/dem.py cut` with rasterio. USGS data is a work of the United States
  government, in the public domain (17 U.S.C. § 105); the USGS asks to be credited as its
  source. `utm13n-refused.tif` and `zstd-refused.tif` beside them hold invented values. `rasterio.json` is rasterio
  1.5.2's (GDAL 3.12.2's) reading of them and of the whole tile, written by `dem.py read`; rasterio
  is run as an outside reader and none of its code is ported.

## Ported

- **CPython** (PSF License 2.0), `Lib/statistics.py`'s `_normal_dist_inv_cdf`: only the 45
  coefficients of M. J. Wichura's AS 241 (1988), constants the paper publishes, were transcribed
  from CPython's listing into `hpr_analysis::statistics::normal_quantile` and checked against
  the paper's hash sums. No code was taken; the code around them is written from the paper's algorithm.
- **RocketPy** (MIT), `rocketpy/motors/solid_motor.py` at v1.13.0: the BATES grain regression
  geometry and the grain-stack inertia, re-derived in closed form in `hpr_motor::grains`, and the
  constant-exhaust-velocity consumption in `hpr_motor::motor`. Its technical documentation
  `docs/technical/equations_of_motion.rst` and `equations_of_motion_v1.rst` at v1.13.0: the
  variable-mass rigid-body equations of motion in `hpr_sim::dynamics`. And
  `rocketpy/simulation/flight.py:2710-2790` at v1.13.0: the point-mass descent under a parachute's
  drag area, and its numeric deployment trigger (`rocketpy/rocket/parachute.py:354-364`), in
  `hpr_sim::recovery` and the descent branch of `hpr_sim::dynamics`. And
  `tests/fixtures/rockets/rocket_fixtures.py:354-380` at v1.13.0: Prometheus 2022's piecewise-linear
  drag, `prometheus_cd_at_ma`, as `PROMETHEUS_CD_POINTS` in `validation/oracles/rocketpy/flight.py`.
  And two upstream corrections to `rocketpy/simulation/flight.py` and `rocketpy/rocket/rocket.py`,
  applied to v1.13.0 by `validation/oracles/rocketpy/corrections.py` (ADR-026): the edited lines of
  pull request #1196 (taken at its head of 2026-09-16, `927e771e`; merged into `develop` 2026-11-16 as `aee512f8`), quoted there as substitutions into RocketPy's own
  `u_dot_generalized`, and the nozzle gyration tensor of pull request #1188 (merged 2026-09-09).
  And `Flight.udot_rail2` in `rocketpy/simulation/flight.py` at the merge of pull request #920
  (`ebe1b775`, the development branch; `rocketpy-tip-off`'s pin until ADR-363): the form of the tip-off
  phase, the free equations plus a force across the rail at the last guide and a moment about
  the long axis, fixed by three linear conditions. `hpr_sim::rail::pivot_motion` is written from
  that form for this crate's equations about the nose tip, with this crate's rail friction
  added (M1.14b11, ADR-358).
  RocketPy's license applies
  to those portions:

  > MIT License. Copyright (c) 2018 Giovani Hidalgo Ceotto. Permission is hereby granted, free of
  > charge, to any person obtaining a copy of this software and associated documentation files
  > (the "Software"), to deal in the Software without restriction, including without limitation
  > the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
  > the Software, and to permit persons to whom the Software is furnished to do so, subject to the
  > following conditions: The above copyright notice and this permission notice shall be included
  > in all copies or substantial portions of the Software. THE SOFTWARE IS PROVIDED "AS IS",
  > WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
  > OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
  > AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN
  > ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE
  > OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

- **fusionspace-loft** (MIT, the project owner's own), `fixtures/demo-*.ork` at `553da8298a`: seven
  hand-made demonstration designs, copied unchanged into `validation/fixtures/ork/loft-demo/` as
  the public files `hpr_io::ork`'s snapshot test reads (M3.1d1, snapshots of public designs).
- **fusionspace-debrief** (MIT, the project owner's own), `lib/parsers/perfectflite.ts` and
  `lib/analyze/index.ts` at `06b5272`: the layout and units of PerfectFlite's `.pf2` in
  `hpr_flightdata::perfectflite`, and the corpus-set thresholds `hpr_flightdata::readings` takes
  (a 3 m climb for liftoff, landing below 2 m and staying under 5 m for a second, the 4,000 m/s and
  20% guards on a peak speed), as its documentation says. Also `lib/parsers/altusmetrum.ts` and
  `lib/flight/build.ts` at the same commit: AltOS's CSV columns and their units, the GPS altitude
  told apart by its place after `longitude`, acceleration net of gravity, the (0, 0) position
  before a GPS fix, and keeping the first row at each repeated time, in `hpr_flightdata::altos`.
  Also `lib/parsers/featherweightFip.ts` and `lib/parsers/multiTimebase.ts` at the same commit:
  the Raven FIP CSV's `Time@` clock and `bILBA` status per channel and their units, in
  `hpr_flightdata::raven`. Also `lib/parsers/missileworksRrc3.ts`, `lib/parsers/eggtimer.ts`,
  `lib/parsers/blueraven.ts` and `lib/csv.ts` at the same commit: the RRC3 export's columns and
  the check of its altitude's unit against its pressure, Eggtimer's two clocks told apart by
  their step, the Blue Raven app's low- and high-rate files and their units, and decimal commas
  where cells are separated by semicolons, in `hpr_flightdata::rrc3`, `hpr_flightdata::eggtimer`,
  `hpr_flightdata::blueraven` and the crate's table helpers. Also
  `lib/parsers/featherweightGps.ts` at the same commit: the Featherweight GPS tracker log's
  `UTCTIME` clock, its columns and its altitude in feet, in `hpr_flightdata::fwgps`. Also
  `lib/parsers/altimeterCloud.ts` and `lib/parsers/entacoreAim.ts` at the same commit:
  AltimeterCloud's layout signature and its centi-degree `bmp_temp(x100)`, in
  `hpr_flightdata::altimetercloud`, and the Entacore AIM export's `time` column per channel group,
  in `hpr_flightdata::entacore`. Also `lib/parsers/missileworksRff.ts` at the same commit: the
  RRC3 `.rff`'s list of 16-bit words found by its member reference and size, the `0x4000`
  threshold between pressures and auxiliary words, the 500 mbar floor that finds the first reading,
  and the check of the 20 Hz clock against the once-a-second pairs, in `hpr_flightdata::rrc3_rff`.
  Also `lib/parsers/deviceSummary.ts` at the same commit: the names of a Featherweight summary's
  figures, and keeping the main's descent rate out of the speeds, agree with it, in
  `hpr_flightdata::fwsummary`; the layout comes from the files and the Blue Raven's manual.
  No code was copied; no flight file of Debrief's is committed.

- **fusionspace-debrief** (MIT, the project owner's own), `lib/stitch.ts`: the method of two
  recordings by a shared liftoff, never averaged, as `hpr_flightdata::timeline` takes it. The code
  is written anew.
- **DOPRI5** (BSD-2-Clause), E. Hairer and G. Wanner's `dopri5.f`, version of 2004: the
  Dormand–Prince coefficients, the error norm, the PI step-size controller, the starting-step
  estimate and the dense-output formula, re-expressed in Rust in `hpr_sim::integrator`. Its license
  applies to those portions:

  > Copyright (c) 2004, UNIGE. Redistribution and use in source and binary forms, with or without
  > modification, are permitted provided that the following conditions are met: Redistributions of
  > source code must retain the above copyright notice, this list of conditions and the following
  > disclaimer. Redistributions in binary form must reproduce the above copyright notice, this list
  > of conditions and the following disclaimer in the documentation and/or other materials provided
  > with the distribution. THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
  > IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
  > OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE
  > REGENTS OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
  > CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
  > SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
  > THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR
  > OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
  > POSSIBILITY OF SUCH DAMAGE.

- **Lighthouse** (Apache-2.0), `core/lib/page-functions.js` at `2ac69abc`:
  `computeBenchmarkIndex`, the two half-second loops that measure a machine's BenchmarkIndex,
  ported to `xtask/src/site/vitals.js` (`hprBenchmarkIndex`) for the site's vitals check. Copyright
  Google LLC; licensed under the Apache License, Version 2.0
  (<https://www.apache.org/licenses/LICENSE-2.0>). The port keeps the loops' sizes, durations and
  arithmetic, and its comments say where it differs (none in what it measures). The CPU slowdown
  chosen from the result follows the piecewise rule of P. Hulce's
  `lighthouse-cpu-throttling-calculator`, which publishes no license: the rule is cited as a
  formula in `xtask/src/site/vitals.rs` (`cpu_slowdown`), and none of its code is copied. The
  phone's and network's numbers are Lighthouse's published constants (`core/config/constants.js`),
  cited there too.

## Rust dependencies

`Cargo.lock` lists the full dependency graph. Direct third-party dependencies, with the workspace
crates that use them named by folder (`hpr-core` is the package `fusionspace-hpr-core`, ADR-199):

| crate | license | used by | why |
|---|---|---|---|
| `anstream` | MIT OR Apache-2.0 | `hpr-cli` | the color decision's type, and escape codes on Windows consoles that can't take them; already a dependency of `clap` (ADR-174) |
| `anstyle` | MIT OR Apache-2.0 | `hpr-cli` | the ANSI styles of the product system's `fs_style.rs`; already a dependency of `clap` (ADR-174) |
| `assert_cmd` | MIT OR Apache-2.0 | `hpr-cli` (tests only) | runs the built `hpr` binary as a user would, with its exit status, standard output and standard error (ADR-105) |
| `bytes` | MIT | `hpr-sim` (tests only) | the byte buffer `parquet` reads an exported file from (ADR-080) |
| `clap` | MIT OR Apache-2.0 | `hpr-cli` | the `hpr` command line: arguments, help and usage errors, derived from the argument types (ADR-105) |
| `clap_complete` | MIT OR Apache-2.0 | `hpr-cli` | `hpr completions`: shell completion scripts from the same argument types |
| `criterion` | Apache-2.0 OR MIT | `hpr-core` (benchmarks only) | statistics for `cargo bench` (`docs/perf.md`) |
| `flate2` | MIT OR Apache-2.0 | `hpr-io`, `hpr-flightdata`; `xtask` | gzip and deflate, with the pure-Rust `miniz_oxide` backend so that `hpr-io` and `hpr-flightdata` still build for wasm32 and links no C: one of the three containers a `.ork` design arrives in, and the compression inside the other; in `xtask`, the site's text compressed as GitHub Pages serves it, for the vitals check |
| `geographiclib-rs` | MIT | `hpr-core` | geodesics on an ellipsoid, distance and bearing between two places (`hpr_core::geodesic`): georust's port of Karney's GeographicLib, held to Karney's test set; no default features, so `libm` is its one dependency (ADR-127) |
| `hayro-jpeg2000` | Apache-2.0 OR MIT | `hpr-io` | decodes GRIB2 fields packed as JPEG 2000 images (template 5.40); pure Rust with no default features, so no other crate and nothing that stops wasm32 (ADR-124) |
| `jsonschema` | MIT | `hpr-sim`, `hpr-cli` (tests only) | checks exported GeoJSON against the published GeoJSON schema, and each `hpr --json` output against its schema in `schema/cli/`; no default features, so it fetches and reads nothing (ADR-079) |
| `glam` | MIT OR Apache-2.0 | `hpr-core` | `f64` vectors, quaternions and matrices (`ARCHITECTURE.md`) |
| `parquet` | Apache-2.0 | `hpr-sim` (tests only, as `parquet-reader`) | Apache's own Parquet implementation, the independent reader of the Parquet files `hpr-sim` writes by hand; no default features, so no Arrow and no compression codecs (ADR-080) |
| `proptest` | MIT OR Apache-2.0 | `hpr-core`, `hpr-atmos`, `hpr-motor` (tests only) | property tests |
| `numpy` | BSD-2-Clause | `hpr-py` | hands a flight's recording and a motor's thrust curve to Python as NumPy arrays (ADR-114) |
| `pyo3` | MIT OR Apache-2.0 | `hpr-py` | the Python bindings: the `fusionspace-hpr` package's classes, functions and exception, built as one abi3 extension module per operating system (ADR-114) |
| `pulldown-cmark` | MIT | `xtask` | reads the documentation site's Markdown, with the parser mdBook itself uses, to check its links and labels (ADR-016) |
| `quick-xml` | MIT | `hpr-flightdata` | reads the sheets and shared strings of `.xlsx` workbooks as a stream, no default features, expanding no entity but XML's own (ADR-269) |
| `rand_core` | MIT OR Apache-2.0 | `hpr-core` (tests only) | the generator traits `rand_xoshiro` implements |
| `rand_xoshiro` | MIT OR Apache-2.0 | `hpr-core` (tests only) | an independent xoshiro256++ and SplitMix64 that `hpr_core::random` is checked against, bit for bit |
| `rayon` | MIT OR Apache-2.0 | `hpr-analysis` (its `parallel` feature) | Monte Carlo samples on a work-stealing thread pool; `collect` keeps them in order, so a run is the same on any number of threads (ADR-134) |
| `rcgen` | MIT OR Apache-2.0 | `hpr-net` (tests only) | makes the certificates of an HTTPS server on the test machine: trusted, unknown, out of date (ADR-467) |
| `roxmltree` | MIT OR Apache-2.0 | `hpr-motor`, `hpr-io`; `hpr-sim` (tests only) | a strict, read-only XML 1.0 parser for `.rse` motor files and `.ork` designs |
| `rustls` | Apache-2.0 OR ISC OR MIT | `hpr-net` (its `http` feature) | tells an untrusted certificate from one out of date by type; already a dependency of `ureq` (ADR-467) |
| `schemars` | MIT | `hpr-cli` | generates the published JSON Schema of each `hpr --json` output from its output type (ADR-105) |
| `serde_json` | MIT OR Apache-2.0 | `xtask`, `hpr-cli`, `hpr-motor`, `hpr-sim` (JSON and GeoJSON exports); `hpr-core`, `hpr-atmos` (tests only) | reads `cargo metadata` output and the bundled motor catalog index; serde round-trip tests and JSON fixtures |
| `serde` | MIT OR Apache-2.0 | `xtask`, `hpr-cli`, `hpr-core`, `hpr-atmos`, `hpr-motor` | derives the `validation/refs.lock.toml` types and the public data types |
| `thiserror` | MIT OR Apache-2.0 | `hpr-core`, `hpr-atmos`, `hpr-motor` | library error types |
| `tiff` | MIT | `hpr-io` | decodes a user's GeoTIFF elevation file (`hpr_io::geotiff`): image-rs's TIFF decoder, pure Rust, with only its LZW and Deflate codecs, so no JPEG, fax or zstd (C) code (ADR-128) |
| `sha2` | MIT OR Apache-2.0 | `xtask`; `hpr-motor` (tests only) | SHA-256 of fetched references and of the bundled motor curves |
| `tungstenite` | MIT OR Apache-2.0 | `xtask` | the WebSocket that carries Chrome's DevTools protocol to the site's vitals check (`xtask/src/site/cdp.rs`), with only its handshake feature: no TLS, no async runtime |
| `toml` | MIT OR Apache-2.0 | `xtask` | reads `validation/refs.lock.toml` |
| `tempfile` | MIT OR Apache-2.0 | `xtask`, `hpr-cli` (tests only) | temporary directories for the `refs` tests and `hpr motors show`'s files |
| `unicode-normalization` | MIT OR Apache-2.0 | `hpr-format` | compares a `.hprz` container's attachment names in canonical decomposition (NFD), as macOS does, so two spellings of one accented letter are refused as one name; pure Rust, no I/O, builds for wasm32 (its one dependency, `tinyvec`, is Zlib OR Apache-2.0 OR MIT) |
| `ureq` | MIT OR Apache-2.0 | `hpr-net` (its `http` feature) | the HTTP client, blocking, over `rustls` (ADR-118) |
| `zip` | MIT | `hpr-io`, `hpr-format`, `hpr-flightdata`, `xtask` | reads the zip archive a `.ork` design is packed in, and the example designs inside the OpenRocket jar; writes and reads the `.hprz` design container; unpacks zip archives of a flight's logs, in memory. Stored and deflated files only, the methods OpenRocket and the sample logs' archives use: the default features would pull bzip2, lzma, zstd and AES |

## The app's dependencies

The app's workspace has its own lock files: `apps/Cargo.lock` for its crates, held to
`apps/deny.toml` by `cargo deny`, and `apps/ui/package-lock.json` for its page's packages, held to
the same list by `apps/ui/scripts/licenses.mjs` (ADR-456, ADR-465). Both refuse a copyleft license.
Five crates under the Mozilla Public License 2.0, which Tauri needs, are let through by name.

| package | license | mode | notes |
|---|---|---|---|
| `tauri` 2.13.1, `tauri-build` 2.8.1, `tauri-plugin-dialog` 2.9.0 | MIT OR Apache-2.0 | bundled in the desktop app | the window on the system's own web view, its menus, and the system's file dialog |
| `tao` 0.38.0, `wry` 0.58.2 | Apache-2.0; Apache-2.0 OR MIT | bundled in the desktop app | the window and the web view under Tauri; named directly only for the blank window the launch times are set beside |
| `option-ext` | MPL-2.0 | bundled in the desktop app | finds the user's folders, reached through Tauri; used unchanged, with its source on crates.io |
| `cssparser`, `cssparser-macros`, `dtoa-short`, `selectors` | MPL-2.0 | run-only | an HTML reader that Tauri's build step uses; not in the desktop app |
| `wasm-bindgen` 0.2.129, `wasm-bindgen-cli-support` 0.2.129 | MIT OR Apache-2.0 | bundled in the web build; run-only | the engine's JavaScript side, and the library that writes it at build time |
| `react`, `react-dom` 19.3.1 | MIT | bundled in the page | draws the interface |
| `three` 0.188.0 | MIT | bundled in the page | the 3D view |
| `@tauri-apps/api` 2.13.0 | Apache-2.0 OR MIT | bundled in the page | the page's side of the shell |
| `vite` 8.4.5, `@vitejs/plugin-react` 6.3.1, `typescript` 7.1.2 | MIT; MIT; Apache-2.0 | run-only | check and build the page |
| `vitest` 5.1.2, `@playwright/test` 1.64.0, `@axe-core/playwright` 4.14.1 | MIT; Apache-2.0; MPL-2.0 | run-only | the page's tests |
| `axe-core`, `lightningcss` | MPL-2.0 | run-only | reached through the accessibility check and Vite, and let through by name; neither ships |

## Documentation site tools

The site is built from `docs/` by `cargo xtask site` into the gitignored `target/site` (ADR-016 in
`docs/DECISIONS.md`), with the workspace's rustdoc, the API reference, under `target/site/api`
(ADR-019). CI publishes it to GitHub Pages from `main`. Nothing below is a Rust dependency, and none
of it is committed.

| tool | license | mode | notes |
|---|---|---|---|
| mdBook 0.5.4 (`rust-lang/mdBook`) | MPL-2.0 | run-only | builds the site; installed by the user or by CI, never linked or ported |
| mdBook's theme: its HTML templates, CSS and JavaScript | MPL-2.0 | bundled in the built site | copied into every build unchanged, so publishing the site (M0.4d) distributes them under their own licence, with their source at `rust-lang/mdBook` |
| highlight.js 10.1.1, elasticlunr 0.9.5, mark.js 8.11.1, clipboard.js 2.0.4 | BSD-3-Clause; MIT; MIT; MIT | bundled in the built site | shipped by mdBook's theme, each with its licence header intact |
| The FusionSpace mdBook theme, and the Archivo and Cascadia Mono fonts | Apache-2.0; OFL-1.1 | bundled in the built site | committed under `theme/` (see *Bundled*, above); `theme/fonts/fonts.css` replaces mdBook's own fonts, so Open Sans and Source Code Pro are no longer shipped (M0.6a) |
| rustdoc (part of the pinned Rust toolchain) | MIT OR Apache-2.0 | run-only | builds the API reference (ADR-019) |
| rustdoc's static files: its CSS and JavaScript, and normalize.css | MIT OR Apache-2.0; MIT | bundled in the built site | copied into `api/static.files/` by every `cargo doc`, with rustdoc's `COPYRIGHT` file naming each resource's terms and the licence texts beside it |
| Fira, Source Serif 4, Source Code Pro and Nanum Barun Gothic fonts | OFL-1.1 | bundled in the built site | shipped by rustdoc with their licence texts in `api/static.files/` |

## The Python package's tools and dependencies

The `fusionspace-hpr` Python package is built from `crates/hpr-py` (ADR-114). CI's `python` job builds and
tests its wheels and keeps none; the `Release` workflow keeps its wheels and source package as the
run's artifacts, each with its license files (ADR-187). Nothing below is committed.

| package | license | mode | notes |
|---|---|---|---|
| `maturin` 1.15.0 | MIT OR Apache-2.0 | run-only | builds the wheel (`scripts/python-tests.sh`); fetched by `uvx` |
| `numpy` | BSD-3-Clause | run-only | the wheel's one run-time dependency, installed beside it by `pip`; not bundled |
| `pytest` 9.1.1 | MIT | run-only | runs the package's tests (`crates/hpr-py/tests/`) |
| CPython 3.10 and 3.13 | PSF-2.0 | run-only | the tests' interpreters, fetched by `uv`; the abi3 extension links no Python library on Linux or macOS, and Python's `python3.dll` on Windows |

## Release tools

The `Release` workflow (`.github/workflows/release.yml`, ADR-187) builds the release files. Nothing
below is a Rust dependency, and none of it is committed or shipped.

| tool | license | mode | notes |
|---|---|---|---|
| `cargo-about` 0.9.2 (`EmbarkStudios/cargo-about`) | MIT OR Apache-2.0 | run-only | writes `THIRD-PARTY-LICENSES.txt`, the license texts of the crates in each archive, wheel and source package (`scripts/release/licenses.sh`); installed by CI's `taiki-e/install-action` |
| `pypa/gh-action-pypi-publish` 1.14.2 | BSD-3-Clause | run-only | uploads the wheels and source package to PyPI, only from a dispatch Neer approves |

## Reference library (`validation/refs.lock.toml`)

`cargo xtask refs fetch` downloads these into the gitignored `refs/`, pinned by commit or sha256;
none of them is committed. A test checks that every item in the lock file has a row here with the
same license and mode.

| name | source | license | mode | notes |
|---|---|---|---|---|
| `rocketpy` | RocketPy v1.13.0 (example rockets, flight data, RASAero Cd exports, acceptance tests) | MIT; data files carry their own terms | fetched | code is MIT and may be ported with attribution; flight data carries team permissions recorded in RocketPy's notebooks, so `cargo xtask real-flights` (M2.3b, ADR-082) reads the logs, the example thrust files and the full ERA5 files from `refs/` and commits only derived numbers and file digests to `validation/reports/real-flights.{json,md}`, with the examples' sites, rails, launch hours and drag constants or knots transcribed from the notebooks' (MIT) code in `hpr_validate::real_flight`; the ERA5 weather files in `data/weather/` are Copernicus (C3S) data with attribution required; the NASADEM tile is NASA data. Three of the logs `cargo xtask real-flights` reads are also published, byte for byte, under GPL-3.0, in RocketPy-Team's [fork](https://github.com/RocketPy-Team/euroc23-team-data) of CATS's GPL-3.0 [euroc23-team-data](https://github.com/catsystems/euroc23-team-data), at paths only the fork has: Genesis's `data/rockets/genesis/flight_data_faraday.csv` is its `11_faraday/refined/main_filtered_data_info_df.csv`, Lince's `data/rockets/lince/main_data.csv` its `23_star/refined/main_filtered_data_info_df.csv`, and Cavour's `data/rockets/polito/altimeter_cavour.csv` its `17_polito/refined/telemetry_gs_log_main_1.csv` (git object ids `2f58a11d`, `428311c4` and `250647b9`); Cavour's is the ground-station log `17_polito/gs_log_main_1.csv`, in both repositories, with its repeated rows dropped, its rows in time order, its clock in seconds from the first row and fewer columns. HPR Sim reads the copies in RocketPy's repository, published there under its MIT license with the teams' permission recorded in its notebooks, from `refs/`, and commits only statistics and digests of them, never the logs. CI's Linux test jobs, which have no `refs/`, download 22 of the logs, those three among them, from RocketPy's repository at the pinned commit into `target/` on the runner (`scripts/fetch-rocketpy-logs.py`, each file's SHA-256 checked), for the tests that read them, and commit nothing. `cargo xtask descent-wind` (M1.14b6, ADR-371) reads the GPS tracks of Prometheus, Juno III, Cavour, Genesis, Astra, Camões, Halcyon and Hedy the same way: it commits each read fix's derived wind only for logs read whole from RocketPy's repository (Prometheus's and Juno III's), and for the CATS flight computers' EuRoC logs only counts and sums by height band |
| `rocketpy-tip-off` | RocketPy's `develop` branch at the merge of its pull request #1217 (`65b9838f`), which rewrote the tip-off phase no release has; until ADR-363 the pin was pull request #920's merge (`ebe1b775`) | MIT; data files carry their own terms | fetched | run as an oracle by `validation/oracles/rocketpy/tip_off.py` (ADR-357, ADR-363); the form of its tip-off phase at the earlier pin is ported to `hpr_sim::rail` (ADR-358; see Ported); only the flights' results and what they carried are committed, in `validation/reports/tip-off.json`, with the earlier pin's in `validation/fixtures/flight/rocketpy-tip-off-at-pull-920.json`. `validation/oracles/rocketpy/asymmetry.py` (ADR-497) flies the same checkout with small build errors: two lines of `Flight.u_dot_generalized` are edited in memory to tilt the thrust, and only the flights' results are committed, in `validation/fixtures/flight/rocketpy-asymmetries.json` |
| `bennett-fin-flutter` | John K. Bennett's fin flutter calculator (`ef5e50a`) | BSD-2-Clause | fetched | run as an oracle by `validation/oracles/flutter/calculators.py` (M2.11, ADR-499) on the scored fins and its own three trapezoidal examples; its source is run unedited and never copied. Only its answers are committed, in `validation/fixtures/flutter/calculators.json` |
| `openrocket-database` | `openrocket/openrocket-database` (`.orc` parts) | Apache-2.0 | fetched | its 16 `.orc` files are bundled unchanged (see Bundled, M5.5a). `validation/fixtures/ork/openrocket-automatic-radius.json` records the four radii OpenRocket resolves in its `ork/parachutes.ork`, and nothing else from the file |
| `fusionspace-loft` | `nrdptel/fusionspace-loft` (the project owner's own) | MIT | fetched | ported with a note; its seven `fixtures/demo-*.ork` designs are committed as test data (below) |
| `fusionspace-debrief` | `nrdptel/fusionspace-debrief` (the project owner's own) | MIT | fetched | ported with a note; the flight-log format knowledge behind Phase 5. Its twelve public flight-log fixtures come from publicly shared flights whose upstream terms are unrecorded, so none is committed; a test reads its Pnut log where it is fetched (ADR-108) |
| `fusionspace-design` | `nrdptel/fusionspace-design` (the project owner's own), product system Rev E | Apache-2.0 (code-like files); brand files all rights reserved | fetched | the design rules HPR Sim's CLI, docs site, plots and apps follow (ADR-164); its Apache-2.0 files (tokens, stylesheets, CLI styles) may be copied in with their SPDX lines and a row under Bundled; its brand files only as listed under Bundled |
| `rocketry-files` | [`rlhatcher/rocketry-files`](https://github.com/rlhatcher/rocketry-files) at `2ddcaf88` (an OpenRocket design, `macie/macie-xl.ork`, and its two flights' logs) | MIT | fetched | read from the checkout under `refs/public-flights/` and not committed: `cargo xtask public-predictions` flies the design as saved and commits each flight's inputs, predicted apogee and the files' SHA-256 (M2.3d5, ADR-337). `cargo xtask ork-curves` commits the ids of the two bundled curve files its motors' digests name. The repository's other designs are not read |
| `hyperion-ii` | [`werocketry/Hyperion-II`](https://github.com/werocketry/Hyperion-II) at `efda132f` (Hyperion-II's flight logs of 2025-08-21) | MIT | fetched | read from the checkout under `refs/public-flights/`; only a 101-row excerpt of the Blue Raven log is committed (see Bundled). `cargo xtask descent-wind` reads the TeleMega's GPS fixes in the descent, which fell too fast for the method, so no wind is read or committed (issue #1605) |
| `rl-rocketpy-notebook` | [`Lmx154/RL-RocketPy-Notebook`](https://github.com/Lmx154/RL-RocketPy-Notebook) at `80c9cd6a` (UTRGV's Itzamna flight logs, `data/Lonestar_2026_Itzamina/`) | MIT | fetched | read from the checkout under `refs/public-flights/` and not committed: `cargo xtask descent-wind` reads the Featherweight GPS tracker's fixes in the descent and commits the wind each read fix gives (issue #1605); its designs are not read |
| `rit-flight-data` | [`RIT-Launch-Initiative/flight-data`](https://github.com/RIT-Launch-Initiative/flight-data) at `ffa9f44f` (RIT Launch Initiative's flight logs) | MIT | fetched | read from the checkout under `refs/public-flights/` and not committed: `cargo xtask descent-wind` reads Testbed 2's Featherweight GPS fixes in the descent (`2026/Testbed/Testbed2/`) and commits the wind each read fix gives (issue #1605); its other flights and designs are not read |
| `hpr-sim-fixtures` | `nrdptel/hpr-sim-fixtures` | private; third-party designs paired with flight logs | fetched | never committed; only aggregate statistics are published, crediting the sources collectively (its `LICENSING.md`). Its flight ids carry the rocket's name, so they are not anonymised case ids. Its ERA5 files are Copernicus data under the CDS licence: anything derived from them carries the Copernicus attribution and the ERA5 citation its `LICENSING.md` gives (ADR-151). Since M2.3c4 it also holds, under `imported/`, byte-exact copies of the two older private repositories, `nrdptel/loft-fixtures` (third-party design files) and `nrdptel/debrief-fixtures` (third-party flight logs), whose terms carry over unchanged: never committed; only derived statistics and anonymised case ids are published. |
| `openrocket-jar` | OpenRocket 24.12 (needs Java 17; it refuses 21) | GPL-3.0 | run-only | second oracle; its source is never read. M3.1b4's probe (`validation/oracles/openrocket/automatic_radius.py`, through JPype) commits what the program *output* — the radii it resolved and wrote back for fifteen designs written by the probe, the body radii it resolved in the jar's 17 example designs (numbers only, no design content), and one refusal message — in `validation/fixtures/ork/openrocket-automatic-radius.json` (ADR-054). M3.1c2's probe (`validation/oracles/openrocket/events.py`) commits the words the program writes for each event value and the short labels it shows for them, two drag coefficients and three computed for streamers, and the heights at which one example's parachute opened in two runs, in `validation/fixtures/ork/openrocket-events.json` (ADR-056); M3.1c3's (`validation/oracles/openrocket/conditions.py`) commits the text it writes for a set of launch conditions and the values it holds for them, where one example lands from two rod directions and in two winds, the rod direction written when launching into the wind, and eight values of one stored row beside the same values held, in `validation/fixtures/ork/openrocket-conditions.json` (ADR-057) M2.2a's `validation/oracles/openrocket/mass.py` commits the structure mass, centre of mass and inertias, and the per-part breakdown, OpenRocket computes for Loft's six public designs it opens and for a probe tube (`validation/fixtures/ork/openrocket-mass-loft-demo.json`, ADR-060). M2.2b1's `validation/oracles/openrocket/conventions.py` commits the same numbers for 32 probe designs the script writes itself, and the names and densities of the four default materials the program gives a part that names none (`validation/fixtures/ork/openrocket-conventions.json`, ADR-061). M1.9b's `validation/oracles/openrocket/clusters.py` commits the places the program gives each tube of a cluster for 25 probe designs the script writes itself (its 14 patterns among them), with their mass, centre of mass and inertias (`validation/fixtures/ork/openrocket-clusters.json`, ADR-075). M2.2c1's `validation/oracles/openrocket/motors.py` commits what the program reads out of the 32 public-domain ThrustCurve.org curve files this repository already carries — each one's designation, common name, digest, envelope, masses, standard delays, point count and first and last time, and the total impulse, average and maximum thrust and burn times it computes — in `validation/fixtures/motor/openrocket-curve-stats.json` (ADR-066), and no motor data of the jar's own is committed. M2.2c2's `validation/oracles/openrocket/motor_database.py` does read the jar's own motor database, as the program loads it (curves from ThrustCurve.org, which grants no license for its records and reserves copyright), and the program's reading of the curves the private designs embed; that record is written only to the gitignored `corpus-out/`, `cargo xtask ork` publishes counts from it, and nothing from it is committed, as the embedded curves belong to the designs' owners and OpenRocket's database states no terms (ADR-067). ADR-287 lets the project use ThrustCurve.org's records as published facts when they come from the site, its API or its 2016 dump; it names no other source. M2.2d1's `validation/oracles/openrocket/flights.py` commits what the program outputs when it flies every motor configuration of the jar's 17 example designs and Loft's public demos in calm air, and one example with its parachute disabled — its ten summary figures, a few values of each flight's time series (peaks, the rows either side of each event, and the stability margin with the centres of pressure and mass at rod clearance), the launch conditions used, and each configuration's name as the design gives it, usually its motor designations — in `validation/fixtures/ork/openrocket-flights.json` (ADR-068); no design content is committed. M2.2e7's `validation/oracles/openrocket/base_drag.py` commits, for every motor configuration of the jar's 17 example designs flown with nothing deployed, the program's base drag coefficient over the whole base's (its smallest and largest with thrust and without) and the burning motors' share of the reference area, in `validation/fixtures/ork/openrocket-base-drag.json` (ADR-097); its `drag_curves.py` writes the drag coefficient along each flight of the private designs only to the gitignored `corpus-out/`; M2.2e9 commits the same record for the jar's 17 example designs, the drag coefficient against Mach number along each calm flight with nothing deployed, in `validation/fixtures/ork/openrocket-drag-curves.json` (ADR-099). M2.2e10's `validation/oracles/openrocket/unlit_motors.py` commits, for eight flights of the jar's *Two stage high power rocket* example with its motors' ignitions and its booster's separation changed through the public setters, the events OpenRocket logged with their times, its branch count, the mass at launch and at apogee, the largest altitude, and each motor's designation, ignition event, ejection delay and launch and burnout mass, in `validation/fixtures/ork/openrocket-unlit-motors.json` (ADR-100); no design content is committed. M2.2f's `validation/oracles/openrocket/tube_fin_aero.py` commits, for 14 probe designs the script writes and the jar's *Tube fin rocket* example, the normal-force slope and centre of pressure the program outputs for each component at five Mach numbers, with the tube fin sets' resolved radii, lengths and leading edges, in `validation/fixtures/ork/openrocket-tube-fin-aero.json` (ADR-102); of the example, only its file path and hash, its components' names and ids, and those numbers are committed. M10.2b26's `validation/oracles/openrocket/edge_probes.py` runs a build of the program's development line, `26.xx-SNAPSHOT-44feea394` (also GPL-3.0, run only), on its own example *A simple model rocket*, and commits the four apogees it outputs with a nozzle exit and without, from two launch altitudes, the tag it writes for the exit, the tags, file names and row counts it writes for two aerodynamic tables, and the calculator it names, in `validation/fixtures/ork/openrocket-edge-probes.json` (ADR-435); no design content is committed. `validation/oracles/openrocket/left_out_tags.py` commits, for the small probe designs the script writes, the size or count the program holds with each of 21 tags written and with it left out, and the parts it finds in a tube that lists them once and in two lists, in `validation/fixtures/ork/openrocket-left-out-tags.json`. |
| `barrowman-1967-thesis` | J. S. Barrowman, The Practical Calculation of the Aerodynamic Characteristics of Slender Finned Vehicles, MS thesis, 1967 (NASA/TM-2001-209983) | US government work | fetched | cited; M1.8c reads the Basic Finner's dimensions (Fig. 5-6) and its plotted roll damping (Fig. 5-7) into `validation/fixtures/aero/basic-finner-roll-damping.json`, with figure and page |
| `navord-6652` | F. J. Regan, Roll Damping Moment Measurements for the Basic Finner at Subsonic and Supersonic Speeds, NAVORD Report 6652, US Naval Ordnance Laboratory, 1964 (DTIC AD0600975), in `refs/papers/` | US government work, released without restrictions | fetched and cached | cited; Table 2's average roll damping at zero angle of attack, Mach 1.53 to 2.76 (Table 1's Mach 2.76 for Table 2's 2.70), typed with table and page into `validation/fixtures/aero/basic-finner-roll-damping.json` as the scored roll-damping reference (#763) |
| `barrowman-1966-cp-report` | J. S. and J. A. Barrowman, The Theoretical Prediction of the Center of Pressure, NARAM-8, 1966 | unknown terms | fetched | cited, not copied or redistributed |
| `barrowman-1966-naram8-nakka` | J. S. and J. A. Barrowman, The Theoretical Prediction of the Center of Pressure, NARAM-8, 1966 (complete scan with its Testbed II and Aerobee 350 examples), bound with J. S. Barrowman, Calculating the Center of Pressure of a Model Rocket, Centuri TIR-33, 1970 | unknown terms | fetched | cited; the worked examples' printed dimensions and results (facts) are committed in `validation/fixtures/aero/barrowman-worked-examples.json` with page numbers; no figures and no text beyond part names copied |
| `tir-33-centuri-cp` | J. S. Barrowman, Calculating the Center of Pressure of a Model Rocket, Centuri TIR-33, 1970 (standalone scan) | unknown terms | fetched | cited, not copied or redistributed |
| `niskanen-2009-thesis` | S. Niskanen, Development of an Open Source model rocket simulation software, MSc thesis, 2009 | CC BY-NC-ND 1.0 Finland | fetched | read for methods only; no text copied |
| `openrocket-techdoc-13.05` | S. Niskanen, OpenRocket technical documentation, v13.05, 2013 | CC BY-SA 3.0 | fetched | read for methods; M1.7b transcribes appendix C's streamer correlation, section 3.5's two tumbling coefficients and Table 3.4's eight fin efficiency factors as numbers, with their printed pages; no text copied |
| `pearson-2015-generalized-hampel` | R. K. Pearson, Y. Neuvo, J. Astola and M. Gabbouj, The Class of Generalized Hampel Filters, 23rd European Signal Processing Conference (EUSIPCO), 2015 | unknown terms | fetched | cited for the running median `hpr-flightdata` smooths an altitude with (the Hampel filter at threshold zero, §2, eqs. 1 and 2); no text copied |
| `us-std-atmosphere-1976` | U.S. Standard Atmosphere, 1976 (NOAA-S/T-76-1562, NASA-TM-X-74335) | US government work | fetched | cited, not copied |
| `nasa-tn-d-4013` | J. C. Ferris, Static stability investigation of a single-stage sounding rocket at Mach numbers from 0.60 to 1.20, NASA TN D-4013, 1967 | US government work | fetched | cited; M1.8a reads its model's dimensions and its plotted normal-force slopes and centres of pressure, and M1.8b1 its plotted axial force, into `validation/fixtures/aero/arcas-robin-wind-tunnel.json`, with figure and page |
| `nasa-tn-d-4014` | C. D. Babb and D. E. Fuller, Static stability investigation of a sounding-rocket vehicle at Mach numbers from 1.50 to 4.63, NASA TN D-4014, 1967 | US government work | fetched | cited; M1.8a reads its plotted normal-force slopes and centres of pressure, M1.8b1 its plotted axial and chamber axial force, and M1.8c its plotted roll effectiveness (Fig. 14), into `validation/fixtures/aero/arcas-robin-wind-tunnel.json`, with figure and page; M1.8e6 reads its fins-off normal force above +4° and pitching moment into `arcas-robin-high-alpha.json` and `arcas-robin-fins-off-moment.json` |
| `nasa-tr-r-100-stoney-1961` | W. E. Stoney, Collection of zero-lift drag data on bodies of revolution from free-flight investigations, NASA TR R-100, 1961 | US government work | fetched | cited; M1.8b1 reads Figure 12's nose pressure-drag curves (fineness 3) as points into `crates/hpr-aero/src/nose_drag.rs`, with panel and configuration; no text copied |
| `naca-tn-2114` | S. M. Harmon and I. Jeffreys, Theoretical lift and damping in roll of thin wings with arbitrary sweep and taper at supersonic speeds: supersonic leading and trailing edges, NACA TN 2114, 1950 | US government work | fetched | cited for linear theory's lift of tapered fins (M1.8a); no text copied |
| `rocketpy-calisto-rasaero-2018` | RocketPy data/calisto/CD Test.CSV at its first commit da91db9e (2018): a RASAero II export for Calisto | MIT; data files carry their own terms | fetched | never committed; `cargo xtask aero` commits HPR Sim's values, its errors and the export's values at the compared Mach numbers only, as for the drag curves (ADR-009) |
| `galejs-wind-instability` | R. Galejs, Wind Instability: What Barrowman Left Out, Sentinel 39 (about 1999) | unknown terms | fetched | cited, not copied or redistributed |
| `mil-hdbk-310` | MIL-HDBK-310, Global Climatic Data for Developing Military Products, 23 June 1997 | US government work | fetched | cited; its highest and lowest pressures by height (5.3.1.12 and 5.3.1.13) are transcribed into `hpr-atmos`'s `column` module, and its record temperatures and winds set that module's limits, with section; no text copied |
| `mil-hdbk-762` | MIL-HDBK-762(MI), Design of Aerodynamically Stabilized Free Rockets, 1990 (Distribution A) | US government work | fetched | cited; M1.8b2 transcribes its sample drag calculation (Table 5-4, pp. 5-58 to 5-66) and the rocket's geometry (Fig. 5-155) into `validation/fixtures/aero/mil-hdbk-762-sample-drag.json`, with page; no text copied |
| `nfpa-1125-2021-first-revisions` | NFPA 1125, Code for the Manufacture of Model Rocket and High Power Rocket Motors, revision cycle A2021: First Draft Report, First Revisions (FR-7, FR-8: §8.1.7 and §8.2.7) | NFPA copyright | fetched | cited for motor tolerances on the Monte Carlo page, `docs/monte-carlo.md` (M6.1a): two sentences quoted, nothing else copied |
| `nfpa-1125-2019-public-inputs` | NFPA 1125, revision cycle A2021: First Draft Report, Public Input Responses (PI-4 and PI-5 quote the 2019 edition's §8.2.7 and §8.1.7) | NFPA copyright | fetched | cited for the 2019 edition's wording of the same clauses (M6.1a); not copied |
| `nar-cert-estes-c6` | NAR Standards and Testing, certification data sheet: Estes C6, 1995 | NAR copyright | fetched | cited for its impulse and burn-time spreads (M6.1a); not copied |
| `nar-cert-estes-d12` | NAR Standards and Testing, certification data sheet: Estes D12, 1994 | NAR copyright | fetched | cited for its impulse and burn-time spreads (M6.1a); not copied |
| `nar-cert-estes-e12` | NAR Standards and Testing, certification data sheet: Estes E12, 2011 | NAR copyright | fetched | cited for its impulse, burn-time and delay spreads (M6.1a); not copied |
| `nar-cert-aerotech-g80` | NAR Standards and Testing, certification data sheet: AeroTech G80T, 2007 | NAR copyright | fetched | cited for its impulse, burn-time and delay spreads (M6.1a); not copied |
| `wang-shi-miao-2015-sde-confidence` | B. Wang, W. Shi and Z. Miao, Confidence analysis of standard deviational ellipse and its extension into higher dimensional Euclidean space, PLoS ONE 10(3): e0118537, 2015 (eqs. 13 to 20: the axes and the level of a normal spread's ellipse) | CC-BY-4.0 | fetched | cited for a normal spread's ellipse, its axes and level (M6.1b, `crates/hpr-analysis/src/ellipse.rs`); not copied |
| `abramowitz-stegun-p940` | M. Abramowitz and I. A. Stegun, Handbook of Mathematical Functions, NBS AMS 55, 1964, p. 940 (eq. 26.3.21: a bivariate normal's mass inside its ellipse; eq. 26.4.1: the chi-square function) | public domain (U.S. government work) | fetched | cited for eq. 26.3.21 and 26.4.1 (M6.1b); not copied |
| `abramowitz-stegun-p941` | M. Abramowitz and I. A. Stegun, Handbook of Mathematical Functions, NBS AMS 55, 1964, p. 941 (eq. 26.4.5: the chi-square function for even degrees of freedom) | public domain (U.S. government work) | fetched | cited for eq. 26.4.5 (M6.1b); not copied |
| `abramowitz-stegun-p946` | M. Abramowitz and I. A. Stegun, Handbook of Mathematical Functions, NBS AMS 55, 1964, p. 946 (eq. 26.6.4: the F distribution's function for an even first degree of freedom) | public domain (U.S. government work) | fetched | cited for eq. 26.6.4 (M6.1b); not copied |
| `naca-tn-4197` | D. J. Martin, Summary of Flutter Experiences as a Guide to the Preliminary Design of Lifting Surfaces on Missiles, NACA TN 4197, 1958 | US government work | fetched | cited for the flutter criterion in `hpr_sim::flutter` (M1.10b), not copied |
| `naca-rm-sl55f15-jackson-1955` | H. H. Jackson, Longitudinal aerodynamic characteristics and effect of rocket jet on drag of models of the Hermes A-3A and A-3B missiles in free flight at Mach numbers from 0.6 to 2.0, NACA RM SL55F15, 1955 | US government work | fetched | cited; M1.14i2 reads its Fig. 20 (base drag power on and off, below Mach 0.8) by pixels into `validation/fixtures/aero/hermes-a3a-base-drag.json`, with the model's sizes and the pages they come from; no text copied beyond a one-sentence quote of its stated error |
| `nasa-tp-2638-powers-1986` | S. G. Powers, J. K. Huffman and C. H. Fox Jr., Flight and wind-tunnel measurements showing base drag reduction provided by a trailing disk for high Reynolds number turbulent flow for subsonic and transonic Mach numbers, NASA TP-2638, 1986 | US government work | fetched | cited; ADR-491 reads Table 4(a) (base drag of a closed flat base at Mach 0.30 to 0.82) into `validation/fixtures/aero/flat-base-pressure.json`, with figure or table and page; no text copied |
| `naca-rm-l56c21-cubbage-1956` | J. M. Cubbage Jr., Jet effects on base and afterbody pressures of a cylindrical afterbody at transonic speeds, NACA RM L56C21, 1956 | US government work | fetched | cited; ADR-491 reads Figs. 11 and 13 (base pressure with no jet and around a sonic jet) by pixels into `validation/fixtures/aero/flat-base-pressure.json`, with figure or table and page; no text copied |
| `naca-rm-l52e06-hart-1952` | R. G. Hart, Effects of stabilizing fins and a rear-support sting on the base pressures of a body of revolution in free flight at Mach numbers from 0.7 to 1.3, NACA RM L52E06, 1952 | US government work | fetched | cited; ADR-491 reads Fig. 8 (base drag of a finless and a four-finned body) by pixels into `validation/fixtures/aero/flat-base-pressure.json`, with figure or table and page; no text copied |
| `naca-rm-l51j15-grigsby-1952` | C. E. Grigsby, Tests at Mach number 1.62 of a series of missile configurations having tandem cruciform lifting surfaces, NACA RM L51J15, 1952 | US government work | fetched | cited; its Table III (lift and moment slopes of 28 models with one fin set behind another, and of their parts) is typed into `validation/fixtures/aero/grigsby-rm-l51j15.json` with the shapes of Table I and the stations of Fig. 1, and checks the shares in `hpr_aero::fins_in_line` (ADR-498) |
| `naca-tn-2972-jack-1953` | J. R. Jack, Theoretical pressure distributions and wave drags for conical boattails, NACA TN 2972, 1953 | US government work | fetched | cited; M1.8b3 reads its Fig. 3 (second-order boattail wave drag) into `validation/fixtures/aero/measured-boattails.json`, with figure and page, to check MIL-HDBK-762's chart |
| `naca-tn-3527-syvertson-dennis-1956` | C. A. Syvertson and D. H. Dennis, A second-order shock-expansion method applicable to bodies of revolution near zero lift, NACA TN 3527, 1956 | US government work | fetched | cited; M1.8e1 implements its method in `hpr_aero::shock_expansion`, reads its Fig. 2 (cone normal-force slopes) into the code and its Tables I and II into `validation/fixtures/aero/tn3527-bodies.json`, with table and page |
| `nasa-sp-3007-sims-1964-cones-small-alpha` | J. L. Sims, Tables for supersonic flow around right circular cones at small angle of attack, NASA SP-3007, 1964 | US government work | fetched | cited; M1.8e5 transcribes Table 2 (cone normal-force slopes, p. 20) from Mach 1.5 to 3 and 2.5° to 12.5° into `xtask/src/aero_gap.rs`, which writes them to `validation/fixtures/aero/arcas-robin-gap.json`, to bound TN 3527's Fig. 2 below Mach 3 |
| `nasa-tr-r-474-jorgensen-1977` | L. H. Jorgensen, Prediction of static aerodynamic characteristics for slender bodies alone and with lifting surfaces to very high angles of attack, NASA TR R-474, 1977 | US government work | fetched | cited; M1.8e5 compares its viscous crossflow term (eq. 2.12, η from Fig. 4, `C_dn` from Figs. 1 and 2) with the Arcas Robin's measured curvature; M1.8e6 flies that term and reads its Figs. 1, 4 and 6 by hand into `hpr_aero::crossflow`, copied into `validation/oracles/rocketpy/wind_response.py` (a test checks they match) |
| `drev-tm-9703` | A. D. Dupuis and W. Hathaway, Aeroballistic Range Tests of the Basic Finner Reference Projectile at Supersonic Velocities, DREV-TM-9703, Defence Research Establishment Valcartier, August 1997 (DTIC ADA636861), the Internet Archive's DTIC copy, first fetched 2026-10-18; the readings of its tables under `refs/research/` | Crown copyright (Canada); approved for public release, distribution unlimited | fetched | the copyright is on PDF p. 5; the release is the DTIC documentation page's block 12 (PDF p. 2), the title page (PDF p. 4) and the Document Control Data page's block 11 (PDF p. 150). It carries no clause against release to third parties: that clause is DRDC TM 2002-136's and 2002-008's (Research caches, below). Cited in the Basic Finner research notes, among them `docs/research/finner-reference-data.md` (F1) and, with its tables and pages, `docs/research/basic-finner-roll-damping-below-mach-1-5.md`; its measured values may enter a committed fixture, typed in the project's own layout with their tables and pages cited (the maintainer's call, 2026-11-03, recorded on #619 and #763); no text, figure or scan is copied, and the PDF stays under `refs/`. `cargo xtask roll-drev` reads Table IX's C_lp from the cached readings and commits only HPR Sim's error statistics, in `validation/fixtures/aero/basic-finner-roll-damping-drev.json` (#763). Table IX's normal-force and pitching-moment slopes at its six Mach numbers up to 3.147, with their probable errors and each fit's mean squared yaw, and Fig. 2's dimensions are typed into `validation/fixtures/aero/basic-finner-drev.json` (M1.14b1, ADR-351); so are Table IX's axial-force and pitch-damping coefficients with their probable errors, and each shot's axial-force coefficient from Table VIII and Reynolds number from Table V (M1.14b2) |
| `afatl-tr-77-8-butler-sears-pallas-1977-ogive-bluffness` | C. B. Butler, E. S. Sears and S. G. Pallas, Aerodynamic characteristics of 2-, 3-, and 4-caliber tangent-ogive cylinders with nose bluffness ratios of 0.00, 0.25, 0.50, and 0.75 at Mach numbers from 0.6 to 4.0, AFATL-TR-77-8 (DTIC AD-B031340), 1977 | US government work | fetched | cited; M1.8e5 quotes eight values of its Table 3 (a sharp and a blunted 4-caliber ogive, Mach 1.5 to 4) to size the Arcas Robin's blunt tip. Its AD-B number marks a limited release; the cover records the change to Distribution A, public release (USADTC letter, 4 Sep 1980) |
| `nswc-tr-81-156-mason-1981-aero-design-manual` | L. A. Mason, L. Devan, F. G. Moore and D. McMillan, Aerodynamic design manual for tactical weapons, NSWC TR 81-156 (DTIC AD-A109180), 1981 | US government work | fetched | cited; M1.8e5 quotes its statement on small nose bluntness (p. 112) |
| `nasa-tm-2015-218675-vol-1` | D. G. Murri, E. B. Jackson and R. O. Shelton, Check-Cases for Verification of 6-Degree-of-Freedom Flight Vehicle Simulations, NASA/TM-2015-218675/Volume I, NESC-RP-12-00770, 2015, with the errata of 2025-09-08 (NTRS 20150001263) | US government work | fetched | cited; its method and its account of the codes read for `docs/research/nesc-check-cases.md`; no text or figure copied |
| `nasa-tm-2015-218675-vol-2` | D. G. Murri, E. B. Jackson and R. O. Shelton, Check-Cases for Verification of 6-Degree-of-Freedom Flight Vehicle Simulations, NASA/TM-2015-218675/Volume II: Appendices, NESC-RP-12-00770, 2015, with the errata of 2025-09-08 (NTRS 20150001264) | US government work | fetched | cited; M1.14b3 and M1.14b4 type cases 1 to 3 and 6 to 10's bodies and loads (Tables 1, 2, 4 and 5), initial conditions and winds (Tables 25 to 27 and 30 to 34, with the errata) and unit factors (Table 73) into `xtask/src/check_cases.rs`; no text or figure copied |
| `nesc-check-cases-atmospheric` | NESC Academy, Atmospheric_checkcases.zip: each code's time history of the 17 atmospheric check cases of NASA/TM-2015-218675, as posted 2015-02-20 | no stated terms; cached, never committed | fetched | never committed: the outputs of six unnamed codes, one of them not NASA's; `cargo xtask check-cases` reads cases 1 to 3 and 6 to 10's files from the archive and commits only HPR Sim's differences from each code, the codes' spreads, and, for each code, how far its printed density, drag and damping moments sit from the 1976 atmosphere and the stated laws, as largest ratios (`validation/reports/check-cases.json`); no value of the files |
| `washington-pettis-1968-rd-tm-68-5` | W. D. Washington and W. Pettis Jr., Boattail effects on static stability at small angles of attack, U.S. Army Missile Command report RD-TM-68-5 (DTIC AD-695658), 1968 | US government work | fetched | cited; M1.8e6 reads its Fig. 5 (the boattail normal-force correlation) and Fig. 6 (the boattail's centre of pressure) by hand into `hpr_aero::supersonic_boattail`. The cover is stamped approved for public release, distribution unlimited |
| `nasa-tn-d-4865-jackson-1968` | C. M. Jackson Jr., W. C. Sawyer and R. S. Smith, A method for determining surface pressures on blunt bodies of revolution at small angles of attack in supersonic flow, NASA TN D-4865, 1968 | US government work | fetched | cited; M1.8e7 implements its Newtonian cap and handover rule in `hpr_aero::blunt_tip` and reads its Fig. 8(a) (model 1's normal force and pitching moment) by pixel analysis into `validation/fixtures/aero/tn-d-4865-sphere-cone.json`, and M1.8e18 its Fig. 8(b) (model 2, a blunted cone with an 18.5° flare) the same way into `validation/fixtures/aero/tn-d-4865-flared-cone.json`; no text copied |
| `nasa-cr-413-hamner-leff-1966` | R. L. Hamner and A. D. Leff, Linear aerodynamic loads on cone-cylinders at Mach numbers from 0.7 to 2.0, NASA CR-413, 1966 | NASA contractor report; public use permitted on NTRS | fetched | cited; M1.14d1 reads 16 force tests from its Figs. 7 and 8 (normal-force slope and pitching moment of cones on cylinders) into `xtask/src/aero_cone_cylinders.rs`, with figure and page; no text or figure copied |
| `arc-cp-507-huntley-1959` | E. Huntley, Wind tunnel measurements of normal force and pitching moment on four cone-cylinder combinations at transonic and supersonic speeds, ARC CP 507, 1959 | Crown copyright 1960; cited, never committed | fetched | cited; M1.14d1 quotes four measured slopes and centers of pressure from its table on p. 6 in `xtask/src/aero_cone_cylinders.rs`; no text or figure copied |
| `nasa-tn-d-916-jaquet-1961` | B. M. Jaquet, Aerodynamic characteristics at a Mach number of 3.10 of several fourth-stage shapes of the Scout research vehicle, NASA TN D-916, 1961 | US government work | fetched | cited; the aero page quotes what its notched cylinder says of a step in radius (M1.14d1); not copied |
| `nasa-tn-d-1304-seiff-1962` | A. Seiff, Secondary flow fields embedded in hypersonic shock layers, NASA TN D-1304, 1962 | US government work | fetched | cited; M1.8e8 takes its embedded Newtonian flare slope (eq. 9, printed p. 12) as an upper bound on a lip's share in `xtask/src/aero_lip.rs`, and quotes its limits (pp. 4 and 13); no text copied |
| `naca-rm-e51f26-cortright-schroeder-1951` | E. M. Cortright Jr. and A. H. Schroeder, Investigation at Mach number 1.91 of side and base pressure distributions over conical boattails without and with jet flow issuing from base, NACA RM E51F26, 1951 | US government work | fetched | cited; M1.8b3 reads its measured boattail drag and base pressures (Figs. 24, 29, 30) into `validation/fixtures/aero/measured-boattails.json`, with figure and page |
| `naca-rm-l54c16-demoraes-nowitzky-1954` | C. A. de Moraes and A. M. Nowitzky, Experimental effects of propulsive jets and afterbody configurations on the zero-lift drag of bodies of revolution at a Mach number of 1.59, NACA RM L54C16, 1954 | US government work | fetched | cited; M1.8b3 reads its measured boattail drag and base pressures (Figs. 5 and 6) into `validation/fixtures/aero/measured-boattails.json`, with figure and page |
| `nasa-tn-d-6789-compton-1972` | W. B. Compton III, Jet effects on the drag of conical afterbodies at supersonic speeds, NASA TN D-6789, 1972 | US government work | fetched | cited; M1.8b3 reads its measured jet-off boattail drag (Fig. 12) into `validation/fixtures/aero/measured-boattails.json`, with figure and page |
| `naca-rm-e54b11-moskowitz-jack-1954` | B. Moskowitz and J. R. Jack, Aerodynamics of slender bodies at Mach number of 3.12 and Reynolds numbers from 2 × 10⁶ to 15 × 10⁶, V: Aerodynamic load distributions for a series of four boattailed bodies, NACA RM E54B11, 1954 | US government work | fetched | cited; M1.8b3 reads one measured boattail wave drag (Fig. 4) into `validation/fixtures/aero/measured-boattails.json`, with figure and page |
| `naca-rm-l57b21-cubbage-1957` | J. M. Cubbage Jr., Jet effects on the drag of conical afterbodies for Mach numbers of 0.6 to 1.28, NACA RM L57B21, 1957 | US government work | fetched | cited; M1.8b3 reads its measured jet-off boattail drag (Figs. 7 to 9) into `validation/fixtures/aero/measured-boattails.json`, with figure and page, and takes the separation angles from its text |
| `naca-tn-3819-love-1957` | E. S. Love, Base pressure at supersonic speeds on two-dimensional airfoils and on bodies of revolution with and without fins having turbulent boundary layers, NACA TN 3819, 1957 | US government work | fetched | cited; M1.8b3 reads Kurzweg's boattail base pressures from its Fig. 25(b) into `validation/fixtures/aero/measured-boattails.json`, with figure and page; M1.14b2 reads two-dimensional trailing-edge base pressures from its Fig. 5 into `validation/fixtures/aero/basic-finner-wedge.json`, with figure and page |
| `naca-tr-1095-vincenti-wagoner-1952` | W. G. Vincenti and C. B. Wagoner, Transonic flow past a wedge profile with detached bow wave, NACA Report 1095, 1952 | US government work | fetched | cited; M1.14b2 reads its front wedge's generalized drag at one similarity parameter from Fig. 7 into `validation/fixtures/aero/basic-finner-wedge.json`, with figure and page; no text copied |
| `hoerner-1965-fluid-dynamic-drag` | S. F. Hoerner, Fluid-Dynamic Drag, 1965 | copyrighted, all rights reserved | fetched | cited only; M1.14b2 reads measured two-dimensional base-drag values off Fig. 11 of Chapter XVI into `validation/fixtures/aero/basic-finner-wedge.json`, as values with figure and page; its text and figures never copied or redistributed |
| `naca-report-1135` | Ames Research Staff, Equations, tables, and charts for compressible flow, NACA Report 1135, 1953 | US government work | fetched | cited for the Prandtl-Meyer function and isentropic pressure ratio in `hpr_aero::afterbody` (M1.8b3), and the pitot pressure and a wedge's largest deflection in `hpr_aero::blunt_tip` (M1.8e7), and a wedge face's pressure behind an oblique shock there (M1.14b2); no text copied |
| `rasaero-ii-arcas-comparison-2022` | C. E. Rogers, RASAero II Comparisons with ARCAS Center of Pressure (CP) and Drag Coefficient (CD) Wind Tunnel Data, Rogers Aeroscience, 2022 (slides) | unknown terms | fetched | cited for its treatment of the Arcas Robin's base lip (M1.8b3); not redistributed |
| `fpl-gtr-190-wood-handbook` | Forest Products Laboratory, Wood Handbook: Wood as an Engineering Material, General Technical Report FPL-GTR-190, 2010 | US government work | fetched | cited for wood densities (M1.4a) and shear moduli (M1.10b) in `hpr_design::materials` |
| `knacke-1991-parachute-manual` | T. W. Knacke, Parachute Recovery Systems Design Manual, NWC TP 6575, 1991 (DTIC ADA247666) | unclear terms | fetched | contractor report with a DTIC public-release stamp but a restrictive title-page notice; cited, never redistributed |
| `carruthers-filippone-2005-streamer-drag` | A. C. Carruthers and A. Filippone, Aerodynamic Drag of Streamers and Flags, J. Aircraft 42(4), 2005 (author post-print) | unclear terms | fetched | the AIAA copy is paywalled; this is the authors' post-peer-review copy in the University of Manchester's repository, with no licence stated; its three drag correlations (equations 1 and 2, and Figure 3's trend line at 0.05 m²) are cited and implemented, its text never copied |
| `kidwell-2001-streamer-duration` | C. Kidwell, Streamer Duration Optimization: Material and Length-to-Width Ratio, NAR R&D, NARAM-43, 2001 | unknown terms | fetched | NARHAMS library copy with no licence stated; its drop-test masses and descent rates are cited as measurements, its text never copied |
| `wgs84-nga-stnd-0036` | NGA.STND.0036_1.0.0_WGS84, Department of Defense World Geodetic System 1984, Its Definition and Relationships with Local Geodetic Systems, 2014 | US government work | fetched | cited for the ellipsoid, geodetic conversion and normal gravity (M1.1), and section 6.2.3's EGM2008 geoid statistics on the elevation page; no text copied |
| `karney-2011-geodesics` | C. F. F. Karney, Geodesics on an ellipsoid of revolution, arXiv:1102.1215v1, 2011 | arXiv non-exclusive license | fetched | appendix B cited for the ECEF-to-geodetic conversion (M1.1); no text copied |
| `hamano-2022-cmawm` | R. Hamano, S. Saito, M. Nomura and S. Shirakawa, CMA-ES with Margin: Lower-Bounding Marginal Probability for Mixed-Integer Black-Box Optimization, GECCO 2022 (arXiv:2205.13482v2) | arXiv non-exclusive license | fetched | §4, eqs. (12) to (24) and Algorithm 1 implemented for the optimizer's integer variables (M6.2b2); its §5.1 test functions in `hpr_analysis::optimize::benchmark::mixed`; no text copied |
| `hamano-2024-cmawm-telo` | R. Hamano, S. Saito, M. Nomura and S. Shirakawa, Marginal Probability-Based Integer Handling for CMA-ES Tackling Single- and Multi-Objective Mixed-Integer Black-Box Optimization, ACM TELO 4(2), 2024 (arXiv:2212.09260v2) | arXiv non-exclusive license | fetched | the journal version, read to confirm the margin's default and Algorithm 2 (M6.2b2); no text copied |
| `irec-dteg-2025` | Experimental Sounding Rocket Association, International Rocket Engineering Competition Design, Test, & Evaluation Guide, v1.1.4, 2025-02-01 | CC 4.0 International (variant not stated) | fetched | §10.2.1, §10.3.1 and §10.4.1 cited for the optimization example's rail-exit and margin limits (M6.2b2); no text copied |
| `karney-2013-algorithms-for-geodesics` | C. F. F. Karney, Algorithms for geodesics, J. Geodesy 87 (2013) 43-55, arXiv:1109.4448v2 | arXiv non-exclusive license | fetched | cited for the geodesics' method and their 15 nm bound (M5.3c1); no text copied |
| `karney-geodtest` | C. F. F. Karney, Test set for geodesics, GeodTest.dat, Zenodo, doi:10.5281/zenodo.32156 | CC0 1.0 | fetched | the oracle for `hpr_core::geodesic` (M5.3c1); every 500th line and the 21 mirror lines are committed, and the whole set is checked where fetched |
| `ogc-19-008r4-geotiff` | OGC GeoTIFF Standard, version 1.1, OGC 19-008r4, E. Devys, T. Habermann, C. Heazel, R. Lott, E. Rouault (eds.), 2019 | OGC Document License | fetched | cited for the GeoKeys and the raster-to-model tags `hpr_io::geotiff` reads (M5.3c2); no text copied |
| `usgs-3dep-1-n33w107` | USGS 3D Elevation Program, 1 arc-second DEM tile n33w107 (32-33 N, 107-106 W), GeoTIFF, published 2024-04-22 | public domain | fetched | the source of the GeoTIFF fixtures, and read whole against rasterio where fetched (M5.3c2); the USGS replaces a `current` tile when it republishes one, so a new hash means a new tile |
| `sola-2017-quaternion-kinematics` | J. Solà, Quaternion kinematics for the error-state Kalman filter, arXiv:1711.02508v1, 2017 | CC BY-NC-SA 4.0 | fetched | cited for the attitude kinematics (M1.1); no text copied |
| `mil-f-8785c` | MIL-F-8785C, Military Specification: Flying Qualities of Piloted Airplanes, 5 November 1980 | US government work | fetched | cited for the Dryden spectra, turbulence parameters and log wind law (M1.2); no text copied |
| `nasa-tm-2008-215633` | D. L. Johnson (ed.), Terrestrial Environment (Climatic) Criteria Guidelines for Use in Aerospace Vehicle Development, 2008 Revision, NASA/TM-2008-215633 | US government work | fetched | cited for the power-law wind profile and roughness lengths (M1.2); no text copied |
| `wmo-no8-vol1-2023` | WMO-No. 8, Guide to Instruments and Methods of Observation, Volume I: Measurement of Meteorological Variables, 2023 edition | WMO copyright; short extracts with full citation | fetched | cited for saturation vapour pressure, virtual temperature and geopotential height (M1.2); formulas cited, not redistributed |
| `picard-2008-cipm-2007` | A. Picard, R. S. Davis, M. Gläser and K. Fujii, Revised formula for the density of moist air (CIPM-2007), Metrologia 45 (2008) 149-155 | BIPM and IOP Publishing copyright | fetched | its equation is evaluated by `validation/oracles/atmosphere/moist_air.py` to check humid-air density (M1.2); not redistributed |
| `iapws-r12-08` | IAPWS R12-08, Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance | IAPWS: publication allowed with attribution | fetched | its dilute-gas viscosity (eq. 11) is evaluated by `validation/oracles/atmosphere/moist_air.py` to size humidity's effect on viscosity (M1.2) |
| `wmm2025-report` | A. Chulliat, W. Brown, M. Nair et al., The US/UK World Magnetic Model for 2025-2030: Technical Report, NCEI, NOAA, 2025, doi:10.25923/prbc-s316 | US government work | fetched | cited for the equations, pole values, blackout zones and error model in `hpr_core::magnetic` (M5.3a); Tables 3b and 6 and the section 1.4 pole values are checked by its tests; no text copied |
| `wmm2025-coefficients` | NCEI, WMM2025COF.zip: the WMM2025 coefficient file and high-precision test values, 2024-12-17 | public domain | fetched | `WMM2025.COF` and `WMM2025_TestValues.txt` are bundled unchanged (see Bundled) |
| `wmm2025-test-values` | NCEI, WMM2025_TEST_VALUES.txt: the WMM2025 report's Table 6 test values, 2025-02 | public domain | fetched | bundled unchanged as a test fixture (see Bundled) |
| `rocksim-rse-spec` | RockSim Engine File Format (.rse) specification, as hosted by ThrustCurve.org | unknown terms | fetched | read to write the `.rse` reader (M1.3); not redistributed |
| `nasa-sp-8039` | NASA SP-8039, Solid Rocket Motor Performance Analysis and Prediction, 1971 | US government work | fetched | cited for the thrust equation and effective exhaust velocity (M1.3); no text copied |
| `nar-standard-motor-codes` | National Association of Rocketry, Standard Motor Codes (nar.org/NARmotors.html, archived 2014-02-05) | unclear terms | fetched | cited for the impulse-class limits (M1.3); not redistributed |
| `thrustcurve3-analyze` | ThrustCurve.org site source, simulate/analyze/analyze.js at commit 577afa6 | ISC | fetched | read to confirm ThrustCurve's burn-time, impulse and average-thrust definitions, and run unchanged by `validation/oracles/thrustcurve/analyze_stats.js` for a committed fixture of its results (M1.3); no code ported |
| `hairer-dopri5` | E. Hairer and G. Wanner, DOPRI5: explicit Runge-Kutta method of order (4)5 due to Dormand and Prince, with step size control and dense output (Fortran, version of 2004) | BSD-2-Clause | fetched | ported to `hpr_sim::integrator` (M1.6a); see Ported |
| `hairer-licence` | Licence of E. Hairer's ODE codes, Copyright (c) 2004, UNIGE | BSD-2-Clause | fetched | the terms of `hairer-dopri5` (M1.6a) |
| `thrustcurve-metadata` | ThrustCurve.org API v1 `metadata.json` | no license granted; copyright reserved | fetched | attribution to ThrustCurve.org wherever the data is used; each curve file has its own data license |
| `thrustcurve-motors` | ThrustCurve.org API v1 `search.json` (all motors) | no license granted; copyright reserved | fetched | kept under `refs/` only: used to choose the 32 curve files M1.3 bundled, and by `cargo xtask motor-catalog` to measure how far their figures are from ThrustCurve.org's; none of its statistics is bundled (issue #295), and `docs/physics/motor.md` and ADR-186 quote a few of them, or how far a header is from them, only where they explain why HPR Sim flies the header's value; attribution to ThrustCurve.org wherever the data is used |
| `thrustcurve-rasp-format` | ThrustCurve.org "RASP File Format" page | no license granted; copyright reserved | fetched | cited for the `.eng` format (M1.3, `docs/format/eng.md`) |
| `thrustcurve-glossary` | ThrustCurve.org glossary page | no license granted; copyright reserved | fetched | cited for burn time, average thrust, loaded weight and delays (M1.3) |
| `thrustcurve-motorstats` | ThrustCurve.org "Motor Statistics" page | no license granted; copyright reserved | fetched | cited for the NFPA 1125 burn-time normalization (M1.3) |
| `thrustcurve-contribute` | ThrustCurve.org "Contribute" page | no license granted; copyright reserved | fetched | cited for the meaning of the curve data licenses (M1.3) |
| `thrustcurve-simulators` | ThrustCurve.org "Flight Simulators" page | no license granted; copyright reserved | fetched | cited for RockSim's motor type and CG columns (M1.3, `docs/format/rse.md`) |
| `unidata-netcdf-file-format` | Unidata, NetCDF File Format Specifications (netCDF-C documentation) | unstated terms | fetched | the grammar `hpr_io::netcdf` reads the classic and 64-bit offset formats by (M2.3a, `docs/format/era5.md`) |
| `unidata-netcdf-attribute-conventions` | Unidata, netCDF Users Guide, Attribute Conventions (netCDF-C documentation) | unstated terms | fetched | the packing, fill and valid-range conventions `hpr_io::netcdf` applies (M2.3a) |
| `copernicus-era5-pressure-levels` | Copernicus Climate Data Store catalogue record of "ERA5 hourly data on pressure levels from 1940 to present" (licence, DOI) | CC-BY-4.0 | fetched | the licence and citation of the committed ERA5 extracts (M2.3a) |
| `ecmwf-era5-geometric-height` | ECMWF Knowledge Base, "ERA5: compute pressure and geopotential on model levels, geopotential height and geometric height" | unstated terms | fetched | cited for ERA5's fixed `g₀` and its suggested geometric height (M2.3a, `hpr_io::era5`) |
| `motor-finder-meta` | motor.fusionspace.co API v1 `meta.json` | CC-BY-4.0 | fetched | credit "Motor stock data from motor.fusionspace.co" wherever the data is shown |
| `motor-finder-motors` | motor.fusionspace.co API v1 `motors.json` | CC-BY-4.0 | fetched | credit "Motor stock data from motor.fusionspace.co" wherever the data is shown |
| `motor-finder-in-stock` | motor.fusionspace.co API v1 `in-stock.json` | CC-BY-4.0 | fetched | credit "Motor stock data from motor.fusionspace.co" wherever the data is shown |
| `motor-finder-vendors` | motor.fusionspace.co API v1 `vendors.json` | CC-BY-4.0 | fetched | credit "Motor stock data from motor.fusionspace.co" wherever the data is shown |

## Oracle environment (`validation/oracles/uv.lock`)

`cargo xtask refs fetch` installs these into the gitignored `refs/venv` with `uv sync --frozen`.
Nothing here is bundled.

| package | license | mode | notes |
|---|---|---|---|
| `rocketpy` 1.13.0 | MIT | run-only | the primary code-to-code oracle |
| `JPype1` 1.7.1 | Apache-2.0 | run-only | starts the JVM for the OpenRocket oracle |
| `mpmath` 1.3.0 | BSD-3-Clause | run-only | arbitrary-precision reference values from published formulas (`validation/oracles/wgs84/`, `validation/oracles/ussa76/`, `validation/oracles/atmosphere/`) |
| `ambiance` 1.3.1 | Apache-2.0 | run-only | an independent 1976 standard atmosphere, cross-checking the transcribed tables (`validation/oracles/ussa76/`) |
| `netCDF4` 1.7.4 | MIT | run-only | the Unidata netCDF C library's Python interface: writes the reader's test files and records its reading (`validation/oracles/netcdf/`) |
| `xarray` 2026.7.0 | Apache-2.0 | run-only | runs the guide's conversion of a netCDF-4 ERA5 file to the classic format (`validation/oracles/netcdf/era5.py`) |
| `rasterio` 1.5.2 | BSD-3-Clause; its wheel bundles GDAL 3.12.2 (MIT) and the libraries GDAL links | run-only | writes the GeoTIFF fixtures and records the reading `hpr_io::geotiff` is checked against (`validation/oracles/geotiff/`) |
| `cma` 4.5.0 (pycma) | BSD-3-Clause | run-only | N. Hansen's CMA-ES, run on four test functions as the reference `hpr_analysis::optimize::cmaes` is held to (`validation/oracles/cmaes/pycma_runs.py`); none of its code is ported |
| `cmaes` 0.13.1 (CyberAgent) | MIT | run-only | its `CMAwM`, CMA-ES with margin, run on three mixed-integer test functions as the reference HPR Sim's integer variables are held to (`validation/oracles/cmawm/cmawm_runs.py`); its `_cmawm.py` was read to check the paper's equations against, none of its code is ported |
| `pymoo` 0.6.2 (J. Blank, K. Deb) | Apache-2.0 | run-only; equations read | its NSGA-II, run on ZDT1 to ZDT3 as the reference `hpr_analysis::optimize::nsga2` is held to (`validation/oracles/nsga2/pymoo_runs.py`); its `operators/crossover/sbx.py` and `operators/mutation/pm.py` were read for the bounded SBX and polynomial-mutation equations, which no paper we could reach prints, and `problems/multi/zdt.py` for ZDT3's piece ends; HPR Sim's code follows the equations, derived again in its comments, not pymoo's code |
| `moocore` 0.3.2 | LGPL-2.1-or-later | run-only | installed as a dependency of pymoo in the oracles' environment only, where it computes pymoo's non-dominated ranks during the oracle's runs; never linked, read or ported, and its indicators are not used (HPR Sim computes IGD itself) |
| `gpxpy` 1.6.2 (T. Krajina) | Apache-2.0 | run-only; its parser read | a second reader of GPX files: every value `hpr_flightdata::gpx` reads from the invented GPX samples is read by it too and compared (`validation/oracles/gpx/gpxpy_read.py`); its `gpxfield.py` and `parser.py` were read for how it reads a number and a time, so the samples avoid what it reads differently (digits past the microsecond, an `ele` of spaces only, and a number with an exponent, a point off the globe or a time that goes back, which it reads and `hpr_flightdata::gpx` refuses); none of its code is ported |
| the dependencies `uv.lock` pins (numpy, scipy, matplotlib, netCDF4 and others) | as each package states | run-only | installed only as the oracles' runtime |
| a Java 17 runtime (for example `brew install openjdk@17`) | GPL-2.0 WITH Classpath-exception-2.0 | run-only | installed by the user, not fetched; `refs doctor` finds it |

## RocketSerializer's environment (`validation/oracles/rocketserializer/requirements.txt`)

`validation/oracles/rocketserializer/geometry.py` runs in an environment of its own, `refs/venv-rs`,
installed with `--no-deps` from that file (M3.1d2, ADR-059). Nothing in it is committed or bundled.

| package | license | mode | notes |
|---|---|---|---|
| `rocketserializer` at `66d8ca8` (after release 0.2.0) | MIT | run, source read | a second reader of `.ork` files: its extractors are called one by one on each design, and `cargo xtask ork` holds HPR Sim's key geometry to theirs. Its declared dependency `orhelper` (GPL-2.0) is not installed |
| `JPype1` 1.7.1 | Apache-2.0 | run-only | starts the JVM for OpenRocket, as in the oracle environment |
| `numpy`, `beautifulsoup4`, `soupsieve`, `typing-extensions`, `lxml`, `packaging` | as each package states | run-only | what the extractors and JPype import |

## The workbook reader's oracle (`validation/oracles/xlsx/requirements.txt`)

`validation/oracles/xlsx/cells.py` runs in an environment of its own, `refs/venv-xlsx`,
installed from that file (M7.1c14, ADR-269). Nothing in it is committed or bundled; the script
prints counts and cell positions, never a value of the private workbooks it reads.

| package | license | mode | notes |
|---|---|---|---|
| `openpyxl` 3.1.5 | MIT | run-only | a second reader of `.xlsx` workbooks: every cell of the sample workbooks is read by it and compared with `hpr_flightdata::workbook`'s text |
| `et-xmlfile` 2.0.0 | MIT | run-only | what openpyxl imports |

## The `.xls` reader's oracle (`validation/oracles/xls/requirements.txt`)

`validation/oracles/xls/cells.py` runs in an environment of its own, `refs/venv-xls`, installed
from that file (M7.1c20, ADR-274). Nothing in it is committed or bundled; the script prints counts,
cell positions and the version it reads each file as, never a value of the private files it reads.

| package | license | mode | notes |
|---|---|---|---|
| `xlrd` 2.0.2 | BSD-3-Clause | run-only | a second reader of `.xls` worksheets: every cell of the sample AltiMAX export is read by it and compared with `hpr_flightdata::xls`'s text; the script raises its bound on a sheet's rows before BIFF8, 16,384, to 65,536 for the run |

## MAPLEAF's environment (`validation/oracles/mapleaf/uv.lock`)

`validation/oracles/mapleaf/flights.py` runs in an environment of its own, `refs/venv-mapleaf`,
installed with `uv sync --locked` from that folder's lock file (M1.14b8, ADR-378). Nothing in it is
committed or bundled; the committed flights hold only what MAPLEAF computed from inputs HPR Sim
wrote.

| package | license | mode | notes |
|---|---|---|---|
| [`MAPLEAF`](https://github.com/henrystoldt/MAPLEAF) 0.8.16 at `af970d3` | MIT | run, source read | a third whole-flight simulator: it flies three public designs from HPR Sim's inputs, and `cargo xtask mapleaf-flights` reports the differences in apogee and rail-exit speed. Its source was read to write its input files and to learn what its log's columns mean; none of it is ported |
| `numpy` 1.22.1, `scipy` 1.7.3, `pandas` 1.3.5, `matplotlib` 3.5.1, `Cython` 0.29.26 and the rest of the 21 packages `uv.lock` pins by hash | as each package states | run-only | what MAPLEAF builds with and imports |

## Research caches (`refs/research/`, outside the lock file)

| source | license | mode | notes |
|---|---|---|---|
| [`AerospaceNU/rocket-flight-data`](https://github.com/AerospaceNU/rocket-flight-data) at `e951b1f` | GPL-3.0 | fetched and cached | a university team's flight logs (`docs/research/aerospacenu-flights.md`); never committed. `cargo xtask logs` reads them and publishes counts and anonymized ids only (M7.1a, ADR-251) |
| PerfectFlite's Alt15K/WD manual, data sheet and specification pages, the data-transfer document, and its DataCap download program, from web.archive.org (fetched 2026-10-13), in `refs/research/perfectflite-pfa/` | PerfectFlite's copyright, no license stated | fetched and cached | the `.pfa` layout's sample rate, units and header fields in `hpr_flightdata::perfectflite`, cited and restated, never copied or committed; the program's text strings were read, the program never run (M7.1c2, ADR-255) |
| Entacore's *AIM XTRA & BASE Manual 4.x.x* (v7, dated 2 February 2025), from downloads.entacore.com, fetched 2026-10-13, in `refs/research/entacore-aim/` | Entacore's copyright, no license stated | fetched and cached | the AIM CSV's columns, units, sampling periods and launch detection in `hpr_flightdata::entacore`, cited and restated, never copied or committed (M7.1c2, ADR-255) |
| Rocketry Ltd's AltimeterCloud support pages (the Nano V1's *CSV Flight log format* and *Flight info page*, the Mercury V1's page, the altimeters page) and Bosch Sensortec's *BMP581 data sheet* (BST-BMP581-DS004-13), fetched 2026-10-13, in `refs/research/altimetercloud/` | their publishers' copyright, no license stated | fetched and cached | the AltimeterCloud CSV's units and the BMP581's measurement range in `hpr_flightdata::altimetercloud`, cited and restated, never copied or committed (M7.1c2, ADR-255) |
| Altus Metrum's *AltOS Telemetry* (Bdale Garbee and Keith Packard, v1.9.22.2, 2025), *The Altus Metrum System* owner's manual (v1.9.22.2, 13 October 2025), *AltOS Companion Port* and the *AltOS* firmware design document, from altusmetrum.org, fetched 2026-10-13, in `refs/papers/altos-telem/` | CC BY-SA 3.0 | fetched and cached | the TeleDongle line, the packet header and the five packet types the sample files hold, restated with their sections in `hpr_flightdata::altos_telem` (M7.1c9, ADR-263), and the record sizes, tick rate, checksum seed, voltage dividers, GPS units and the log format of old firmware the `.eeprom` reader cites in `hpr_flightdata::altos_eeprom` (M7.1c10, ADR-265), and the `0x09` packet's fields and scales and the boards' single-cell battery the telemetry table's reader cites in `hpr_flightdata::altos_telem_csv` (M7.1c21, ADR-274); no table or text copied, and no AltOS or AltosUI source code read (GPL) |
| Three sensor data sheets: TE Connectivity's *MS5607-02BA03* (03/2024), Freescale's *MP3H6115A* (rev. 5.1, 2012) and Texas Instruments' *CC1110Fx/CC1111Fx* (SWRS033H), from their makers' sites, in `refs/papers/altos-eeprom/` | their makers' copyright, no license stated | fetched and cached | the MS5607's compensation, the MP3H6115A's transfer function and the CC1111 converter's full scale, cited with their pages and restated as arithmetic in `hpr_flightdata::altos_eeprom` (M7.1c10, ADR-265); no figure or text copied |
| Rocketronics' AltiMAX manuals, the *AltiMAX G4 Manual* (2021) and the G2 and G3 user manuals in English and German, from rocketronics.de, fetched 2026-10-16, in `refs/papers/altimax/` | Rocketronics' copyright, no license stated | fetched and cached | the AltiMAX's sample rate, its zeroing when armed, its events and its five voltages, cited with their pages and restated in `hpr_flightdata::altimax` (M7.1c20, ADR-274); no table or text copied |
| MARSA Systems' *MARSA54L Flight Computer User Manual* (Version 1.4, 2014), from MARSA Systems' download store, and Piping Rock Engineering's *MARSA4 User Manual* (Version 1.0, 2009) and MARSA's home pages (2009–2015), from web.archive.org, fetched 2026-10-16, the manuals in `refs/papers/marsa/` | their publishers' copyright, no license stated | fetched and cached | the altitude in feet, the software's download and save, its barometric altitude by the standard atmosphere and the two zero settings, cited with their pages and restated in `hpr_flightdata::marsa` (M7.1c21, ADR-274); no table or text copied |
| *OpenOffice.org's Documentation of the Microsoft Excel File Format* (Daniel Rentz, revision 1.42, 2008), from sc.openoffice.org, fetched 2026-10-16, in `refs/papers/excelfileformat/` | Public Documentation License 1.0 | fetched and cached | the BIFF record layouts `hpr_flightdata::xls` reads (the BOF, BIFF2's cell records, their bounds), cited with their sections and restated (M7.1c20, ADR-274); nothing copied or committed |
| A. Dupuis, *Aeroballistic Range and Wind Tunnel Tests of the Basic Finner Reference Projectile from Subsonic to High Supersonic Velocities*, DRDC Valcartier TM 2002-136 (2002); A. D. Dupuis and W. Hathaway, *Aeroballistic Range Tests of the Air Force Finner Reference Projectile*, DRDC Valcartier TM 2002-008 (2002), from web.archive.org copies of DRDC's PDF server, fetched 2026-10-20, in `refs/papers/`; the readings of their tables in `refs/research/basic-finner-transonic-tables/` and `refs/research/finner-reference-data/` | Crown copyright (Canada); the terms of release allow information and evaluation use only and bar commercial use and release to third parties without DRDC's written consent | fetched and cached | never committed or redistributed: the transonic Basic Finner fixture (issue #619) uses only ARL-TR-6725's public-release replot, and only statistics computed from these readings (error ranges and means) and ranges of the reports' stated uncertainties are published, in `docs/research/basic-finner-transonic-tables.md`, `docs/research/finner-reference-data.md` and `docs/research/transonic-normal-force.md` |
| The sample searches' caches, `refs/samples-search/<row>/`, among them Rocketry Forum thread 135349's GPX and NMEA files (2016, fetched 2026-10-20, row G1) and `JohnCoker/thrustcurve3`'s 2016 sample dump of 280 motor records at `3325878d` (fetched 2026-10-20, row G23) | each source's own terms, stated on its row of `validation/evidence.toml`: the forum thread states none; thrustcurve3's ISC license grants rights in its software; the dump's motor records carry no license, and each of its 411 curve files its own class (104 public domain, 16 free, 291 unmarked) | fetched and cached | never committed; the evidence register publishes what each search found (counts, fields and licenses), and a cached file is used only once its terms are settled (G23's is a licensing question for the maintainer) |
| ARC R&M 2944 (Molyneux, Ruddlesden and Cutt, 1951, published 1956) and ARC R&M 2949 (Molyneux and Ruddlesden, 1953, published 1956), RAE's rocket-flown flutter wings, from Cranfield's AERADE archive, cached under `refs/` | Crown copyright (UK), published 1956: ended in the UK at the end of 2006 (CDPA 1988 Sch. 1 para. 41(2)(a); Copyright Act 1956 s. 39); US copyright likely restored to 2051 (17 U.S.C. § 104A). An inference, not legal advice | fetched and cached | their measured values (flutter speeds, Mach numbers, stiffnesses, dimensions) are facts and may enter a committed table typed in the project's own layout, each cited with its table and page, for M2.11 (the maintainer's call, 2026-11-01); no text, figure or scan is copied, and the PDFs stay under `refs/`. Read in `docs/research/flutter-measured-onsets.md` and `docs/research/transonic-fin-flutter-onsets.md` |
| Five reports on the base pressure around a jet: Henry and Cahn, NACA RM L56G12 (1956); Scott and Slocumb, NASA Memo 3-10-59L (1959); Nelson and Scott, NACA RM L58A27 (1958); Bromm and O'Donnell, NACA RM L54I16 (1954); Sulyma and Penny, LMSC-HREC TR D568366 (NASA CR-150826, 1978), from NTRS, in `refs/papers/` and `refs/research/` | US government work, the last a contractor's report released by NASA | fetched and cached | 81 readings by eye or from their tables, with the figure or table named, in `validation/fixtures/aero/flat-base-pressure.json` (ADR-491); no text copied |
| *USAF Stability and Control DATCOM*, AFWAL-TR-83-3048 (McDonnell Douglas, 1978), from archive.org (DTIC ADB072483), in `refs/research/finned-normal-force-at-angle/` | a U.S. Air Force contractor's report, approved for public release | fetched and cached | the charts of sections 4.1.3.3 and 4.1.3.4 (a short wing's normal force, maximum lift and stall angle), read off the figures into `hpr_aero::fin_angle` and, separately, `validation/oracles/rocketpy/fin_angle.py`, each with its figure (M1.14e, ADR-494); no figure or text is copied |
| K. D. Harris and G. G. Appleby, College of Aeronautics Note 29 (Cranfield, 1955), from dspace.lib.cranfield.ac.uk (1826/11132), in `refs/research/finned-normal-force-at-angle/` | no license shown | fetched and cached | the force and center of pressure of three finned models, worked from its table of results into `validation/fixtures/aero/finned-rockets-at-angle.json` (M1.14e, ADR-494); the table's own rows are never committed |
| NASA TN D-1786 (C. A. Brown Jr. and L. E. Putnam, 1963), TM X-3309 (L. H. Jorgensen and M. H. Howell, 1976) and TM-2001-210652 (J. M. Allen, 2001), from ntrs.nasa.gov, in `refs/research/finned-normal-force-at-angle/` | US government work | fetched and cached | Trailblazer's and a winged body's force and center of pressure, read off their figures into `validation/fixtures/aero/finned-rockets-at-angle.json`, and six fins' loads on a body, from its Table 4, into `fins-on-body-at-angle.json` (M1.14e, ADR-494) |
| ARC R&M 3231 (Molyneux and Ruddlesden, 1955, published 1961), RAE's rocket-flown delta wings, from Cranfield's AERADE archive, cached under `refs/` | Crown copyright (UK), published 1961: ended in the UK at the end of 2011 on the same reading as R&M 2944's row; its US copyright is likely restored too. An inference, not legal advice | fetched and cached | measured values are facts, typed in the project's own layout in `validation/fixtures/flutter/measured-onsets.toml` with their table and page (M2.11, ADR-499); no text, figure or scan is copied |
| The other published flutter onsets the validation report scores, or holds to Martin's line (M2.11, ADR-499), cached under `refs/`: Dinulović and others, FME Transactions 50 (2022) 576–585 and *Materials* 18(5):1127 (2025); T. Oleffe's master's thesis (Liège, 2020); S. J. Hollowell's (1981) and B. J. Landsberger's (1983) master's theses (MIT); Ali and Hamed, *Journal of Engineering* 18(8) (Baghdad, 2012); NASA TM X-53, TM 4180, TM 100492 and TN D-1594; NACA TN 3902, RM SL58H08a, RM L55J21, RM L55A14, RM L54D12a, RM SL54G29, RM L52K14 and RM L52E06a | the NASA and NACA reports are US government works; *Materials* is CC BY 4.0; the two other articles and the three theses keep their authors' or publishers' copyright | fetched and cached | dimensions, stiffnesses, onset speeds, pressures and Mach numbers are facts, typed in the project's own layout in `validation/fixtures/flutter/measured-onsets.toml`, each with its table and page; no text, figure or scan is copied |

## Outside readers for ghost files

`validation/oracles/ghost` runs CesiumJS (Apache-2.0), Khronos's glTF-Validator (Apache-2.0), glTF-Transform (MIT) and Ajv (MIT), pinned by its lockfile, to read ghost files back (M7.2g). They are fetched by npm where the check runs and nothing here ships them.

## Planned sources (not fetched yet)

| source | license | mode | notes |
|---|---|---|---|
| `openrocket/motor-database` | GPL-3.0 | run-only reference | not bundled |
