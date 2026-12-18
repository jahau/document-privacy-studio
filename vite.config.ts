import { defineConfig } from "vitest/config";

// The Tauri app loads the built files from dist/; `npm run dev` serves them on a
// fixed local port for `tauri dev`. Nothing is fetched from remote origins.
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
  },
  build: {
    target: "es2022",
    outDir: "dist",
    emptyOutDir: true,
    sourcemap: false,
    // No inlined assets: everything is served from the app bundle under the CSP.
    assetsInlineLimit: 0,
  },
  test: {
    include: ["tests/**/*.test.ts"],
    environment: "node",
  },
});
