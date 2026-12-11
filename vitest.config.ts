import { fileURLToPath } from "node:url";
import path from "node:path";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

const dirname = path.dirname(fileURLToPath(import.meta.url));

/**
 * A separate config from `vite.config.ts` (the one Tauri builds with)
 * — this file exists purely so `npm run build`/`tauri build` can
 * never be affected by test-only settings. Added for the Restore
 * Lifecycle Bug investigation (2026-10-12), this project's first
 * frontend test of any kind; kept deliberately minimal (one
 * environment, no coverage/UI tooling) rather than a general-purpose
 * test setup.
 */
export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      "@": path.resolve(dirname, "./src"),
    },
  },
  test: {
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
    globals: false,
  },
});
