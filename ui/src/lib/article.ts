// Text of articles for other apps. A page may have many, so it is always said which one.
import { backend, type Found } from './backend';

export type Article = Found['dicts'][number];

/** Archives of recordings have nothing to read. */
export const readable = (a: Article) => !['Sounds', 'ZIP', 'LSA'].includes(a.format);

/** One article as it is; several under the names of their dictionaries. */
export async function textOf(list: Article[]) {
  const parts: string[] = [];
  for (const a of list) {
    const text = await backend.call('text', { id: a.id, word: a.words.join('\n') });
    if (text) parts.push(list.length > 1 ? `${a.name}\n${text}` : text);
  }
  return parts.join('\n\n');
}
