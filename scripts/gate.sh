#!/usr/bin/env bash
# The local gate every change passes before it is pushed. It prints one line per step, and for a
# failing step only the lines that say why; just above the verdict it repeats each failed step's
# last line, which for the pages names what to fix and how to list it (or, with several page checks failing, names the checks). Every step runs even after a failure, so one run
# reports everything, with these exceptions. A failing fmt stops the run, since `cargo fmt --all`
# changes the code every later step would check (six full runs of 5.5 to 8 min each, 38 min in
# all, failed on fmt alone over two weeks of work to 2026-10-08). A failing pages step stops it
# too (see that step), and a failing quick step skips the rest of the tests. And once an early step
# fails (deny, evidence, clippy, doc, wasm, quick, test or site), the slow steps after it (validate,
# examples, refs, python-refs, ego, python, slow, and after a code step the site) are skipped: the run already
# fails, a merge needs a full run that passes, and the gate runs again after the fix. From 2026-10-25
# to 11-01, 16.6 of the gate's 94.8 hours were slow steps run after a code step had already failed, in
# 82 runs. Full logs stay in target/gate/<step>.log for
# when the summary is not enough.
#
# Usage:
#   scripts/gate.sh                 # the default run: what CI can't check, and the quick checks
#   scripts/gate.sh clippy test     # just these steps
#   GATE_TAIL=80 scripts/gate.sh    # show more of each failure (default 40 lines)
#
# Steps: fmt deny evidence clippy doc wasm quick test, and pages, refs, python-refs and ego when they
# apply. What the default run leaves to CI (ADR-455): site, python, validate, examples and the slow
# tests. CI runs each on every pull request (but one that changes research notes alone, which site and
# the tests still check) and main requires them; naming a step runs it here. xtask's
# tests hold both halves: which steps a change brings in, and that CI still runs what's left out.
# `validate` runs only when named or with GATE_VALIDATE=1 (see that step below). `examples`
# (every example program run, its output held to the committed `<name>.output.txt`) runs only
# when named, `scripts/gate.sh examples`: CI runs it on five platforms (not when only research notes
# change), and main requires those jobs (ADR-406). Here it ran 522 times from 2026-10-20 to 12-06,
# 18.7 hours in all, and failed three times, none in its last 133 runs, while 15 of the 62 full runs that passed from 11-30 to 12-06 took over the gate's 30 minutes.
# Steps quick and test share the tests. Both run them on the nextest profile `gate`
# (.config/nextest.toml), which leaves out the 33 slow tests it lists. CI runs every test
# on five platforms. `scripts/gate.sh slow` runs only the ones left out. A test over 30 s that
# nextest's settings don't name is listed under the step's line, so the list keeps up.
# Step quick runs first: xtask's own tests, which hold the records, budgets, names, pages and
# committed outputs to the code, about a quarter of the tests. When it fails, the rest of the tests
# are skipped: from 2026-12-01 to 12-21, 47 of the 53 failed test steps known to have an xtask test
# among the failures had no other. Naming `test` runs quick before it. `docs` is quick's older name.
# The test step runs the tests with cargo-nextest, each test its own process, in parallel, then the
# doctests with `cargo test --doc` (nextest doesn't run doctests); together they run what
# `cargo test` runs in about half the time (146 s against 296 to 309 s, single runs on 2026-10-04,
# ADR-149). Without
# nextest installed both steps fall back to `cargo test`, every test included.
# A step named after a full run adds its time to that run's, or replaces it, in the 30 minutes that
# `cargo xtask ci-budget` holds a branch's gate to.
# Step refs (M0.5g, ADR-144 §1g): the checks that need the private reference data under refs/, which
# CI can't run: `ork-flights --check`, `ork-flights --library --check`, `real-flights --check`,
# `public-predictions --check` (M2.3d3, ADR-334: the predicted flights reproduce, on the converted
# EuRoC 2022 weather file `validation/oracles/netcdf/euroc_2022.py` writes under refs/; M2.3d5,
# ADR-337: the two Macie XL flights too, from the pinned checkout under refs/public-flights/),
# `benchmark --cases --check` (M2.6, ADR-471: the open benchmark's designs, tables of air and case
# file made again from the same checkouts, and OpenRocket's predictions flown on these inputs),
# `roll-drev --check` (#763: the Basic Finner's roll damping against DREV-TM-9703's cached range fits),
# `check-cases --check` (M1.14b3, M1.14b4: NASA's check cases 1 to 3 and 6 to 10 against each
# code's history, read from the pinned archive; it writes nothing),
# `tip-off --check` (M1.14b5, ADR-357: RocketPy's example rockets flown again with its tip-off phase
# off, on and guided to the last button, from the checkout pinned as rocketpy-tip-off, against the
# committed report),
# `tip-off-flights --check` (M1.14b14, ADR-363: the public real flights flown guided and with HPR
# Sim's tip-off phase, against the committed report, which reads the collection's aggregate from
# `fixture-flights`'),
# `descent-wind --check` (M1.14b6: the wind from the public flights' GPS descents beside ERA5's,
# read from the pinned RocketPy checkout, against the committed report),
# `ork-cli --check` (M4.5j; it reads the motor cache `ork-cli --fetch` fills),
# `fixture-flights --check` (M2.3c1, ADR-184; it reads the private collection's manifest and records)
# `apogee-ranges --check` (M2.8a, ADR-386: each flight that report compares flown 1,000 times more
# as a Monte Carlo run, against the committed counts; on the `report-check` profile, which step
# validate builds, since the runs take about ten times as long unoptimized)
# `ork-export-flights --check` (M3.2b; ADR-237: its records went stale unseen before it joined)
# `logs --check` (M7.1a, ADR-251: every flight-log sample read, its report reproduced)
# and `evidence --samples` (M2.10, ADR-278: each real sample the evidence register lists is there,
# its SHA-256 matches and its test reads it without skipping), and the motor catalog's recount
# (M5.7c, ADR-304: `analyze_stats.js --recount` works out which files pass from the raw
# ThrustCurve.org snapshot with ThrustCurve.org's own code, and fails unless the index agrees),
# and `corrections.py --check` (#1583: on sources built from the installed release, 1.13.0, the
# whole flights' correction to RocketPy's equations tells a source carrying it from one that
# doesn't, stops on one carrying part of it, and flies the release with all three edits), and
# `tip_off.py --stays-on-rail` (#1585: the tip-off oracle fails a flight that never leaves the rail),
# and `asymmetry.py --check` (M1.14f1, ADR-497: RocketPy flies two rockets a little off again, and
# their committed flights reproduce).
# `mapleaf/flights.py --check` (M1.14b8, ADR-378: MAPLEAF, in its own environment `refs/venv-mapleaf`,
# flies the three public designs again and its committed flights reproduce), and `motor-catalog
# --check` (with the raw snapshot under refs/; see step validate).
# The checks run side by side, each a lane of `scripts/lanes.sh` (#700). Each reads its own files,
# and the four that write anything write what no other lane touches: `ghost --check` its
# target/ghost-files/, `ork-cli --check` its target/ork-cli/, `python-tests.sh --refs` the release
# build, target/wheels/, target/python-envs/ and refs/surfaces/, and `evidence --samples` the tests
# it builds through cargo, whose lock only makes another cargo run wait. So the step takes as long as
# its longest check (`logs --check`), 207 s against 474 to 489 s one after another (2026-11-14).
# xtask is built once first. A failed lane fails the step, and the step's log holds each lane's
# output whole, in this order, with the failed lanes named last (`cargo test -p xtask lanes`). Each
# run's lane logs are in a folder of its own under target/gate/lanes/.
# Step validate runs `tip-off-model --check` as CI does (M1.14b9, ADR-358: HPR Sim's tip-off phase
# on the committed RocketPy reference `tip-off --check` holds, flown again and held to the
# committed report and to ADR-357's bars; it needs nothing under refs/), and `asymmetries --check`
# (M1.14f1, ADR-497: RocketPy's example rockets flown again with each small build error, held to the
# committed report and to its bars).
# Step validate runs `large-angles --check` as CI does (M1.14e, ADR-494: the same flights with and
# without the fins' curve at large angles, and both scored on the committed wind-tunnel points).
# Step validate runs `motor-catalog --check` as CI does, and with the raw snapshot under refs/ it
# also holds the committed records and files to it. It runs that in the dev profile, where CI runs it
# optimized. Of the flight censuses (ADR-149, amended), which run whole each night, it runs the
# synthetic flights' and two logs' slices (M0.16a1: every 21st flight of each set, held line for line
# to the committed `.slice.json` and to the census's rules for one flight), as CI does on every pull
# request, and the fit's slice (M0.16a2: every 21st fit of each run, the calibration set's among
# them, held line for line to the committed `.slice.json`, and those of sets A and B to the
# report's rules for one fit; the whole report and its shares only `fit --check` holds exactly),
# in the optimized build that writes the fit's report, as CI does in every word on every pull
# request. The synthetic census's slice runs in the optimized build too, where that census is written
# (ADR-372); the dev profile writes the other reports. So this checks that what's committed is what
# each writes, byte for byte.
# The default run leaves validate out (from 2026-12-19), as it leaves out `examples`: CI runs each
# of its checks on every pull request but one that changes research notes alone, the slices on
# five platforms, and main requires those jobs. Here, from 2026-12-05 to 12-19, it ran 146 times,
# 24.3 hours in all, and failed once. Until 12-19 it left the default run only when a branch
# changed prose none of its checks reads. Name it to run it (`scripts/gate.sh validate`), or set
# GATE_VALIDATE=1; a run that leaves it out still counts as a full run. With the raw motor snapshot
# under refs/, `motor-catalog --check` also holds the committed records and files to it, which CI
# can't do, so step refs runs it as one of its lanes.
# It joins any run that includes `test` (the default set, or a fix's `scripts/gate.sh clippy test`)
# when refs/ is present and the branch changes a physics crate (hpr-aero, hpr-sim, hpr-motor,
# hpr-design, hpr-atmos, hpr-io), the log readers (hpr-flightdata), the logs against the
# simulation (hpr-forensics: `real-flights` and `fixture-flights --check` fly logs from its boost
# cut; #1768 changed only it, so its gate ran without them, and both failed on main), the command
# line (hpr-cli, which `ork-cli --check` runs), the evidence register
# (validation/evidence.toml, whose samples `evidence --samples` checks) or the xtask files that
# split and guard the private collection's halves (`fixture-flights --check`) against origin/main, and
# says so when it can't. Name it to run it
# anyway (`scripts/gate.sh refs`), or set GATE_REFS=0 to leave it out.
# Step evidence (M2.10, ADR-278): `xtask evidence`, the evidence register held to the guide's pages,
# its schema and its report, and each row short of its wanted evidence to an open `needs-sample`
# issue, which it reads with `gh` (CI's `evidence` job runs the same).
# Step pages: the site's page checks alone (`xtask site --no-build`, about 80 s, single runs on
# 2026-10-13). It joins the default run, one naming all its steps, and one naming `site`, when the
# branch changes what it reads (docs/, a Markdown file or xtask's site checks) against origin/main,
# and runs right after fmt. A failing
# pages step stops the run as fmt does: the site step would fail the same way after the code
# steps had run (the site step failed in 21 of its 54 runs from 2026-10-12 to 10-13, about 9
# of them on page checks this step runs). One run reports every page check that fails, each with
# its findings, and ends on a line that names them (a contents page that can't be read leaves the
# parts and openings checks out, and says so); until 2026-12-19 it stopped at the first.
# Name it to run it alone (`scripts/gate.sh pages`), or set GATE_PAGES=0 to leave it out.
# Step site: `xtask site --locked --cache`. It lays out and measures again only the pages whose
# built HTML, or a figure in it, changed since its last passing run (its date of issue left out),
# and reuses that run's results for the rest; every page, with the canaries, when there is no
# usable cache or the checker, Chrome or any built file changed other than a page, a figure only
# the pages naming it show, the search index, api/ and the data files (.toml, .txt) nothing loads
# (the cache is in the checkout's git folder,
# `$(git rev-parse --git-dir)/site-check-cache`, so `cargo clean` keeps it).
# CI's site jobs run without --cache and check every page. On 2026-11-02 (UTC) the whole step
# took 801 s with no cache, 51 s with no page changed, and 92 to 96 s with one page edited (2 of
# the 81 pages checked again).
# The default run leaves site out (ADR-455; from 2026-11-06 it did so only on a branch that changed
# the words of pages alone, ADR-324). CI's site jobs build the site, check its links and check every
# page's layout across its grid of widths on every pull request, and main requires them, so no
# clipping check is lost: only the local run of the same checks goes. Name it to run it
# (`scripts/gate.sh site`), as before taking captures of a change to theme/, or set GATE_SITE=1.
# Step ego (M6.2d2, ADR-152): EGO's 20 runs on Hartmann's six-variable function, each held within
# 1% of the minimum in 250 evaluations (`cargo bench -p fusionspace-hpr-analysis --bench ego_hartmann6`, a
# release build; about 3 minutes on 10 cores, hours in the debug build CI tests with, so CI doesn't
# run it). It joins any run that includes `test` when the branch changes EGO or what it calls
# (crates/hpr-analysis/src/optimize/{ego,cmaes,normal,benchmark}.rs, or the bench) against
# origin/main. Name it to run it anyway (`scripts/gate.sh ego`), or set GATE_EGO=0 to leave it out.
# Extra step, not in the default set: voice (the xtask-voice crate's tests, which build no
# simulator crate), for a change to prose alone: `cargo voice` checks the pages, then this (#1459).
# The report isn't committed; the site's build writes it (#1495).
# Extra step, not in the default set: types (CI's `types` job: the design format's generated
# TypeScript and Python types checked with tsc and mypy, fetched by npx and uvx; about 2 s once
# fetched), for a change to the schema or the generator in xtask/src/format_types.rs.
# Extra step, not in the default set: python (CI's `python` jobs: the Python package's wheel built by
# maturin and its pytest suite run on CPython 3.10 and 3.13, fetched by uv). CI runs it on five
# platforms (not when only research notes change), and main requires those jobs. It joined the runs
# that test from 2026-10-28 (#919) to ADR-455. Name it, or set GATE_PYTHON=1, to run it here.
# Step python-refs: the two tests of that suite that skip on CI's Mac for want of a file under refs/
# (`scripts/python-tests.sh --refs`), on the same two Pythons: each private sample a stated mapping
# or layout reads is the same record from the library, the command and Python, which CI skips on
# every platform, and a public flight's fit, which CI runs on Linux. It is one of refs' lanes, and
# joins a run that tests by itself when the branch changes what they read (any crate, validation/,
# the pins, xtask's log records or that script) and refs isn't running. GATE_PYTHON_REFS=0 leaves
# it out.
# The commands are CI's own (.github/workflows/ci.yml), `--locked` included, so a Cargo.lock that
# needs updating fails here rather than on every CI job. `validate` is `--check`: every case,
# compared with the committed report. Regenerating the report is a separate, deliberate step
# (`cargo xtask validate`, debug build). CI's test job also sets RUSTFLAGS=-D warnings; clippy
# with -D warnings covers that here without rebuilding everything under a second set of flags.
#

