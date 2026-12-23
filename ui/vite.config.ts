import { svelte } from '@sveltejs/vite-plugin-svelte';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

// The name lives in one place, the Tauri config.
const conf = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'));

export default defineConfig(({ mode }) => ({
  root: import.meta.dirname,
  base: './',
  plugins: [svelte(), { name: 'title', transformIndexHtml: (html: string) => html.replace('%NAME%', conf.productName) }],
  define: { __APP_NAME__: JSON.stringify(conf.productName) },
  resolve: {
    alias: { '#browser': fileURLToPath(new URL(`./src/lib/${mode === 'web' ? '' : 'no-'}browser.ts`, import.meta.url)) },
  },
  worker: { format: 'es' },
  build: { outDir: mode === 'web' ? '../dist/web' : '../dist/app', emptyOutDir: true, target: 'chrome90' },
  server: { port: 1420, strictPort: true, host: process.env.TAURI_DEV_HOST || false },
}));
