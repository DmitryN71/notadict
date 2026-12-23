// The one place that knows whether we are in an app or in a browser.
import { invoke } from '@tauri-apps/api/core';
// Left out of app builds, see vite.config.ts.
import { browser } from '#browser';
import type { Look } from './settings.svelte';

export interface Dict {
  id: string;
  name: string;
  format: string;
  from: string;
  to: string;
  path: string;
  words: number;
  enabled: boolean;
  state: 'new' | 'ready' | 'error';
  error: string;
}
export interface Suggestions {
  words: { word: string; dicts: number }[];
  similar: boolean;
}
export interface Found {
  word: string;
  dicts: { id: string; name: string; format: string }[];
}

interface Methods {
  refresh: [{}, Dict[]];
  dicts: [{}, Dict[]];
  index: [{ id: string }, Dict];
  arrange: [{ order: string[]; off: string[] }, Dict[]];
  suggest: [{ query: string; limit?: number }, Suggestions];
  lookup: [{ word: string }, Found];
  article: [{ id: string; word: string; look: Look }, { html: string; count: number }];
  media: [{ id: string; name: string }, { mime: string; data: string }];
}

export interface Backend {
  /** Apps read a folder in place; a browser has to copy files into its storage. */
  copies: boolean;
  call<M extends keyof Methods>(method: M, args: Methods[M][0]): Promise<Methods[M][1]>;
  /** Lets the user choose dictionaries. False when nothing was chosen. */
  add(files?: File[], progress?: (name: string, part: number) => void): Promise<boolean>;
  /** Browser only: the copy is ours to delete, the user's folder is not. */
  remove(path: string): Promise<void>;
  speak(text: string, lang: string): Promise<void>;
  open(url: string): void;
  /** Text from the clipboard. */
  paste(): Promise<string>;
  /** Offers to save a text file. False when the user changed their mind. */
  save(name: string, text: string): Promise<boolean>;
  /** Tells the system what colour surrounds the page. */
  theme(dark: boolean, color: string): void;
  /** Words sent from other apps. */
  onQuery(f: (text: string) => void): void;
}

export const native = '__TAURI_INTERNALS__' in window;

const app: Backend = {
  copies: false,
  call: (method, args) => invoke('call', { method, args }),
  add: () => invoke('add_folder'),
  remove: async () => {},
  speak: (text, lang) => invoke('speak', { text, lang }),
  open: (url) => void invoke('open_url', { url }),
  paste: () => invoke('paste'),
  save: (name, text) => invoke('save', { name, text }),
  theme: (dark, color) => void invoke('theme', { dark, color }),
  onQuery: (f) => {
    // The command hands a word over once, so asking too often is harmless.
    const take = () => invoke<string | null>('take_query').then((q) => q && f(q));
    addEventListener('focus', take);
    document.addEventListener('visibilitychange', () => document.visibilityState === 'visible' && take());
    void take();
  },
};

export const backend: Backend = native ? app : browser();