set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1

ALL="fmt deny evidence clippy doc wasm quick test"
PHYSICS_CRATES="hpr-aero hpr-sim hpr-motor hpr-design hpr-atmos hpr-io hpr-flightdata hpr-forensics hpr-cli"

# Whether this branch changes a physics crate or the evidence register, committed or not, against
# origin/main. Exit 2 when there is no origin/main to compare with.
touches_physics() {
  local base changed crate
  base=$(git merge-base HEAD origin/main 2>/dev/null) || return 2
  changed=$( { git diff --name-only "$base"; git diff --name-only; git diff --name-only --cached; } 2>/dev/null)
  for crate in $PHYSICS_CRATES; do
    # A here-string, not a pipe: under pipefail, grep -q's early exit fails the pipe on a match.
    grep -q "^crates/$crate/" <<<"$changed" && return 0
  done
  # A sample registered or edited is what `evidence --samples` checks (M2.10, ADR-278).
  grep -qx "validation/evidence.toml" <<<"$changed" && return 0
  # What `ghost --check` reads the real logs with, and flies beside them: CI holds only the invented
  # flights.
  grep -qE "^(validation/oracles/ghost/|validation/fixtures/logs/rocketpy-mappings/|xtask/src/(ghost|flight_residuals)\.rs)" <<<"$changed" && return 0
  # What `fixture-flights --check` holds the held-out half and its guard with (M2.7a, ADR-332),
  # and new flights' predictions (M2.7b, ADR-333), and what it reads, writes and seals: CI has no
  # private collection to run it on.
  grep -qE "^xtask/src/(fixture_flights|collection_boost|collection_errors|predict_first|tip_off_flights|descent_wind|apogee_ranges).rs$" <<<"$changed" && return 0
  # What `descent-wind --check` reads the public GPS tracks and ERA5 files with (M1.14b6): its
  # tables, and the real-flights and predictions tables it takes the flights' sites and hours from.
  grep -qE "^crates/hpr-validate/src/(descent_wind|real_flight|public_predictions).rs$" <<<"$changed" && return 0
  # What `apogee-ranges --check` flies the collection's runs and counts them with (M2.8a, ADR-386):
  # its own counting, the Monte Carlo run and its quantiles, and the random streams.
  grep -qE "^(crates/hpr-validate/src/apogee_ranges|crates/hpr-analysis/src/(montecarlo|statistics)|crates/hpr-core/src/random)\.rs$" <<<"$changed" && return 0
  # What MAPLEAF's flights are flown from and with (M1.14b8, ADR-378): CI has no MAPLEAF to fly.
  grep -qE "^(validation/oracles/mapleaf/|validation/fixtures/flight/mapleaf-|crates/hpr-validate/src/mapleaf\.rs$)" <<<"$changed" && return 0
  # RocketPy's flights of rockets a little off (M1.14f1, ADR-497): CI has no RocketPy to fly them.
  grep -qE "^validation/(oracles/rocketpy/(asymmetry|tip_off|flight|recovery|corrections)\.py|(fixtures/(flight/rocketpy-asymmetries|design/rocketpy-rocket-mass)|designs/rocketpy-[^/]*)\.json)$" <<<"$changed" && return 0
  grep -qE "^validation/reports/(descent-wind\.(md|json)|tip-off-flights\.(md|json)|fixture-flights\.(md|json)|apogee-ranges\.(md|json)|collection-boost\.(md|json)|predictions\.sha256|m2\.7a-flights\.sha256|held-out(-fits)?\.sha256)$" <<<"$changed" && return 0
  return 1
}

