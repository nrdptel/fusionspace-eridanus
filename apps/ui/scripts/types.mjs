// Writes src/engine/types.ts from the engine's own types: `npm run types SCHEMA.json`, the schema
// being what `cargo run -p fusionspace-app-engine --example schema` prints. With `--check` after
// it, writes nothing and fails where the file would change. It fails on any keyword it doesn't
// know, so a new kind of type can't come through half written.
import { readFileSync, writeFileSync } from 'node:fs';

const NOTED = ['$schema', 'title', 'description', 'default', 'format', 'minimum', 'maximum'];

/** The name a `$ref` points at. */
const named = (ref) => ref.replace('#/$defs/', '');

function known(node, keywords) {
  for (const key of Object.keys(node)) {
    if (!NOTED.includes(key) && !keywords.includes(key)) {
      throw new Error(`a \`${key}\` this can’t write: ${JSON.stringify(node).slice(0, 200)}`);
    }
  }
}

function doc(node, indent) {
  if (!node.description) return '';
  // Rust's own links and paths mean nothing here.
  const text = node.description
    .replace(/\[(`[^`]*`)\](\([^)]*\))?/g, '$1')
    .replace(/\s*\n\s*/g, ' ')
    .replaceAll('*/', '* /');
  return `${indent}/** ${text} */\n`;
}

function type(node, indent = '') {
  if ('const' in node) {
    known(node, ['const', 'type']);
    return JSON.stringify(node.const);
  }
  if (node.enum) {
    known(node, ['enum', 'type']);
    return node.enum.map((value) => JSON.stringify(value)).join(' | ');
  }
  for (const any of ['oneOf', 'anyOf']) {
    if (!node[any]) continue;
    known(node, [any]);
    return node[any].map((one) => type(one, indent)).join(' | ');
  }
  if (node.$ref) {
    known(node, ['$ref', 'type', 'properties', 'required']);
    const own = node.properties ? ` & ${fields(node, indent)}` : '';
    return named(node.$ref) + own;
  }
  const kinds = [node.type].flat();
  return kinds.map((kind) => single(node, kind, indent)).join(' | ');
}

function single(node, kind, indent) {
  switch (kind) {
    case 'number':
    case 'integer':
    case 'boolean':
    case 'string':
      known(node, ['type']);
      return kind === 'integer' ? 'number' : kind;
    case 'array':
      known(node, ['type', 'items', 'prefixItems', 'minItems', 'maxItems']);
      return array(node, indent);
    case 'object':
      known(node, ['type', 'properties', 'required', 'additionalProperties']);
      if (node.properties) return fields(node, indent);
      return `Record<string, ${type(node.additionalProperties, indent)}>`;
    case 'null':
      // Beside another kind, whose keywords are checked with it.
      if (node.type === 'null') known(node, ['type']);
      return kind;
    default:
      throw new Error(`a type this can’t write: ${JSON.stringify(node).slice(0, 200)}`);
  }
}

function array(node, indent) {
  if (node.prefixItems) return `[${node.prefixItems.map((one) => type(one, indent)).join(', ')}]`;
  const of = type(node.items, indent);
  if (node.minItems > 0 && node.minItems === node.maxItems) {
    return `[${Array.from({ length: node.minItems }, () => of).join(', ')}]`;
  }
  return /^\w+$/.test(of) ? `${of}[]` : `(${of})[]`;
}

function fields(node, indent) {
  const inner = `${indent}  `;
  const required = new Set(node.required ?? []);
  const lines = Object.entries(node.properties).map(
    ([key, value]) =>
      `${doc(value, inner)}${inner}${key}${required.has(key) ? '' : '?'}: ${type(value, inner)};\n`,
  );
  return `{\n${lines.join('')}${indent}}`;
}

/** TypeScript for the schemas in `all`, a map from each root's name to its schema. */
export function typescript(all) {
  const types = new Map();
  for (const [root, schema] of Object.entries(all)) {
    const { $defs = {}, ...own } = schema;
    for (const [name, node] of [...Object.entries($defs), [root, own]]) {
      const text = `${doc(node, '')}export type ${name} = ${type(node)};\n`;
      if (types.has(name) && types.get(name) !== text) throw new Error(`two types called ${name}`);
      types.set(name, text);
    }
  }
  const banner =
    '// Written by `npm run types` from the Rust types in `apps/engine`: change those, then run it again.\n';
  return [banner, ...[...types].sort(([a], [b]) => (a < b ? -1 : 1)).map(([, text]) => text)].join('\n');
}

if (process.argv[1] === import.meta.filename) {
  const [file, check] = process.argv.slice(2);
  const target = new URL('../src/engine/types.ts', import.meta.url);
  const text = typescript(JSON.parse(readFileSync(file, 'utf8')));
  if (check !== '--check') {
    writeFileSync(target, text);
  } else if (readFileSync(target, 'utf8') !== text) {
    console.error('src/engine/types.ts is not what the engine says: run `npm run types`.');
    process.exit(1);
  }
}
