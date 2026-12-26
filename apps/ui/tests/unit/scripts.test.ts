import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { expect, test } from 'vitest';
// @ts-expect-error a script, with no types of its own
import { typescript } from '../../scripts/types.mjs';

const ui = join(import.meta.dirname, '../..');
const licenses = (...args: string[]) =>
  execFileSync(process.execPath, ['scripts/licenses.mjs', ...args], { cwd: ui, encoding: 'utf8', stdio: 'pipe' });

test('every npm package is under a license the list allows', () => {
  expect(licenses()).toMatch(/^\d{2,} npm packages/);
});

test.each([
  ['a copyleft package', { license: 'GPL-3.0-only' }, /planted 1\.0\.0: GPL-3\.0-only/],
  ['a second one under the Mozilla license', { license: 'MPL-2.0' }, /planted 1\.0\.0: MPL-2\.0/],
  ['one half allowed', { license: '(MIT AND LGPL-3.0)' }, /planted/],
  ['one that states none', {}, /no license stated/],
  ['one from elsewhere', { license: 'MIT', resolved: 'git+ssh://git@example.org/a.git' }, /not from npm/],
])('the check refuses %s', (_, about, says) => {
  const lock = JSON.parse(readFileSync(join(ui, 'package-lock.json'), 'utf8'));
  lock.packages['node_modules/planted'] = {
    version: '1.0.0',
    resolved: 'https://registry.npmjs.org/planted/-/planted-1.0.0.tgz',
    ...about,
  };
  const file = join(mkdtempSync(join(tmpdir(), 'lock-')), 'package-lock.json');
  writeFileSync(file, JSON.stringify(lock));
  expect(() => licenses('--lock', file)).toThrow(says);
});

test('the engine is built here on the same crates, to the version, as `hpr` is', () => {
  const read = (path: string) =>
    readFileSync(join(ui, '../..', path), 'utf8').split('[[package]]').slice(1).map((entry) => ({
      name: /name = "(.+)"/.exec(entry)![1]!,
      version: /version = "(.+)"/.exec(entry)![1]!,
      needs: [...(/dependencies = \[([^\]]*)\]/.exec(entry)?.[1] ?? '').matchAll(/"([^" ]+)(?: ([^" ]+))?"/g)],
    }));
  const [ours, theirs] = [read('apps/Cargo.lock'), read('Cargo.lock')];
  // What `hpr` pulls in here: the root's lock file also holds its tests' own crates.
  const used = new Map([['fusionspace-hpr', ours.find(({ name }) => name === 'fusionspace-hpr')!]]);
  for (const { needs } of used.values()) {
    for (const [, name, version] of needs) {
      const crate = ours.find((each) => each.name === name && (!version || each.version === version))!;
      used.set(`${name} ${crate.version}`, crate);
    }
  }
  expect(used.size).toBeGreaterThan(40);
  const there = new Set(theirs.map(({ name, version }) => `${name} ${version}`));
  const other = [...used.values()].map(({ name, version }) => `${name} ${version}`).filter((it) => !there.has(it));
  // `libc` only declares the system's functions; the window's crates ask for a newer one.
  expect(other.filter((it) => !it.startsWith('libc '))).toEqual([]);
});

test('every icon is a drawing in the text’s color, whole in its box', () => {
  const icons = readdirSync(join(ui, 'src/icons'));
  expect(icons.length).toBeGreaterThan(5);
  for (const file of icons) {
    const drawing = readFileSync(join(ui, 'src/icons', file), 'utf8');
    expect(drawing, file).toMatch(/^<svg [^>]*viewBox="0 0 24 24"[^>]*stroke="currentColor"/);
    for (const [, color] of drawing.matchAll(/(?:fill|stroke)="([^"]*)"/g)) {
      expect(['none', 'currentColor'], file).toContain(color);
    }
    expect(drawing, file).not.toMatch(/<(text|style|image|use|script)|url\(|transform=/);
    // The points of a path in absolute commands, curves’ handles too, half a stroke inside the box.
    for (const [, path] of drawing.matchAll(/ d="([^"]*)"/g)) {
      if (/[a-zHVAST]/.test(path!.replaceAll('Z', ''))) continue;
      for (const at of path!.match(/-?[\d.]+/g)!.map(Number)) {
        expect(at, file).toBeGreaterThanOrEqual(0.75);
        expect(at, file).toBeLessThanOrEqual(23.25);
      }
    }
  }
});

const PINNED = '9e066997c47a86baebfbb30a23c7ca73aeb194f7';
const design = join(ui, '../../refs/fusionspace-design');

// Where the design system is checked out, as `cargo xtask refs fetch fusionspace-design` does.
test.skipIf(!existsSync(design))('the tokens and the icons are the product system’s, unchanged', () => {
  const theirs = (path: string) =>
    execFileSync('git', ['-C', design, 'show', `${PINNED}:product/${path}`], { encoding: 'utf8' });
  expect(readFileSync(join(ui, 'src/tokens.css'), 'utf8')).toBe(theirs('tokens/fusionspace-ui.css'));
  const icons = readdirSync(join(ui, 'src/icons')).filter((file) => file !== 'tube.svg');
  expect(icons.length).toBeGreaterThan(5);
  for (const file of icons) {
    expect(readFileSync(join(ui, 'src/icons', file), 'utf8'), file).toBe(theirs(`icons/${file}`));
  }
});

test('types are written from a schema, and an unknown kind stops it', () => {
  const schema = {
    type: 'object',
    properties: { a: { type: ['number', 'null'], description: 'One\n[`b`](c).' }, s: { $ref: '#/$defs/S' },
      m: { type: ['object', 'null'], additionalProperties: { type: 'array', items: { type: 'number' } } } },
    required: ['a'],
    $defs: { S: { oneOf: [{ type: 'object', properties: { is: { type: 'string', const: 'x' } }, required: ['is'] }] } },
  };
  const text: string = typescript({ T: schema });
  expect(text).toContain('  /** One `b`. */\n  a: number | null;\n  s?: S;\n  m?: Record<string, number[]> | null;\n');
  expect(text).toContain('export type S = {\n  is: "x";\n};');
  expect(() => typescript({ T: { type: 'object', properties: { a: { not: {} } } } })).toThrow('not');
});