# Whether this branch changes the site's pages, as touches_physics tells for the physics crates.
touches_pages() {
  local base changed
  base=$(git merge-base HEAD origin/main 2>/dev/null) || return 2
  # New pages count before they are added, unlike the physics check's files.
  changed=$( { git diff --name-only "$base"; git diff --name-only; git diff --name-only --cached
    git ls-files --others --exclude-standard; } 2>/dev/null)
  grep -qE '^docs/|\.md$|^xtask/src/site|^xtask/voice/src/markdown\.rs' <<<"$changed" && return 0
  return 1
}

# Whether this branch changes what step python-refs reads: any crate, the committed cases, mappings
# and layouts, xtask's writer of the library's records, the pins, or the script that runs the suite.
touches_python_refs() {
  local base changed
  base=$(git merge-base HEAD origin/main 2>/dev/null) || return 2
  changed=$( { git diff --name-only "$base"; git diff --name-only; git diff --name-only --cached
    git ls-files --others --exclude-standard; } 2>/dev/null)
  grep -qE '^crates/|^Cargo\.lock$|^rust-toolchain\.toml$|^validation/|^xtask/src/logs(\.rs|/)|^scripts/python-tests\.sh$' \
    <<<"$changed" && return 0
  return 1
}

# Whether this branch changes EGO or what it calls, as touches_physics tells for the physics crates.
# Path prefixes: the optimizer's module and its parent (bounds, scaling), the bench, the seeded
# random streams every run draws from, and the crate's manifest.
EGO_FILES="crates/hpr-analysis/src/optimize crates/hpr-analysis/benches/ego_hartmann6.rs
crates/hpr-core/src/random.rs crates/hpr-analysis/Cargo.toml"
touches_ego() {
  local base changed file
  base=$(git merge-base HEAD origin/main 2>/dev/null) || return 2
  changed=$( { git diff --name-only "$base"; git diff --name-only; git diff --name-only --cached; } 2>/dev/null)
  for file in $EGO_FILES; do
    grep -q "^$file" <<<"$changed" && return 0
  done
  return 1
}

