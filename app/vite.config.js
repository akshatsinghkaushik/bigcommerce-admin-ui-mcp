import { defineConfig } from 'vite';

// Tauri serves the built assets from ../dist, and the dev server must not pick
// a port that Tauri's config does not know about.
export default defineConfig({
  root: '.',
  build: { outDir: 'dist', emptyOutDir: true },
  server: { port: 5183, strictPort: true },
  clearScreen: false,
});
