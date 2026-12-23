// The one place that knows whether we are in an app or in a browser.
import { invoke } from '@tauri-apps/api/core';
// Left out of app builds, see vite.config.ts.
import { browser } from '#browser';
import type { Look } from './settings.svelte';

export interface Dict {
  id: string;
  name: string;
  format: string;
  /** Language codes; empty when unknown. */
  from: string;
  to: string;
  /** The dictionary's own languages, when the user chose others. */
  own: [string, string] | null;
  path: string;
  size: number;
  words: number;
  enabled: boolean;
  state: 'new' | 'ready' | 'error';
  error: string;
}
export interface Suggestions {
  /** `inner` words have the query in the middle. */
  words: { word: string; dicts: number; inner: boolean }[];
  similar: boolean;
  from: string;
  to: string;
}
export interface Pair {
  from: string;
  to: string;
  /** Turn the pair around when the word is in the other language. */
  swap: boolean;
}
export interface Folder {
  id: string;
  name: string;
}
export interface Found {
  word: string;
  dicts: { id: string; name: string; format: string; word: string }[];
  from: string;
  to: string;
}

interface Methods {
  refresh: [{}, Dict[]];
  dicts: [{}, Dict[]];
  index: [{ id: string }, Dict];
  arrange: [{ order: string[]; off: string[] }, Dict[]];
  suggest: [{ query: string; limit?: number; deep?: number } & Partial<Pair>, Suggestions];
  lookup: [{ word: string } & Partial<Pair>, Found];
  codes: [{}, string[]];
  morphology: [{}, string[]];
  languages: [{ id: string; from?: string; to?: string }, Dict[]];
  files: [{ id: string }, string[]];
  warm: [{}, null];
  forget: [{ id: string }, null];
  article: [{ id: string; word: string; look: Look }, { html: string; count: number }];
  media: [{ id: string; name: string }, { mime: string; data: string }];
}

export interface Backend {
  /** Apps read a folder in place; a browser has to copy files into its storage. */
  copies: boolean;
  call<M extends keyof Methods>(method: M, args: Methods[M][0]): Promise<Methods[M][1]>;
  /** Lets the user choose dictionaries. False when nothing was chosen. */
  add(files?: File[], progress?: (name: string, part: number) => void): Promise<boolean>;
  /** Deletes files for good. */
  remove(paths: string[]): Promise<void>;
  folders(): Promise<Folder[]>;
  /** Stops using a folder; its files stay. */
  forgetFolder(id: string): Promise<void>;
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
  remove: (paths) => invoke('delete_files', { paths }),
  folders: () => invoke('folders'),
  forgetFolder: (id) => invoke('forget_folder', { id }),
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