# The refs/ checks join any run that tests, the default one or one naming `test` (a fix's gate,
# `scripts/gate.sh clippy test`), when a physics crate or the evidence register changed. When they
# should and can't, say why.
# By the count of arguments: for one empty argument, as an unset variable gives, bash 5 reads
# "${*:-$ALL}" as every step, where bash 3.2 names none.
DEFAULT=""; [ "$#" -gt 0 ] || DEFAULT=1
if [ -n "$DEFAULT" ]; then STEPS=" $ALL "; else STEPS=" $* "; fi
# `docs` is quick's older name. The tests are two steps, so naming `test` runs both, quick first
# wherever it was named.
STEPS="${STEPS// docs / quick }"
case "$STEPS" in *" test "*) STEPS="${STEPS// quick / }"; STEPS="${STEPS/ test / quick test }" ;; esac
STEPS="${STEPS# }"; STEPS="${STEPS% }"
[ -n "${STEPS// /}" ] || { echo "no step named" >&2; exit 64; }
# Whether every default step runs: the default run, or one that names them all. Either counts as a
# full run, so either takes the page checks a change needs.
full=1
for s in $ALL; do
  case " $STEPS " in
    *" $s "*) ;;
    *) full=0 ;;
  esac
done
REFS_WHY=""
case " $STEPS " in
  *" refs "*) REFS_WHY="named" ;;
  *" test "*)
    touches_physics; physics=$?
    if [ "$physics" -eq 0 ]; then
      if [ "${GATE_REFS:-1}" = 0 ]; then
        echo "SKIP refs: a physics crate or the evidence register changed, but GATE_REFS=0"
      elif [ ! -d refs ]; then
        echo "SKIP refs: a physics crate or the evidence register changed, but there is no refs/ here (CI can't run it either)"
      else
        STEPS="$STEPS refs"; REFS_WHY="physics"
      fi
    elif [ "$physics" -eq 2 ]; then
      echo "SKIP refs: no origin/main to tell whether a physics crate changed (git fetch origin)"
    fi ;;
