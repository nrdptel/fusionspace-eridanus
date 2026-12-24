// Runs the built program's own self-test twice and holds ADR-456's budgets:
// `node scripts/self-test.mjs PROGRAM [DOWNLOAD...]`. The first launch has 10 s to show an apogee and
// the second 2 s, timed from before the program is started; a download has 30 MB, an AppImage 100.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';

const [program, ...downloads] = process.argv.slice(2);
if (!program) throw new Error('usage: self-test.mjs PROGRAM [DOWNLOAD...]');
const failures = [];
const folder = mkdtempSync(join(tmpdir(), 'self-test-'));

for (const [launch, budgetMs] of [['first', 10_000], ['second', 2_000]]) {
  const file = join(folder, `${launch}.json`);
  const started = Date.now();
  const { status, signal, stderr } = spawnSync(program, ['--self-test', file], {
    encoding: 'utf8',
    timeout: 120_000,
  });
  let report;
  try {
    report = JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    failures.push(`the ${launch} launch wrote no report (exit ${status ?? signal}): ${stderr.trim()}`);
    continue;
  }
  const { seen } = report;
  const apogeeMs = seen ? Math.round(seen.apogeeAtMs - started) : null;
  console.log(`${launch} launch: apogee after ${apogeeMs} ms, everything after ${report.ready_ms} ms`);
  const steps = [['began', report.began_at_ms], ['window', report.window_at_ms], ...(seen?.steps ?? [])];
  console.log(`  ${steps.map(([step, at]) => `${step} ${Math.round(at - started)}`).join(', ')} ms`);
  if (launch === 'first') console.log(JSON.stringify(report, null, 2));
  if (!report.passed || status !== 0) failures.push(...report.failures, `exit ${status}`);
  if (apogeeMs === null || apogeeMs > budgetMs) {
    failures.push(`the ${launch} launch showed an apogee after ${apogeeMs} ms, over its ${budgetMs}`);
  }
}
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
