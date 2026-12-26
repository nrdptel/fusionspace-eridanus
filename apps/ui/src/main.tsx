import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './app';
import { problem, type Engine } from './engine/engine';
import { ProblemNote } from './views/Result';
import './tokens.css';
import './fonts.css';
import './app.css';

// For the self-test's account of where a launch's time goes.
performance.mark('script');
const root = createRoot(document.getElementById('app')!);

/** The native engine in the app's window, the web one in a browser. */
async function chosen(): Promise<Engine> {
  if ('__TAURI_INTERNALS__' in window) return (await import('./engine/native')).native;
  return (await import('./engine/web')).web();
}

try {
  const engine = await chosen();
  const started = await engine.start();
  performance.mark('answered');
  if (started.preferences.theme !== 'system') {
    document.documentElement.dataset.theme = started.preferences.theme;
  }
  root.render(
    <StrictMode>
      <App engine={engine} started={started} />
    </StrictMode>,
  );
  // Loaded only in the window: it brings the shell's own code, which a browser never needs.
  if (started.selfTest) void import('./selftest').then(({ selfTest }) => selfTest(engine));
  // For the browser tests: the same questions the self-test asks the native engine.
  if (!engine.desktop) {
    const ask = async () => (await import('./engine/contract')).contract(engine);
    Object.assign(window, { contract: ask });
  }
} catch (thrown) {
  root.render(<ProblemNote problem={problem(thrown)} />);
}
