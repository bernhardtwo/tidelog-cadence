import { resolve } from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { cadenceModules } from "./vite-plugin-modules.ts";

const root = resolve(import.meta.dirname, "..");

export default defineConfig({
  plugins: [react(), tailwindcss(), cadenceModules(resolve(root, "modules"))],
  clearScreen: false,
  server: { port: 5173, strictPort: true, fs: { allow: [root] } },
  build: { target: "safari16", outDir: "dist", emptyOutDir: true },
  test: {
    environment: "jsdom",
    setupFiles: ["./vitest.setup.ts"],
    exclude: ["e2e/**", "node_modules/**"],
  },
});