esac
# The page checks join a full run and any that builds the site, when what they read changed, right
# after fmt.
case "$full $STEPS " in
  *" pages "*) ;;
  1*|*" site "*)
    touches_pages; pages=$?
    if [ "$pages" -eq 0 ]; then
      if [ "${GATE_PAGES:-1}" = 0 ]; then
        echo "SKIP pages: the pages changed, but GATE_PAGES=0"
      else
        case " $STEPS " in
          *" fmt "*) STEPS=" $STEPS "; STEPS="${STEPS/ fmt / fmt pages }"; STEPS="${STEPS# }"; STEPS="${STEPS% }" ;;
          *) STEPS="pages $STEPS" ;;
        esac
      fi
    elif [ "$pages" -eq 2 ]; then
      echo "SKIP pages: no origin/main to tell whether the pages changed (git fetch origin)"
    fi ;;
esac
# EGO's measurement joins any run that tests, when EGO changed.
case " $STEPS " in
  *" ego "*) ;;
  *" test "*)
    touches_ego; ego=$?
    if [ "$ego" -eq 0 ]; then
      if [ "${GATE_EGO:-1}" = 0 ]; then
        echo "SKIP ego: EGO changed, but GATE_EGO=0"
      else
        STEPS="$STEPS ego"
      fi
    elif [ "$ego" -eq 2 ]; then
      echo "SKIP ego: no origin/main to tell whether EGO changed (git fetch origin)"
    fi ;;
