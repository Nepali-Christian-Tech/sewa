import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  build: {
    // One HTML page per window: the operator screen and the projector output.
    rollupOptions: {
      input: {
        main: 'index.html',
        output: 'output.html',
      },
    },
  },
  test: {
    include: ['src/**/*.test.ts'],
  },
});
