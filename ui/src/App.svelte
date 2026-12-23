<script lang="ts">
  import { tick } from 'svelte';
  import { backend, native, type Dict, type Found, type Suggestions } from './lib/backend';
  import Card, { type FrameMessage } from './lib/Card.svelte';
  import Dicts from './lib/Dicts.svelte';
  import { t } from './lib/i18n';
  import Icon from './lib/Icon.svelte';
  import { play } from './lib/sound';

  // Every screen is a history entry, so the system back button just works.
  type Screen = { at: 'home' } | { at: 'search' } | { at: 'dicts' } | { at: 'word'; word: string };
  type Entry = { screen: Screen; index: number; scroll: number };

  const load = <T,>(key: string, or: T): T => {
    try {
      return JSON.parse(localStorage.getItem(key) ?? '') ?? or;
    } catch {
      return or;
    }
  };
  const store = (key: string, v: unknown) => localStorage.setItem(key, JSON.stringify(v));

  let screen = $state<Screen>({ at: 'home' });
  let index = $state(0);
  let newest = $state(0);
  let query = $state('');
  let suggestions = $state<Suggestions>({ words: [], similar: false });
  let found = $state<Found>();
  let asked = $state('');
  let dicts = $state<Dict[]>([]);
  let loaded = $state(false);
  let working = $state('');
  let busy = $state('');
  let notice = $state('');
  let selection = $state('');
  let recent = $state<string[]>(load('recent', []));
  let closed = $state<Record<string, boolean>>(load('closed', {}));
  let current = $state('');
  let choice = $state<'light' | 'dark' | ''>(load('theme', ''));

  const system = matchMedia('(prefers-color-scheme: dark)');
  let systemDark = $state(system.matches);
  system.onchange = () => (systemDark = system.matches);
  let dark = $derived(choice ? choice === 'dark' : systemDark);
  $effect(() => {
    document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    backend.theme(dark, dark ? '#141615' : '#f5f3ef');
  });

  let input: HTMLInputElement;
  let main = $state<HTMLElement>()!;
  let chips = $state<HTMLElement>();
  let wantScroll = 0;
  /** The first recording of each dictionary for the word on screen. */
  let voices: Record<string, string> = {};

  // ---- navigation

  function remember() {
    history.replaceState({ screen: $state.snapshot(screen), index, scroll: main?.scrollTop ?? 0 } satisfies Entry, '');
  }
  function go(next: Screen, replace = false) {
    if (!replace) {
      remember();
      newest = ++index;
    }
    history[replace ? 'replaceState' : 'pushState']({ screen: next, index, scroll: 0 } satisfies Entry, '');
    show(next, 0);
  }
  function show(next: Screen, scroll: number) {
    screen = next;
    selection = '';
    wantScroll = scroll;
    if (next.at === 'word') void lookup(next.word);
    if (next.at !== 'search') input?.blur();
    void tick().then(() => main && (main.scrollTop = scroll));
  }
  history.replaceState({ screen: { at: 'home' }, index: 0, scroll: 0 } satisfies Entry, '');

  function onpopstate(e: PopStateEvent) {
    const s = e.state as Entry | null;
    if (!s) return;
    index = s.index;
    show(s.screen, s.scroll);
  }

  // ---- search

  let asking = 0;
  async function suggest() {
    const mine = ++asking;
    const r = await backend.call('suggest', { query, limit: 60 }).catch(fail);
    if (r && mine === asking) suggestions = r;
  }
  function oninput() {
    if (screen.at !== 'search') go({ at: 'search' });
    void suggest();
  }
  function onfocus() {
    if (screen.at === 'search') return;
    go({ at: 'search' });
    input.select();
    void suggest();
  }
  function open(word: string) {
    word = word.trim();
    if (!word) return;
    query = word;
    if (screen.at === 'word' && screen.word === word) return;
    go({ at: 'word', word }, screen.at === 'search');
  }
  async function onsubmit(e: Event) {
    e.preventDefault();
    const typed = query.trim();
    if (!typed) return;
    // Ask again: the list on screen may still belong to the previous letters.
    const r = await backend.call('suggest', { query: typed, limit: 20 }).catch(fail);
    if (query.trim() !== typed) return;
    // Enter opens what was typed, or the best guess when there is no such word.
    open((r?.similar && r.words[0]?.word) || typed);
  }

  async function lookup(word: string) {
    asked = word;
    query = word;
    const r = await backend.call('lookup', { word }).catch(fail);
    if (!r || asked !== word) return;
    found = r;
    voices = {};
    current = r.dicts[0]?.id ?? '';
    if (r.dicts.length) {
      recent = [word, ...recent.filter((w) => w !== word)].slice(0, 60);
      store('recent', recent);
    } else void suggest();
  }

  // ---- articles

  function onmessage(m: FrameMessage) {
    if (m.type === 'lookup') open(m.word);
    else if (m.type === 'open') backend.open(m.url);
    else if (m.type === 'select') selection = m.text;
    else if (m.type === 'voice') voices[m.id] = m.name;
    else main.scrollBy({ top: m.top - main.getBoundingClientRect().top - 60, behavior: 'smooth' });
  }
  // Frames report their heights one by one; keep trying until the place exists.
  function onsize() {
    if (wantScroll) void tick().then(() => (main.scrollTop = wantScroll));
  }
  function onscroll() {
    if (Math.abs(main.scrollTop - wantScroll) < 2) wantScroll = 0;
    if (screen.at !== 'word') return;
    const top = main.getBoundingClientRect().top + 80;
    let id = '';
    for (const c of main.querySelectorAll<HTMLElement>('[data-dict]')) {
      if (id && c.getBoundingClientRect().top > top) break;
      id = c.dataset.dict!;
    }
    if (id !== current) {
      current = id;
      const chip = chips?.querySelector<HTMLElement>(`[data-chip="${id}"]`);
      chips?.scrollTo({ left: (chip?.offsetLeft ?? 0) - 40, behavior: 'smooth' });
    }
  }
  function jump(id: string) {
    const card = main.querySelector(`[data-dict="${id}"]`)!;
    if (closed[id]) toggle(id, true);
    main.scrollBy({ top: card.getBoundingClientRect().top - main.getBoundingClientRect().top - 52, behavior: 'smooth' });
  }
  function toggle(id: string, isOpen: boolean) {
    if (isOpen) delete closed[id];
    else closed[id] = true;
    store('closed', closed);
  }

  async function speak() {
    // A real recording first: from the dictionary being read, then from any other.
    const id = voices[current] ? current : found?.dicts.find((d) => voices[d.id])?.id;
    if (id && (await play(id, voices[id]).then(() => true, () => false))) return;
    const word = found?.word ?? query;
    const cyrillic = /[а-яё]/i.test(word);
    const from = dicts.find((d) => d.id === current)?.from.toLowerCase() ?? '';
    const known: Record<string, string> = {
      german: 'de-DE', french: 'fr-FR', spanish: 'es-ES', italian: 'it-IT', polish: 'pl-PL', portuguese: 'pt-PT', ukrainian: 'uk-UA',
    };
    const lang = Object.entries(known).find(([k]) => from.startsWith(k))?.[1] ?? (cyrillic ? 'ru-RU' : 'en-US');
    await backend.speak(word, lang).catch(() => say(t('noSpeech')));
  }

  // ---- dictionaries

  function say(text: string) {
    notice = text;
    setTimeout(() => notice === text && (notice = ''), 4000);
  }
  function fail(e: unknown): undefined {
    say(String(e) === 'busy' ? t('busy') : t('error', String(e)));
  }

  async function refresh() {
    const list = await backend.call('refresh', {}).catch(fail);
    loaded = true;
    if (!list) return;
    dicts = list;
    // One by one, so that finished dictionaries can be used right away.
    for (const d of list.filter((d) => d.state === 'new')) {
      working = d.id;
      const done = await backend.call('index', { id: d.id }).catch(fail);
      const i = dicts.findIndex((x) => x.id === d.id);
      if (done && i >= 0) dicts[i] = { ...done, enabled: dicts[i].enabled };
    }
    working = '';
    if (screen.at === 'word') void lookup(screen.word);
  }
  async function add(files?: File[]) {
    busy = files ? t('copying', '') : '';
    const chosen = await backend.add(files, (name, part) => (busy = `${t('copying', name)} ${Math.round(part * 100)}%`)).catch(fail);
    busy = '';
    if (!chosen) return;
    if (screen.at !== 'dicts') go({ at: 'dicts' });
    await refresh();
    if (!dicts.length) say(t('empty'));
  }
  async function remove(d: Dict) {
    if (!confirm(t('removeAsk', d.name))) return;
    await backend.remove(d.path).catch(fail);
    await refresh();
  }
  function ondrop(e: DragEvent) {
    e.preventDefault();
    if (backend.copies && e.dataTransfer?.files.length) {
      if (screen.at !== 'dicts') go({ at: 'dicts' });
      void add([...e.dataTransfer.files]);
    }
  }

  void refresh().then(() => backend.onQuery(open));

  let wide = $state(innerWidth >= 900);
  let showList = $derived(screen.at === 'search' || (wide && screen.at !== 'dicts'));
  let showMain = $derived(screen.at !== 'search' || wide);
