<script lang="ts">
  import { backend, type Dict } from './backend';
  import { addFolder, drop, favorites, take, toXml, type Folder } from './favorites.svelte.ts';
  import { count, t } from './i18n';
  import Icon from './Icon.svelte';
  import { within } from './groups.svelte';
  import { prefs } from './settings.svelte.ts';

  import { newest, notes, takeTable, toTable } from './notes.svelte';

  let { dicts, onopen, onnote, onsay }: { dicts: Dict[]; onnote: (word: string) => void; onopen: (word: string, e?: Event) => void; onsay: (text: string, action?: { label: string; run: () => void }) => void } = $props();

  let folder = $derived(favorites.folders.find((f) => f.id === favorites.active) ?? favorites.folders[0]);
  let mine = $state(false);
  let picker: HTMLInputElement;

  function create() {
    const name = prompt(t('folderName'))?.trim();
    if (name) favorites.active = addFolder(name).id;
  }
  function rename(f: Folder) {
    const name = prompt(t('folderName'), f.name)?.trim();
    if (name) f.name = name;
  }
  function remove(f: Folder) {
    if (f.words.length && !confirm(t('folderRemoveAsk', f.name))) return;
    favorites.folders = favorites.folders.filter((x) => x !== f);
    favorites.active = favorites.folders[0].id;
    for (const g of prefs.groups) if (g.folder === f.id) delete g.folder;
  }
  function away(word: string) {
    const from = folder;
    const at = from.words.indexOf(word);
    from.words.splice(at, 1);
    onsay(t('dropped', word), { label: t('undo'), run: () => from.words.splice(at, 0, word) });
  }
  function move(word: string, to: string) {
    drop(word);
    favorites.folders.find((f) => f.id === to)?.words.unshift(word);
  }
  const save = (name: string, text: string) => backend.save(name, text).then((ok) => ok && onsay(t('saved')), (e) => onsay(t('error', String(e))));
  let busy = $state(false);
  /** A file that Anki imports: words and their first articles. */
  async function anki() {
    busy = true;
    const rows = ['#separator:tab', '#html:true'];
    const safe = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/\t/g, ' ').replace(/\n/g, '<br>');
    for (const word of folder.words) {
      try {
        const { text } = await backend.call('gist', { word, whole: true, ...within(dicts) });
        rows.push(`${safe(word)}\t${safe(text)}`);
      } catch (e) {
        busy = false;
        return onsay(t('error', String(e)));
      }
    }
    busy = false;
    save(`${folder.name} (Anki).txt`, rows.join('\n') + '\n');
  }
  async function load(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const text = await input.files?.[0]?.text();
    input.value = '';
    if (text === undefined) return;
    try {
      if (mine) onsay(count('taken', takeTable(text.replace(/^\uFEFF/, ''))));
      else onsay(count('taken', take(text.replace(/^\uFEFF/, ''), folder.id)));
    } catch {
      onsay(t('takeBad'));
    }
  }
</script>

<h1>{t('favorites')}</h1>
<div class="folders">
  {#each favorites.folders as f (f.id)}
    <button class={{ on: f === folder && !mine }} onclick={() => { favorites.active = f.id; mine = false; }}>{f.name} <small>{f.words.length}</small></button>
  {/each}
  <button class={{ on: mine }} onclick={() => (mine = true)}>{t('notes')} <small>{Object.keys(notes.all).length}</small></button>
  <button aria-label={t('folderNew')} onclick={create}><Icon name="plus" /></button>
</div>
{#if mine}
  {#if newest().length}
    <ul>
      {#each newest() as n (n.word)}
        <li>
          <button class="word note" onclick={(e) => onopen(n.word, e)}>{n.word}<small>{[n.mine, n.text].filter(Boolean).join('. ')}</small></button>
          <button class="icon" aria-label={t('noteEdit')} onclick={() => onnote(n.word)}><Icon name="pencil" /></button>
        </li>
      {/each}
    </ul>
  {:else}<p class="empty">{t('notesEmpty')}</p>{/if}
{:else if folder.words.length}
  <ul>
    {#each folder.words as w (w)}
      <li>
        <button class="word" onclick={(e) => onopen(w, e)}>{w}</button>
        {#if favorites.folders.length > 1}
          <span class="move"><Icon name="folder" />
            <select aria-label={t('folderMove', w)} value={folder.id} onchange={(e) => move(w, e.currentTarget.value)}>
              {#each favorites.folders as f (f.id)}<option value={f.id}>{f.name}</option>{/each}
            </select></span>
        {/if}
        <button class="icon" aria-label={t('drop', w)} onclick={() => away(w)}><Icon name="close" /></button>
      </li>
    {/each}
  </ul>
{:else}<p class="empty">{t('favoritesEmpty')}</p>{/if}
<div class="tools">
  {#if mine}
    <button onclick={() => picker.click()}>{t('take')}</button>
    <button disabled={!newest().length} onclick={() => save(`${t('notes')}.txt`, toTable())}>{t('saveList')}</button>
  {:else}
  {#if favorites.folders[0] !== folder}
    <button onclick={() => rename(folder)}>{t('rename')}</button>
    <button onclick={() => remove(folder)}>{t('folderRemove')}</button>
  {/if}
  <button onclick={() => picker.click()}>{t('take')}</button>
  <button disabled={!folder.words.length} onclick={() => save(`${folder.name}.txt`, folder.words.join('\n') + '\n')}>{t('saveList')}</button>
  <button disabled={!folder.words.length || busy} onclick={anki}>{t('saveAnki')}</button>
  <button disabled={!favorites.folders.some((f) => f.words.length)} onclick={() => save('favorites.xml', toXml())}>{t('saveAll')}</button>
  {#if folder.words.length}<p>{t('saveAnkiAbout')}</p>{/if}
  {/if}
  <input bind:this={picker} type="file" accept=".txt,.xml,text/plain,text/xml,application/xml" hidden onchange={load} />
</div>

<style>
  h1 {
    font-size: 26px;
    margin: 10px 24px 14px;
  }
  .folders {
    display: flex;
    flex-wrap: wrap;
    padding: 0 7px 8px;
  }
  .folders button {
    flex: none;
    margin: 3px;
    height: 36px;
    padding: 0 14px;
    border-radius: 19px;
    background: var(--soft);
    font-size: 15px;
  }
  .folders .on {
    background: var(--accent);
    color: var(--on-accent);
  }
  .folders small {
    opacity: 0.7;
  }
  ul {
    list-style: none;
    margin: 0 10px;
    padding: 0;
    border-radius: 16px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  li {
    display: flex;
    align-items: center;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  .word {
    flex: 1;
    min-width: 0;
    min-height: 46px;
    padding: 5px 8px 5px 18px;
    text-align: left;
    font-size: 17px;
    overflow-wrap: anywhere;
  }
  .note small {
    display: block;
    color: var(--dim);
    font-size: 14px;
  }
  .word:active {
    background: var(--soft);
  }
  li .icon,
  .move {
    color: var(--dim);
  }
  .move {
    position: relative;
    width: 44px;
    height: 48px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  /* The system's own list opens over the picture. */
  .move select {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
  }
  .empty {
    margin: 12vh auto;
    padding: 0 40px;
    max-width: 380px;
    text-align: center;
    line-height: 1.5;
    color: var(--dim);
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 20px 16px 28px;
  }
  .tools button {
    min-height: 40px;
    padding: 0 16px;
    border-radius: 20px;
    background: var(--soft);
    font-size: 14px;
  }
</style>
