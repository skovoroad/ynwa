import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

const rootDir = fileURLToPath(new URL('.', import.meta.url));

export default defineConfig({
  root: rootDir,
  build: {
    outDir: '../dist-replay',
    emptyOutDir: true,
    lib: {
      entry: 'main.ts',
      name: 'YnwaDevReplay',
      formats: ['iife'],
      fileName: () => 'replay-viewer.iife.js',
    },
  },
});
