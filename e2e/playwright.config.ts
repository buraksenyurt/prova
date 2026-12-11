import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, devices } from "@playwright/test";

const here = dirname(fileURLToPath(import.meta.url));

// PROVA_URL points the tests at an app that is already running, e.g.
// `trunk serve` (http://127.0.0.1:8080/). Without it the built dist/ is served
// under PROVA_BASE_PATH (default /prova/, the path GitHub Pages uses); dist/
// must be built with the same --public-url.
const external = process.env.PROVA_URL;
const port = Number(process.env.PORT ?? 4173);
const basePath = process.env.PROVA_BASE_PATH ?? "/prova/";
const baseURL = external ?? `http://127.0.0.1:${port}${basePath}`;

export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  timeout: 120_000,
  expect: { timeout: 10_000 },
  reporter: process.env.CI ? [["github"], ["html", { open: "never" }]] : [["list"], ["html", { open: "never" }]],
  use: {
    baseURL,
    locale: "tr-TR",
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: external
    ? undefined
    : {
        command: "node scripts/serve.mjs",
        cwd: here,
        url: baseURL,
        reuseExistingServer: !process.env.CI,
        env: { PORT: String(port), PROVA_BASE_PATH: basePath },
      },
});
