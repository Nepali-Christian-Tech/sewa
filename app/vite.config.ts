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
        editor: 'editor.html',
        remote: 'remote.html',
        // Lyric sheets for printing (task 2b-03).
        print: 'print.html',
        // The stage screen for musicians (task 2c-02).
        stage: 'stage.html',
        // The congregation's phones (task 2d-03).
        follow: 'follow.html',
      },
    },
  },
  // In development, /api goes to the Rust server (cargo run -p server).
  server: {
    proxy: {
      '/api': 'http://127.0.0.1:8787',
      // The live relay's WebSockets (task 1c-02).
      '/ws': { target: 'ws://127.0.0.1:8787', ws: true },
    },
  },
  preview: {
    proxy: { '/api': 'http://127.0.0.1:8787' },
  },
  test: {
    include: ['src/**/*.test.ts'],
  },
});
