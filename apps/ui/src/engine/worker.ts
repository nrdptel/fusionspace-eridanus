// The engine as WebAssembly, in a thread of its own so a flight never holds the page still.
import init, { WebDesign, defaultLaunch, version } from '../../../engine-web/pkg/app_engine_web.js';
import module from '../../../engine-web/pkg/app_engine_web_bg.wasm?url';
import { STOPPED } from './engine';
import type { Answer, Question } from './messages';
import type { Problem } from './types';

/** Scattered flights flown between looks at the messages: a tenth of a second or so. */
const FLIGHTS_AT_A_TIME = 10;

const ready = init({ module_or_path: module });
let open: { id: number; design: WebDesign } | null = null;
let run = 0;

function design(id: number): WebDesign {
  if (open?.id !== id) throw STOPPED;
  return open.design;
}

async function answer(question: Question): Promise<unknown> {
  await ready;
  switch (question.ask) {
    case 'start':
      return { version: version(), launch: JSON.parse(defaultLaunch()) };
    case 'open': {
      // A file that doesn't open throws here, and the design before it stays.
      const next = new WebDesign(question.name, question.bytes);
      run += 1;
      open?.design.free();
      open = { id: (open?.id ?? 0) + 1, design: next };
      return { id: open.id, opened: JSON.parse(next.opened()) };
    }
    case 'drawing':
      return JSON.parse(design(question.document).drawing(question.configuration ?? undefined));
    case 'fly':
      return JSON.parse(
        design(question.document).fly(question.configuration, JSON.stringify(question.launch)),
      );
    case 'ranges': {
      const mine = ++run;
      const flights = design(question.document).rangeRun(
        question.configuration,
        JSON.stringify(question.launch),
      );
      try {
        for (let done = 0; done < flights.flights; ) {
          done = flights.step(FLIGHTS_AT_A_TIME);
          post({ id: question.id, done });
          // Let a waiting message in: a stop, or another design.
          await new Promise((resume) => setTimeout(resume));
          if (mine !== run) throw STOPPED;
        }
        return JSON.parse(flights.ranges());
      } finally {
        flights.free();
      }
    }
    case 'stop':
      run += 1;
      return null;
  }
}

function post(message: Answer) {
  self.postMessage(message);
}

/** The engine throws its problems as JSON text. */
function thrown(error: unknown): Problem {
  if (typeof error === 'string') {
    try {
      return JSON.parse(error) as Problem;
    } catch {
      return { what: 'The engine refused that', why: error, fix: '' };
    }
  }
  if (error === STOPPED) return STOPPED;
  return {
    what: 'The engine stopped',
    why: `It hit a fault of its own on this design (${String(error)})`,
    fix: 'Your file is unchanged. Reload the page. Please report it, with the design if you can share it.',
  };
}

self.onmessage = async ({ data }: MessageEvent<Question>) => {
  try {
    post({ id: data.id, ok: true, value: await answer(data) });
  } catch (error) {
    post({ id: data.id, ok: false, problem: thrown(error) });
  }
};
