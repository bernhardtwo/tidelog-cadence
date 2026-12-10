import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "e2e",
  outputDir: "../qa/test-results",
  reporter: "list",
  use: { baseURL: "http://127.0.0.1:4173", viewport: { width: 1280, height: 860 } },
  webServer: {
    command: "pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort",
    url: "http://127.0.0.1:4173",
    reuseExistingServer: false,
  },
});
