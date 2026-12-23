import { svelte } from '@sveltejs/vite-plugin-svelte';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';

// The name lives in one place, the Tauri config.
const conf = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'));

/** Svelte scopes styles with `:where(.svelte-x)`, which came in Chrome 88. */
const plainScopes: Plugin = {
  name: 'plain-scopes',
  generateBundle(_, files) {
    for (const f of Object.values(files)) {
      if (f.type === 'asset' && f.fileName.endsWith('.css')) f.source = String(f.source).replace(/:where\((\.svelte-\w+)\)/g, '$1');
    }
  },
};

export default defineConfig(({ mode }) => ({
  root: import.meta.dirname,
  base: './',
  plugins: [svelte(), plainScopes, { name: 'title', transformIndexHtml: (html: string) => html.replace('%NAME%', conf.productName) }],
  define: { __APP_NAME__: JSON.stringify(conf.productName) },
  resolve: {
    alias: { '#browser': fileURLToPath(new URL(`./src/lib/${mode === 'web' ? '' : 'no-'}browser.ts`, import.meta.url)) },
  },
  worker: { format: 'es' },
  // Android 11 came with WebView 83, and not every phone updates it.
  build: { outDir: mode === 'web' ? '../dist/web' : '../dist/app', emptyOutDir: true, target: 'chrome80' },
  server: { port: 1420, strictPort: true, host: process.env.TAURI_DEV_HOST || false },
}));
