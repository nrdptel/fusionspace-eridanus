// What the interface asks of the engine, whichever way it runs: `native.ts` in the desktop window,
// `web.ts` in a browser. `contract.ts` holds both to one set of answers (ADR-456 decision 3).
import type { ApogeeRanges, Drawing, Flown, Launch, Opened, Problem } from './types';
import type { Units } from '../units';

export type Theme = 'system' | 'light' | 'dark' | 'field';

export interface Preferences {
  units: Units;
  theme: Theme;
}

/** A file opened lately. The page never sees its whole path. */
export interface RecentFile {
  name: string;
  folder: string;
}

export interface Start {
  version: string;
  preferences: Preferences;
  recent: RecentFile[];
  /** `hpr sim`'s own launch, which every flight starts from until the flight screen can change it. */
  launch: Launch;
  /** Whether a file named on the command line is waiting to be opened. */
  waiting: boolean;
  selfTest: boolean;
}

/** An open design. Later questions carry its number, so an answer about an older one is dropped. */
export interface Document {
  id: number;
  opened: Opened;
  recent: RecentFile[];
}

export type Source =
  | { from: 'dialog' }
  | { from: 'recent'; index: number; name: string }
  /** The file dropped on the window, or named on the command line. */
  | { from: 'waiting' }
  | { from: 'example' };

export type Drag = 'over' | 'left' | 'dropped';

export interface Engine {
  readonly desktop: boolean;
  start(): Promise<Start>;
  /** Opens a design: `null` when the user chose none. The one before stays open if it fails. */
  open(source: Source): Promise<Document | null>;
  drawing(document: number, configuration: string | null): Promise<Drawing>;
  fly(document: number, configuration: string, launch: Launch): Promise<Flown>;
  /** Flies the scattered flights, telling `progress` how many of the thousand are done. */
  ranges(
    document: number,
    configuration: string,
    launch: Launch,
    progress: (done: number) => void,
  ): Promise<ApogeeRanges>;
  stopRanges(): void;
  savePreferences(preferences: Preferences): void;
  /** Calls `act` with the id of each menu item chosen. */
  onMenu(act: (id: string) => void): void;
  /** Calls `act` as a file is dragged over the window, away, or dropped. */
  onDrag(act: (drag: Drag) => void): void;
}

/** What went wrong, from anything thrown: the engine's own three parts where it gave them. */
export function problem(thrown: unknown): Problem {
  if (typeof thrown === 'object' && thrown !== null && 'what' in thrown && 'why' in thrown) {
    return { fix: '', ...(thrown as Partial<Problem>) } as Problem;
  }
  const why = thrown instanceof Error ? thrown.message : String(thrown);
  return {
    what: 'The app hit a fault of its own',
    why: why.replace(/\.$/, ''),
    fix: 'Your file is unchanged. Close the app and open it again. If it happens again, please report it.',
  };
}

/** What an answer nobody waits for any more says, as the shell's `stopped` does. */
export const STOPPED: Problem = {
  what: 'Stopped',
  why: 'another design or flight took its place',
  fix: '',
};

/** Whether a problem only says that something newer took this one's place. */
export function replaced(found: Problem): boolean {
  return found.what === STOPPED.what;
}
