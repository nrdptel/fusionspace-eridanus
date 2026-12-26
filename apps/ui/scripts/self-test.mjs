// Runs the built program's own self-test six times and holds ADR-456's budgets:
// `node scripts/self-test.mjs PROGRAM [DOWNLOAD...]`. The first launch has 10 s to show an apogee.
// The five after it have 2 s, by their median: on a machine whose web view had never run, some of
// the launches just after the first were slow too. Each is timed from before the program is started.
// `BLANK_WINDOW` names the program of `desktop/examples/blank-window.rs`, timed beside the app: a
// machine too slow for those times is reported as missing them, and passes only within the limits of
// `budgets.mjs` (ADR-465 decision 11). A download has 30 MB, an AppImage 100.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { judge, median } from './budgets.mjs';

const [program, ...downloads] = process.argv.slice(2);
if (!program) throw new Error('usage: self-test.mjs PROGRAM [DOWNLOAD...]');
const failures = [];
const folder = mkdtempSync(join(tmpdir(), 'self-test-'));

// A file of the user's, and the same file cut short: dropped on the window after the example. The
// apogee is `hpr sim`'s for it.
const FLOWN = 'history-flights/mach-probe.ork';
const APOGEE = /^2,031\sm AGL$/;
const flown = join(import.meta.dirname, '../../../validation/fixtures/ork', FLOWN);
const damaged = join(folder, 'damaged.ork');
writeFileSync(damaged, readFileSync(flown).subarray(0, 900));

/** How long the blank window took to draw its page, in milliseconds. */
function blankWindow() {
  const started = Date.now();
  const { stdout, stderr } = spawnSync(process.env.BLANK_WINDOW, [join(folder, 'blank')], {
    encoding: 'utf8',
    timeout: 120_000,
  });
  const drawn = Number.parseInt(stdout, 10);
  if (Number.isFinite(drawn)) return drawn - started;
  failures.push(`the blank window gave no time: ${stderr?.trim()}`);
  return Infinity;
}

let first = { apogee: Infinity, page: Infinity };
const later = [];
const blank = [];
for (const launch of ['first', 'second', 'third', 'fourth', 'fifth', 'sixth']) {
  const file = join(folder, `${launch}.json`);
  const started = Date.now();
  const { status, signal, stderr } = spawnSync(program, ['--self-test', file, flown, damaged], {
    encoding: 'utf8',
    timeout: 120_000,
  });
  // After the first launch of each, so neither is timed on a web view that has never run.
  if (process.env.BLANK_WINDOW) {
    const drawn = blankWindow();
    if (launch === 'first') console.log(`a blank window's first launch, after the app's: ${drawn} ms`);
    else blank.push(drawn);
  }
  let report;
  try {
    report = JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    if (launch !== 'first') later.push(Infinity);
    failures.push(`the ${launch} launch wrote no report (exit ${status ?? signal}): ${stderr.trim()}`);
    continue;
  }
  const { seen } = report;
  // No apogee is no launch time: it counts as over any budget.
  const apogeeMs = seen?.apogeeAtMs ? Math.round(seen.apogeeAtMs - started) : Infinity;
  if (launch !== 'first') {
    later.push(apogeeMs);
  } else {
    const page = seen?.steps.find(([step]) => step === 'page')?.[1];
    first = { apogee: apogeeMs, page: page ? Math.round(page - started) : Infinity };
  }
  console.log(`${launch} launch: apogee after ${apogeeMs} ms, everything after ${report.ready_ms} ms`);
  const steps = [['began', report.began_at_ms], ['window', report.window_at_ms], ...(seen?.steps ?? [])];
  console.log(`  ${steps.map(([step, at]) => `${step} ${Math.round(at - started)}`).join(', ')} ms`);
  if (launch === 'first') console.log(JSON.stringify(report, null, 2));
  const [opened, refused] = seen?.dropped ?? [];
  if (!opened || opened.refused || !APOGEE.test(opened.apogeeShown)) {
    failures.push(`${FLOWN} dropped on the window showed ${JSON.stringify(opened)}`);
  }
  const kept = refused?.design === opened?.design && refused?.apogeeShown === opened?.apogeeShown;
  if (!refused?.refused.includes('Can’t open damaged.ork') || !kept) {
    failures.push(`a file cut short, dropped on the window, showed ${JSON.stringify(refused)}`);
  }
  if (!report.passed || status !== 0) failures.push(...report.failures, `exit ${status}`);
}
console.log(`the five launches after the first: ${later.join(', ')} ms, median ${median(later)}`);
if (blank.length > 0) {
  console.log(`a blank window beside each: ${blank.join(', ')} ms, median ${median(blank)}`);
}
const launches = judge({ first, later, blank });
failures.push(...launches.failures);
// On CI's page for the run, and not only in the log.
const note = process.env.GITHUB_ACTIONS ? '::warning title=A launch time was missed::' : 'Missed: ';
for (const missed of launches.missed) console.log(note + missed);
for (const download of downloads) {
  const megabytes = statSync(download).size / 1e6;
  const budget = download.endsWith('.AppImage') ? 100 : 30;
  console.log(`${basename(download)}: ${megabytes.toFixed(1)} MB of ${budget}`);
  if (megabytes > budget) failures.push(`${basename(download)} is over ${budget} MB`);
}
if (failures.length > 0) {
  console.error(failures.join('\n'));
  process.exit(1);
}
