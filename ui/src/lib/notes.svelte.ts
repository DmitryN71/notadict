// The reader's own translations and remarks.
import { load, store } from './settings.svelte.ts';

export interface Note {
  word: string;
  /** The translation the reader has chosen. */
  mine: string;
  text: string;
  /** When it was written. */
  at: number;
}
export const notes: { all: Record<string, Note> } = $state({ all: load('notes', {}) });
// The popup may add some while the app is open.
window.addEventListener('storage', (e) => {
  if (e.key === 'notes') notes.all = load('notes', {});
});

const key = (word: string) => word.trim().toLowerCase();
export const noteOf = (word: string): Note | undefined => notes.all[key(word)];
export function setNote(word: string, mine: string, text: string) {
  const all = load<Record<string, Note>>('notes', {});
  if (mine.trim() || text.trim()) all[key(word)] = { word: word.trim(), mine: mine.trim(), text: text.trim(), at: Date.now() };
  else delete all[key(word)];
  store('notes', all);
  notes.all = all;
}
export const newest = () => Object.values(notes.all).sort((a, b) => b.at - a.at);
/** Words with notes that begin like this. */
export function noted(start: string) {
  const k = key(start);
  return k ? Object.keys(notes.all).filter((w) => w.startsWith(k)).map((w) => notes.all[w]).slice(0, 5) : [];
}

/** Word, translation, remark: Anki and spreadsheets read this. */
const flat = (s: string) => s.replace(/\s*\n\s*/g, ' / ').replace(/\t/g, ' ');
export const toTable = () => newest().map((n) => [n.word, n.mine, n.text].map(flat).join('\t')).join('\n') + '\n';
export function takeTable(text: string) {
  let added = 0;
  for (const line of text.split(/\r?\n/)) {
    const [word, mine = '', about = ''] = line.split('\t');
    if (!word.trim() || word.startsWith('#') || !(mine + about).trim() || noteOf(word)) continue;
    setNote(word, mine, about);
    added++;
  }
  return added;
}
