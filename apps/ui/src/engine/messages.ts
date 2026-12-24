// What the page and the web engine's worker say to each other.
import type { Launch, Problem } from './types';

export type Ask =
  | { ask: 'start' }
  | { ask: 'open'; name: string; bytes: Uint8Array }
  | { ask: 'drawing'; document: number; configuration: string | null }
  | { ask: 'fly'; document: number; configuration: string; launch: Launch }
  | { ask: 'ranges'; document: number; configuration: string; launch: Launch }
  | { ask: 'stop' };

export type Question = Ask & { id: number };

export type Answer =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: false; problem: Problem }
  /** Not the answer yet: how many scattered flights are done. */
  | { id: number; done: number };
