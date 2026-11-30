import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { offlinePlugin } from './build/offline';

export default defineConfig({
  // offlinePlugin runs after the build: service worker file list and Brotli copies.
  plugins: [svelte(), offlinePlugin('sw/sw.js')],
  build: {
    // One HTML page per window: the operator screen and the projector output.
    rollupOptions: {
      input: {
        main: 'index.html',
        output: 'output.html',
        info: 'info.html',
      },
    },
  },
  test: {
    include: ['src/**/*.test.ts'],
  },
});
