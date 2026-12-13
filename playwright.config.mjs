// Runs tests/browser against the built workshop page (python3 editor/build.py) in real Chromium.
import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: 'tests/browser',
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : 'list',
  use: {
    baseURL: 'http://127.0.0.1:4173',
    trace: 'retain-on-failure',
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
  // The page loads its movement core from inline wasm, which file:// URLs can block, so serve it.
  webServer: {
    command: 'python3 -m http.server 4173 --bind 127.0.0.1 --directory target',
    url: 'http://127.0.0.1:4173/Passage%20Workshop.html',
    // Never reuse a server already on the port: it could be serving another checkout's build.
    reuseExistingServer: false,
  },
});