</script>

<svelte:window {onpopstate} {ondrop} ondragover={(e) => e.preventDefault()} onresize={() => (wide = innerWidth >= 900)}
  onkeydown={(e) => {
    if (e.key === '/' && document.activeElement !== input) { e.preventDefault(); input.focus(); }
    if (e.key === 'Escape' && screen.at === 'search' && index) history.back();
  }} />

{#snippet words()}
  {#if query.trim()}
    {#if suggestions.similar && suggestions.words.length}<p class="hint">{t('similar')}</p>{/if}
    {#if !suggestions.words.length}<p class="hint">{t('nothing')}</p>{/if}
    {#each suggestions.words as s (s.word)}
      <button class={['word', { active: screen.at === 'word' && screen.word === s.word }]} onclick={() => open(s.word)}>
        <span>{s.word}</span>{#if s.dicts > 1}<small>{s.dicts}</small>{/if}
      </button>
    {/each}
  {:else}
    {#if recent.length}
      <p class="hint">{t('recent')}<button onclick={() => { recent = []; store('recent', []); }}>{t('clear')}</button></p>
    {/if}
    {#each recent as w (w)}<button class="word" onclick={() => open(w)}><span>{w}</span></button>{/each}
  {/if}
{/snippet}

<div class={['app', { wide }]}>
  <header>
    <form {onsubmit} role="search">
      <Icon name="search" />
      <input bind:this={input} bind:value={query} {oninput} {onfocus} type="text" inputmode="search" enterkeyhint="search"
        placeholder={t('search')} aria-label={t('search')} autocomplete="off" autocapitalize="off" spellcheck="false" />
      {#if query}
        <button type="button" class="icon" aria-label={t('clear')} onclick={() => { query = ''; input.focus(); void suggest(); }}><Icon name="close" /></button>
      {/if}
    </form>
  </header>

  <div class="panes">
    {#if showList}<nav class="list">{@render words()}</nav>{/if}
    {#if showMain}
      <main bind:this={main} {onscroll} onpointerdown={() => (wantScroll = 0)} onwheel={() => (wantScroll = 0)}>
        {#if screen.at === 'dicts' || (loaded && !dicts.length)}
          {#if dicts.length}<h1>{t('dicts')}</h1>{/if}
          <Dicts bind:dicts {working} {busy} onadd={add} onremove={remove} />
        {:else if screen.at === 'word' && found}
          {#if found.dicts.length}
            {#if found.dicts.length > 1}
              <div class="chips" bind:this={chips}>
                {#each found.dicts as d (d.id)}
                  <button data-chip={d.id} class={{ active: d.id === current }} onclick={() => jump(d.id)}>{d.name}</button>
                {/each}
              </div>
            {:else}<div class="gap"></div>{/if}
            {#if found.word !== asked}<p class="hint form">{t('baseForm', asked)}</p>{/if}
            {#key found}
              {#each found.dicts as d, i (d.id)}
                <Card id={d.id} name={d.name} word={found.word} {dark} eager={i < 3}
                  bind:open={() => !closed[d.id], (v) => toggle(d.id, v)} {onmessage} {onsize} />
              {/each}
            {/key}
          {:else}
            <div class="none"><h2>{asked}</h2><p>{t('notIn')}</p></div>
            {#if !wide}{@render words()}{/if}
          {/if}
        {:else if screen.at === 'home' && !wide}
          {@render words()}
          {#if loaded && !recent.length}<p class="start">{t(native ? 'startApp' : 'startWeb')}</p>{/if}
        {/if}
      </main>
    {/if}
  </div>

  {#if selection && screen.at === 'word'}
    <button class="pick" onclick={() => open(selection)}><Icon name="search" /><span>{t('find', selection.length > 40 ? selection.slice(0, 40) + '…' : selection)}</span></button>
  {/if}
  {#if notice}<p class="notice" role="status">{notice}</p>{/if}
  {#if working && screen.at !== 'dicts'}
    <button class="notice" onclick={() => go({ at: 'dicts' })}>{t('indexing')} {dicts.find((d) => d.id === working)?.name}</button>
  {/if}

  {#if screen.at !== 'search' || wide}
    <footer>
      <button class="icon" aria-label={t('back')} disabled={index === 0} onclick={() => history.back()}><Icon name="back" /></button>
      <button class="icon" aria-label={t('forward')} disabled={index >= newest} onclick={() => history.forward()}><Icon name="forward" /></button>
      <button class="icon main" aria-label={t('speak')} disabled={screen.at !== 'word' || !found?.dicts.length} onclick={speak}><Icon name="speak" /></button>
      <button class="icon" aria-label={t('theme')} onclick={() => { choice = dark ? 'light' : 'dark'; store('theme', choice); }}><Icon name="theme" /></button>
      <button class={['icon', { active: screen.at === 'dicts' }]} aria-label={t('dicts')}
        onclick={() => (screen.at === 'dicts' ? history.back() : go({ at: 'dicts' }))}><Icon name="books" /></button>
    </footer>
  {/if}
</div>

<style>
  .app {
    height: 100%;
    display: flex;
    flex-direction: column;
    position: relative;
    padding-top: env(safe-area-inset-top);
  }
  header {
    padding: 8px 12px;
  }
  form {
    display: flex;
    align-items: center;
    height: 52px;
    padding-left: 16px;
    border-radius: 26px;
    background: var(--card);
    box-shadow: var(--shadow);
    color: var(--dim);
  }
  form:focus-within {
    box-shadow: 0 0 0 2px var(--accent);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 12px;
    border: 0;
    outline: 0;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 18px;
  }
  input::placeholder {
    color: var(--dim);
  }
  .panes {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  main,
  .list {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  h1 {
    font-size: 26px;
    margin: 10px 24px 14px;
  }
  .word {
    display: flex;
    align-items: center;
    width: 100%;
    min-height: 48px;
    padding: 6px 24px;
    text-align: left;
    font-size: 17px;
  }
  .word:active,
  .word.active {
    background: var(--soft);
  }
  .word span {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .word small {
    color: var(--dim);
    font-size: 13px;
    margin-left: 12px;
  }
  .hint {
    display: flex;
    justify-content: space-between;
    margin: 0;
    padding: 10px 24px 6px;
    color: var(--dim);
    font-size: 14px;
  }
  .hint button {
    color: var(--accent);
    font-weight: 600;
    padding: 10px;
    margin: -10px;
  }
  .start {
    margin: 30vh auto 0;
    padding: 0 40px;
    max-width: 360px;
    text-align: center;
    line-height: 1.5;
    color: var(--dim);
  }
  .form {
    padding-top: 0;
    padding-bottom: 12px;
  }
  .chips {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    gap: 6px;
    padding: 4px 12px 10px;
    overflow-x: auto;
    scrollbar-width: none;
    background: linear-gradient(var(--bg) 85%, transparent);
  }
  .chips::-webkit-scrollbar {
    display: none;
  }
  .chips button {
    flex: none;
    max-width: 220px;
    height: 34px;
    padding: 0 14px;
    border-radius: 17px;
    background: var(--soft);
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chips .active {
    background: var(--accent);
    color: var(--on-accent);
  }
  .gap {
    height: 4px;
  }
  .none {
    padding: 24px 24px 12px;
  }
  .none h2 {
    margin: 0 0 4px;
    overflow-wrap: anywhere;
  }
  .none p {
    margin: 0;
    color: var(--dim);
  }
  footer {
    display: flex;
    justify-content: space-around;
    align-items: center;
    padding: 4px 8px calc(4px + env(safe-area-inset-bottom));
    border-top: 1px solid var(--line);
    background: var(--bg);
  }
  footer .main:not(:disabled) {
    background: var(--accent);
    color: var(--on-accent);
    width: 64px;
  }
  footer .active {
    color: var(--accent);
  }
  .pick,
  .notice {
    position: absolute;
    left: 50%;
    bottom: calc(76px + env(safe-area-inset-bottom));
    transform: translateX(-50%);
    max-width: calc(100% - 32px);
    margin: 0;
    z-index: 2;
    box-shadow: 0 4px 16px #0004;
  }
  .pick {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 0 20px 0 16px;
    border-radius: 24px;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    white-space: nowrap;
  }
  .notice {
    padding: 12px 20px;
    border-radius: 14px;
    background: var(--fg);
    color: var(--bg);
    font-size: 14px;
    width: max-content;
  }
  .wide .list {
    flex: 0 0 300px;
    border-right: 1px solid var(--line);
  }
  .wide main :global(> *) {
    width: min(860px, 100% - 32px);
    margin-inline: auto;
  }
  .wide header {
    max-width: 640px;
    width: 100%;
  }
</style>
