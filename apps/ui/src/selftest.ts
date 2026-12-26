// The shipped window checks itself (`--self-test`, `apps/desktop/src/selftest.rs`): the example is
// opened as a user opens it, and what is on screen is read back from the page and its pixels.
import { invoke } from '@tauri-apps/api/core';
import type { Engine } from './engine/engine';
import { contract } from './engine/contract';
import { fixed } from './units';
import { onScreen } from './views/SolidView';

const PATIENCE_MS = 60_000;

export async function selfTest(engine: Engine) {
  const failures: string[] = [];
  const seen = {
    failures,
    apogeeM: null as number | null,
    apogeeShown: '',
    apogeeAtMs: 0,
    steps: [
      ['page', performance.timeOrigin],
      ...performance
        .getEntriesByType('mark')
        .map(({ name, startTime }) => [name, performance.timeOrigin + startTime]),
    ] as [string, number][],
    rangeShown: '',
    sideViewPx: [0, 0] as [number, number],
    solidShare: null as number | null,
    dropped: [] as Dropped[],
    graphics: '',
    webView: navigator.userAgent,
  };
  try {
    // The page may not have drawn its first screen yet.
    (await until('the example’s button', () => button('Open the example rocket'))).click();
    seen.steps.push(['pressed', Date.now()]);
    await until('the drawing', () => document.querySelector('[data-side-view]'));
    seen.steps.push(['drawn', Date.now()]);
    const apogee = await until('the apogee', () =>
      document.querySelector<HTMLElement>('.readout[data-large] .number'),
    );
    seen.apogeeAtMs = Date.now();
    seen.apogeeShown = apogee.innerText;
    const side = await until('the side view', () => document.querySelector('[data-side-view]'));
    const { width, height } = side.getBoundingClientRect();
    seen.sideViewPx = [width, height];
    if (width < 200 || height < 150) failures.push(`the side view is ${width} by ${height} px`);
    const range = await until('the range', () =>
      document.querySelector<HTMLElement>('[data-range=given] b.range'),
    );
    seen.rangeShown = range.innerText;

    (await until('the 3D button', () => button('3D'))).click();
    const { solid } = await until('the 3D view', () => (onScreen.solid ? onScreen : null));
    if (solid) {
      seen.graphics = solid.graphics;
      seen.solidShare = solid.solidShare(onScreen.width, onScreen.height);
      // A rocket is a thin thing in a wide view: blank and full are both wrong.
      if (seen.solidShare < 0.002 || seen.solidShare > 0.6) {
        failures.push(`the 3D view is ${(100 * seen.solidShare).toFixed(1)}% rocket`);
      }
    }
    failures.push(...(await contract(engine)).map((what) => `the engine doesn’t keep to: ${what}`));

    const flown = await engine.open({ from: 'example' });
    if (flown?.opened.first) {
      const { launch } = await engine.start();
      const { report } = await engine.fly(flown.id, flown.opened.first, launch);
      seen.apogeeM = report.summary.apogee?.height_above_ground_m ?? null;
      // What the window shows is the engine's own, in whichever of the two units it is set to.
      const both = [1, 0.3048].map((per) => fixed((seen.apogeeM ?? NaN) / per, 0));
      if (!both.some((value) => seen.apogeeShown.startsWith(value))) {
        failures.push(`the window shows ${seen.apogeeShown} for ${seen.apogeeM} m`);
      }
    }

    // The files named on its command line, dropped one by one on the window as a user's would be.
    while (await invoke<boolean>('self_test_drop')) seen.dropped.push(await answered());
  } catch (thrown) {
    failures.push(thrown instanceof Error ? thrown.message : JSON.stringify(thrown));
  }
  await invoke('self_test_done', { seen });
}

interface Dropped {
  design: string;
  apogeeShown: string;
  refused: string;
}

/** What the window shows once it has answered a dropped file: another design flown, or a refusal. */
async function answered(): Promise<Dropped> {
  const text = (selector: string) => document.querySelector<HTMLElement>(selector)?.innerText ?? '';
  const now = () => ({
    design: text('h1'),
    apogeeShown: text('.readout[data-large] .number'),
    refused: text('[role=alert]'),
  });
  const before = now();
  return until('an answer to the dropped file', () => {
    const { design, apogeeShown, refused } = now();
    const flown = design !== before.design && apogeeShown !== '';
    return refused !== '' || flown ? { design, apogeeShown, refused } : null;
  });
}

function button(name: string) {
  return [...document.querySelectorAll('button')].find((b) => b.innerText.trim() === name) ?? null;
}

async function until<T>(what: string, look: () => T | null): Promise<T> {
  const from = performance.now();
  for (;;) {
    const found = look();
    if (found) return found;
    if (performance.now() - from > PATIENCE_MS) throw new Error(`${what} never came`);
    await new Promise((resume) => setTimeout(resume, 20));
  }
}
