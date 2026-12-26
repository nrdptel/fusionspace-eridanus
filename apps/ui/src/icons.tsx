// The product system's icons, its own files unchanged (THIRD-PARTY-NOTICES.md), the few this app
// uses, and `tube.svg`, drawn here on the same grid because the system has none. Each stands beside
// its word, so a screen reader skips it.
const FILES = import.meta.glob<string>('./icons/*.svg', { query: '?raw', import: 'default', eager: true });

export type IconName =
  | 'rocket' | 'nose-cone' | 'tube' | 'fin' | 'motor' | 'parachute' | 'mass' | 'more' | 'caution' | 'close';

const KINDS: Record<string, IconName> = {
  stage: 'rocket',
  nose_cone: 'nose-cone',
  body_tube: 'tube',
  inner_tube: 'tube',
  fin_set: 'fin',
  tube_fin_set: 'fin',
  motor: 'motor',
  parachute: 'parachute',
  mass_component: 'mass',
};

/** The icon for a part's kind. */
export function iconFor(kind: string): IconName {
  return KINDS[kind] ?? 'more';
}

export function Icon({ name }: { name: IconName }) {
  // Built in from the app's own files, so nothing a design holds ever reaches this.
  return <span className="icon" aria-hidden="true" dangerouslySetInnerHTML={{ __html: FILES[`./icons/${name}.svg`]! }} />;
}