esac
# The Python suite's tests that CI skips join any run that tests, when what they read changed and
# the refs step, which has them as a lane, isn't running.
case " $STEPS " in
  *" python-refs "*|*" refs "*) ;;
  *" test "*)
    touches_python_refs; python=$?
    if [ "$python" -eq 0 ]; then
      if [ "${GATE_PYTHON_REFS:-1}" = 0 ]; then
        echo "SKIP python-refs: what these Python tests read changed, but GATE_PYTHON_REFS=0"
      elif [ ! -d refs/hpr-sim-fixtures ]; then
        echo "SKIP python-refs: what these Python tests read changed, but there is no refs/hpr-sim-fixtures here (CI can't run them all either)"
      else
        STEPS="$STEPS python-refs"
      fi
    elif [ "$python" -eq 2 ]; then
      echo "SKIP python-refs: no origin/main to tell whether what these Python tests read changed (git fetch origin)"
    fi ;;
esac
# What the default run leaves to CI, unless its variable asks for it here (see the header).
if [ -n "$DEFAULT" ]; then
  left=""
  if [ "${GATE_SITE:-0}" = 1 ]; then STEPS="$STEPS site"; else left="$left site"; fi
  if [ "${GATE_VALIDATE:-0}" = 1 ]; then STEPS="$STEPS validate"; else left="$left validate"; fi
  if [ "${GATE_PYTHON:-0}" = 1 ]; then STEPS="$STEPS python"; else left="$left python"; fi
  echo "LEFT TO CI:$left examples slow (name one to run it here)"
fi
TAIL="${GATE_TAIL:-40}"
LOGDIR="target/gate"
XTASK="cargo run --locked --quiet --package xtask --"
NEXTEST="cargo nextest run --workspace --all-features --locked --no-fail-fast --profile gate"
XTASK_TESTS="package(=xtask) | package(=xtask-voice)"

