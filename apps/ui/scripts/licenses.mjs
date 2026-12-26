// Holds every npm package in package-lock.json to the licenses cargo-deny allows the Rust ones
// (`apps/deny.toml`), with the exceptions of ADR-456 by name. `npm run licenses`; `--lock FILE`
// reads another lock file, which its test uses to see it refuse one.
import { readFileSync } from 'node:fs';

const here = (path) => new URL(path, import.meta.url);
const argument = process.argv.indexOf('--lock');
const lock = JSON.parse(readFileSync(argument > 0 ? process.argv[argument + 1] : here('../package-lock.json'), 'utf8'));

const deny = readFileSync(here('../../deny.toml'), 'utf8');
const list = /\nallow = \[([^\]]*)\]/.exec(deny)?.[1] ?? '';
const allowed = new Set([...list.matchAll(/"([^"]+)"/g)].map(([, name]) => name));
if (allowed.size < 5) throw new Error('no allow list in apps/deny.toml');

// Build and test tools under the Mozilla Public License 2.0. Neither is in what ships.
const exceptions = [/^lightningcss(-[a-z0-9-]+)?$/, /^axe-core$/, /^@axe-core\/playwright$/];

/** Whether an SPDX expression can be met from the allow list: every AND, any OR. */
function met(expression) {
  const bare = expression.trim();
  const inside = /^\(([^()]*)\)$/.exec(bare)?.[1] ?? bare;
  if (inside.includes('(')) return false;
  if (/ OR /.test(inside)) return inside.split(' OR ').some(met);
  return inside.split(' AND ').every((name) => allowed.has(name.trim()));
}

const refused = [];
let checked = 0;
for (const [path, about] of Object.entries(lock.packages)) {
  if (!path) continue;
  checked += 1;
  const name = path.split('node_modules/').at(-1);
  const license = typeof about.license === 'string' ? about.license : '';
  const excepted = license === 'MPL-2.0' && exceptions.some((pattern) => pattern.test(name));
  if (!excepted && !met(license)) refused.push(`${name} ${about.version}: ${license || 'no license stated'}`);
  if (!about.resolved?.startsWith('https://registry.npmjs.org/')) refused.push(`${name}: not from npm's registry`);
}
if (checked === 0) throw new Error('the lock file names no package');
if (refused.length > 0) {
  console.error(`Not allowed (ADR-456 decision 4):\n${refused.map((line) => `  ${line}`).join('\n')}`);
  process.exit(1);
}
console.log(`${checked} npm packages, each under a license apps/deny.toml allows`);
