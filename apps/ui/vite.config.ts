import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react()],
  // Relative addresses, so the web build works from any folder of a site.
  base: './',
  build: {
    // The oldest web views the app runs in: WKWebView on macOS 14 and WebKitGTK 2.44.
    target: ['safari17', 'chrome120'],
    // Nothing inlined: the page's security policy allows files of its own and no `data:` code.
    assetsInlineLimit: 0,
    // No preload hints: the files are on this computer or a few kilobytes, and WebKit warns of each
    // hint it hasn't used a few seconds after the page loads.
    modulePreload: false,
  },
  worker: { format: 'es' },
  // The fonts and the example rocket are the repository's own copies.
  server: { fs: { allow: [fileURLToPath(new URL('../..', import.meta.url))] } },
  test: { include: ['tests/unit/*.test.ts'] },
});