cmd_for() {
  case "$1" in
    fmt) echo "cargo fmt --all --check" ;;
    clippy) echo "cargo clippy --workspace --all-targets --all-features --locked -- -D warnings" ;;
    # xtask's tests, then the rest and the doctests, which nextest doesn't run. All three build the
    # whole workspace with the same features, so one build serves them. Without nextest, cargo test
    # runs every test, the slow ones too.
    quick)
      if cargo nextest --version >/dev/null 2>&1; then
        echo "$NEXTEST -E '$XTASK_TESTS'"
      else
        echo "cargo test --all-features --locked -p xtask -p xtask-voice"
      fi ;;
    test)
      if cargo nextest --version >/dev/null 2>&1; then
        echo "$NEXTEST -E 'not ($XTASK_TESTS)' && cargo test --workspace --all-features --locked --doc"
      else
        echo "cargo test --workspace --all-features --locked --exclude xtask --exclude xtask-voice"
      fi ;;
    # The tests the profile leaves out, and only those.
    slow) echo "$NEXTEST --ignore-default-filter -E 'not default()'" ;;
    doc) echo "env RUSTDOCFLAGS=-D\\ warnings cargo doc --workspace --no-deps --all-features --locked" ;;
    wasm) echo "$XTASK wasm-check --locked" ;;
    validate) echo "$XTASK validate --check && $XTASK tip-off-model --check && $XTASK large-angles --check && $XTASK asymmetries --check && $XTASK synthetic --slice && $XTASK two-logs --slice && cargo run --locked --quiet --package xtask --profile report-check -- fit --slice && $XTASK motor-catalog --check && $XTASK scoreboard --check --against origin/main" ;;
    deny) echo "cargo deny check" ;;
    site) echo "$XTASK site --locked --cache" ;;
    pages) echo "$XTASK site --no-build" ;;
    examples) echo "$XTASK examples --check --locked && $XTASK bindings --c" ;;
    # The voice crate's tests, which build no simulator crate: a prose-only change runs
    # `cargo voice` to check the pages, then this (#1459).
    voice) echo "cargo test --locked -p xtask-voice" ;;
    evidence) echo "$XTASK evidence" ;;
    types) echo "$XTASK format --typecheck" ;;
    python) echo "scripts/python-tests.sh" ;;
    python-refs) echo "scripts/python-tests.sh --refs" ;;
    ego) echo "cargo bench --locked -p fusionspace-hpr-analysis --bench ego_hartmann6" ;;
    refs) echo "cargo build --locked --quiet --package xtask && scripts/lanes.sh '$XTASK ork-flights --check' '$XTASK roll-drev --check' '$XTASK check-cases --check' '$XTASK tip-off --check' '$XTASK ork-flights --library --check' '$XTASK real-flights --check' '$XTASK public-predictions --check' '$XTASK benchmark --cases --check' '$XTASK tip-off-flights --check' '$XTASK descent-wind --check' '$XTASK ghost --check' '$XTASK ork-cli --check' '$XTASK fixture-flights --check' 'cargo run --locked --quiet --package xtask --profile report-check -- apogee-ranges --check' '$XTASK ork-export-flights --check' '$XTASK logs --check' '$XTASK evidence --samples' 'node validation/oracles/thrustcurve/analyze_stats.js --recount' 'refs/venv/bin/python -I validation/oracles/rocketpy/corrections.py --check' 'refs/venv/bin/python -I validation/oracles/rocketpy/tip_off.py --stays-on-rail' 'refs/venv/bin/python -I validation/oracles/rocketpy/asymmetry.py --check' 'refs/venv-mapleaf/bin/python -I validation/oracles/mapleaf/flights.py --check' '$XTASK motor-catalog --check' 'scripts/python-tests.sh --refs'" ;;
    *) return 1 ;;
  esac
}

for step in $STEPS; do
  cmd_for "$step" >/dev/null || { echo "unknown step: $step (known: $ALL pages site validate examples slow refs python-refs python ego voice types docs)" >&2; exit 64; }
done
mkdir -p "$LOGDIR"

# The lines that explain a failure, then the log's last lines. Failures come first, errors next and
# warnings last, so a wall of warnings cannot push a failing test out of the summary. A panic and a
# compiler message keep the lines after them, where an assertion's left and right values and the
# source excerpt are.
why() {
  local log="$1" hits
  hits=$( {
    { grep -nE '^test .* FAILED|^\s+FAIL \[|test result: FAILED|^Diff in |mismatch|not reproduced|does not reproduce' "$log"
      grep -nE -A5 'panicked at' "$log"; } | grep -v '^--$' | sort -n -u
    grep -nE -A5 '^error(\[|:)' "$log" | grep -v '^--$'
    grep -nE -A5 '^warning(\[|:)' "$log" | grep -v '^--$'
  } | awk '!seen[$0]++' | head -n "$TAIL")
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits" | sed 's/^/    /'
    echo "    (up to $TAIL lines of $log: failures, then errors, then warnings; its last lines follow)"
  fi
  tail -n 12 "$log" | sed 's/^/    | /'
}

# The tests that took 30 s or more (two of the profile's slow-timeouts, so that one near 15 s doesn't
# come and go) and that the nextest settings don't name, neither to leave them out nor to say why
# they stay: a note, never a failure, since a loaded machine slows any test.
new_slow() {
  local name
  grep -oE 'SLOW \[> *30\.0+s\].*' "$1" | awk '{print $NF}' | sort -u | while IFS= read -r name; do
    grep -qF -- "$name" .config/nextest.toml && continue
    echo "    over 30 s here, and not named in .config/nextest.toml: $name"
  done
}

