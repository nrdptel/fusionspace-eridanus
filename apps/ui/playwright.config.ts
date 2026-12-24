import { defineConfig, devices } from '@playwright/test';

// The built page with the web engine, in the two browser engines the desktop window runs on:
// Chromium for WebView2, WebKit for WKWebView and WebKitGTK.
export default defineConfig({
  testDir: 'tests/ui',
  outputDir: '../target/ui',
  fullyParallel: true,
  workers: process.env.CI ? 2 : 1,
  timeout: 60_000,
  expect: { timeout: 30_000 },
  reporter: [['list']],
  use: { baseURL: 'http://127.0.0.1:4173/' },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 900 } } },
    { name: 'webkit', use: { ...devices['Desktop Safari'], viewport: { width: 1440, height: 900 } } },
  ],
  webServer: {
    command: 'npx vite preview --host 127.0.0.1 --port 4173 --strictPort',
    url: 'http://127.0.0.1:4173/',
    reuseExistingServer: false,
  },
});
