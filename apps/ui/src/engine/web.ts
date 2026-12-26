// The engine in a browser: the same crate as WebAssembly, in a worker. Files are the ones the user
// hands the page; nothing is sent anywhere.
import example from '../../../../validation/fixtures/ork/guides/level-1.ork?url';
import type { Ask, Answer, Question } from './messages';
import { STOPPED, type Document, type Engine, type Preferences, type Start } from './engine';

const PREFERENCES = 'preferences';

export function web(): Engine {
  const worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
  const waiting = new Map<
    number,
    { resolve(value: unknown): void; reject(why: unknown): void; progress?(done: number): void }
  >();
  let last = 0;
  let dropped: File | null = null;

  worker.onmessage = ({ data }: MessageEvent<Answer>) => {
    const question = waiting.get(data.id);
    if (!question) return;
    if ('done' in data) return question.progress?.(data.done);
    waiting.delete(data.id);
    if (data.ok) question.resolve(data.value);
    else question.reject(data.problem);
  };
  // The module didn't load, or the worker died: every question still open fails, and says so.
  worker.onerror = (event) => {
    const why = new Error(event.message || 'the engine didn’t load');
    for (const question of waiting.values()) question.reject(why);
    waiting.clear();
  };

  const ask = <T>(question: Ask, progress?: (done: number) => void) =>
    new Promise<T>((resolve, reject) => {
      const id = ++last;
      waiting.set(id, { resolve: resolve as (value: unknown) => void, reject, progress });
      worker.postMessage({ ...question, id } satisfies Question);
    });

  let reading = 0;
  const read = async (name: string, coming: Promise<ArrayBuffer>): Promise<Document> => {
    const mine = ++reading;
    const bytes = new Uint8Array(await coming);
    // Another file was chosen while this one was read: that one is wanted now.
    if (mine !== reading) throw STOPPED;
    return { recent: [], ...(await ask<Omit<Document, 'recent'>>({ ask: 'open', name, bytes })) };
  };

  return {
    desktop: false,
    async start() {
      const start = await ask<Pick<Start, 'version' | 'launch'>>({ ask: 'start' });
      return { ...start, preferences: remembered(), recent: [], waiting: false, selfTest: false };
    },
    async open(source) {
      switch (source.from) {
        case 'waiting': {
          const file = dropped;
          dropped = null;
          return file && read(file.name, file.arrayBuffer());
        }
        case 'example':
          return read('level-1.ork', fetch(example).then((answer) => answer.arrayBuffer()));
        case 'dialog': {
          const file = await pick();
          return file && read(file.name, file.arrayBuffer());
        }
        default:
          return null;
      }
    },
    drawing: (document, configuration) => ask({ ask: 'drawing', document, configuration }),
    fly: (document, configuration, launch) =>
      ask({ ask: 'fly', document, configuration, launch }),
    ranges: (document, configuration, launch, progress) =>
      ask({ ask: 'ranges', document, configuration, launch }, progress),
    stopRanges: () => void ask({ ask: 'stop' }),
    savePreferences(preferences) {
      try {
        localStorage.setItem(PREFERENCES, JSON.stringify(preferences));
      } catch {
        // A browser that keeps nothing shows the choice until the page closes.
      }
    },
    onMenu: () => {},
    onDrag(act) {
      const files = (event: DragEvent) => event.dataTransfer?.types.includes('Files');
      let over = 0;
      addEventListener('dragenter', (event) => files(event) && ++over === 1 && act('over'));
      addEventListener('dragleave', (event) => files(event) && --over === 0 && act('left'));
      addEventListener('dragover', (event) => event.preventDefault());
      addEventListener('drop', (event) => {
        event.preventDefault();
        over = 0;
        dropped = event.dataTransfer?.files[0] ?? null;
        act('dropped');
      });
    },
  };
}

function remembered(): Preferences {
  const first: Preferences = { units: 'metric', theme: 'system' };
  try {
    const kept = JSON.parse(localStorage.getItem(PREFERENCES) ?? '{}') as Partial<Preferences>;
    return {
      units: kept.units === 'us' ? 'us' : first.units,
      theme: (['light', 'dark', 'field'] as const).find((name) => name === kept.theme) ?? first.theme,
    };
  } catch {
    return first;
  }
}

/** The browser's own file dialog. */
function pick(): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.ork,.hpr,.hprz';
    input.onchange = () => resolve(input.files?.[0] ?? null);
    input.oncancel = () => resolve(null);
    input.click();
  });
}