failed=""
times=""
# The steps whose failure skips the slow steps after it (see the header): the code steps, whose
# failure skips the site too, and the quick checks.
CODE_STEPS=" clippy doc wasm quick test "
EARLY_STEPS="$CODE_STEPS deny evidence site "
SLOW_STEPS=" validate examples slow refs python-refs ego python "
code_failed=""
early_failed=""
quick_failed=""
skipped=""
# The tree as the run found it, for the history line below: HEAD, and whether anything differed
# from it, untracked files included.
head=$(git rev-parse HEAD 2>/dev/null)
dirty=0; [ -z "$(git status --porcelain 2>/dev/null)" ] || dirty=1
start_all=$(date +%s)
for step in $STEPS; do
  why_skip=""
  [ -n "$early_failed" ] && [[ "$SLOW_STEPS" == *" $step "* ]] && why_skip=$early_failed
  [ -n "$code_failed" ] && [ "$step" = site ] && why_skip=$code_failed
  [ -n "$quick_failed" ] && [ "$step" = test ] && why_skip=quick
  if [ -n "$why_skip" ]; then
    echo "SKIP $step: $why_skip failed; fix it, then run the gate again"
    skipped="$skipped $step"
    continue
  fi
  cmd=$(cmd_for "$step")
  log="$LOGDIR/$step.log"
  t0=$(date +%s)
  eval "$cmd" > "$log" 2>&1
  rc=$?
  dt=$(( $(date +%s) - t0 ))
  times="$times $step=${dt}$([ "$rc" -eq 0 ] || echo :FAIL)"
  if [ "$rc" -eq 0 ]; then
    extra=""
    if [[ " quick test slow " == *" $step "* ]]; then
      nextest=$(grep -oE '[0-9]+ tests run: [0-9]+ passed' "$log" | tail -1)
      suites=$(grep -cE '^test result: ok' "$log")
      extra=": ${nextest:-no nextest}"
      [ "$suites" -gt 0 ] && extra="$extra, $suites suites ok"
    fi
    if [ "$step" = refs ]; then
      [ "$REFS_WHY" = physics ] && extra=": a physics crate or the evidence register changed, so the refs/ checks ran"
      [ "$REFS_WHY" = named ] && extra=": the refs/ checks"
    fi
    echo "PASS $step (${dt}s)$extra"
    [[ " quick test " == *" $step "* ]] && new_slow "$log"
  else
    echo "FAIL $step (${dt}s, exit $rc): $cmd"
    why "$log"
    failed="$failed $step"
    [ "$step" = quick ] && quick_failed=1
    [[ "$CODE_STEPS" == *" $step "* ]] && [ -z "$code_failed" ] && code_failed=$step
    [[ "$EARLY_STEPS" == *" $step "* ]] && [ -z "$early_failed" ] && early_failed=$step
    if [ "$step" = fmt ] && [ "$STEPS" != fmt ]; then
      echo "    run \`cargo fmt --all\`, then the gate again: the other steps would check code it changes"
      break
    fi
    if [ "$step" = pages ] && [ "$STEPS" != pages ]; then
      echo "    fix the pages, then the gate again: the site step would fail the same way"
      break
    fi
  fi
done
total=$(( $(date +%s) - start_all ))
# One line a run in the git directory, where `cargo clean` can't reach it, so gate times and failed
# runs can be compared across weeks: UTC time, HEAD, whether the tree had changes, whether every
# default step ran, the result, the seconds, and each step's seconds (`:FAIL` marks a failed one),
# (rows from before ADR-455 may end in `site-left`, or before 2026-12-19 in `validate-left`: a prose
# rule had left that step out of a run that otherwise ran it).
history="${HPR_GATE_HISTORY:-}"
if [ -z "$history" ] && gitdir=$(git rev-parse --git-common-dir 2>/dev/null); then
  history="$gitdir/gate-history.tsv"
fi
if [ -n "$history" ]; then
  { printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$head" "$dirty" "$full" \
      "$([ -n "$failed" ] && echo FAIL || echo PASS)" "$total" "${times# }" >> "$history"; } 2>/dev/null || true
fi
if [ -n "$failed" ]; then
  # Each failed step's last line again, just above the verdict, so a look at only the end of
  # the output still says what to fix: the voice check ends on the pages over and the command
  # that lists their long sentences, the digits check on its count.
  for step in $failed; do
    last=$(grep -v '^[[:space:]]*$' "$LOGDIR/$step.log" 2>/dev/null | tail -n 1 | cut -c 1-600)
    [ -n "$last" ] && echo "  $step: $last (all of it: $LOGDIR/$step.log)"
  done
  echo "GATE FAILED in ${total}s:$failed${skipped:+ (skipped:$skipped)}"
  exit 1
fi
echo "GATE PASSED in ${total}s ($STEPS)"
