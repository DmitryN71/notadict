<script lang="ts">
  import { tick } from 'svelte';
  import { backend, native, type Dict, type Found, type Suggestions, type TextHit } from './lib/backend';
  import Card, { type FrameMessage } from './lib/Card.svelte';
  import DictInfo from './lib/DictInfo.svelte';
  import Dicts from './lib/Dicts.svelte';
  import { drop, favorites, keep, kept } from './lib/favorites.svelte';
  import Favorites from './lib/Favorites.svelte';
  import GroupEdit from './lib/GroupEdit.svelte';
  import Groups from './lib/Groups.svelte';
  import { group, muted, newId, within } from './lib/groups.svelte';
  import Headwords from './lib/Headwords.svelte';
  import { count, t } from './lib/i18n';
  import Icon from './lib/Icon.svelte';
  import { learnNames } from './lib/lang';
  import Settings from './lib/Settings.svelte';
  import Sheet from './lib/Sheet.svelte';
  import Sites from './lib/Sites.svelte';
  import { load, look, paint, prefs, store, type Group } from './lib/settings.svelte';
  import { play } from './lib/sound';
  import TabCards from './lib/TabCards.svelte';
  import type { Tab } from './lib/tabs';
  import TabStrip from './lib/TabStrip.svelte';
  import Texts from './lib/Texts.svelte';

  // Every screen is a history entry, so the system back button just works.
  type Screen =
    | { at: 'home' | 'search' | 'dicts' | 'settings' | 'tabs' | 'favorites' }
    | { at: 'group' | 'headwords'; id: string }
    | { at: 'texts'; query: string }
    | { at: 'word'; word: string; tab: number };
  type Overlay = '' | 'menu' | 'toc' | 'find' | 'groups' | 'dict' | 'folders';
  type Entry = { screen: Screen; index: number; scroll: number; overlay?: Overlay };

  let screen = $state<Screen>({ at: 'home' });
  let index = $state(0);
  let newest = $state(0);
  let query = $state('');
  let suggestions = $state<Suggestions>({ words: [], similar: false });
  let found = $state<Found>();
  let asked = $state('');
  let dicts = $state<Dict[]>([]);
  let loaded = $state(false);
  /** Id of the dictionary being indexed. */
  let working = $state('');
  let busy = $state('');
  interface Action { label: string; run: () => void }
  let notice = $state<{ text: string; action?: Action }>();
  let selection = $state('');
  let recent = $state<string[]>(load('recent', []));
  let closed = $state<Record<string, boolean>>(load('closed', {}));
  let current = $state('');
  let overlay = $state<Overlay>('');
  /** Cards opened or closed on this page only. */
  let opened = $state<Record<string, boolean>>({});
  let everything = $state(false);

  const system = matchMedia('(prefers-color-scheme: dark)');
  let systemDark = $state(system.matches);
  system.onchange = () => (systemDark = system.matches);
  let dark = $derived(prefs.theme ? prefs.theme === 'dark' : systemDark);
  $effect(() => backend.theme(dark, paint(dark)));
  let looks = $derived(look(dark));
  const flip = () => (prefs.theme = dark ? 'light' : 'dark');

  let input = $state<HTMLInputElement>()!;
  let main = $state<HTMLElement>()!;
  let chips = $state<HTMLElement>();
  let wantScroll = 0;
  /** The first recording of each dictionary for the word on screen. */
  let voices: Record<string, string> = {};
  /** The word was just opened, not returned to. */
  let fresh = false;

  // ---- tabs

  const before: Tab[] = load('tabs', []);
  let tabs = $state(before);
  /** The tab words open in; 0 when they need a new one. */
  // After a start they go on in the one that was read last.
  let tab = $state(before.find((x) => x.id === load('tab', 0))?.id ?? 0);
  $effect(() => {
    if (!popup) store('tabs', tabs);
  });
  $effect(() => {
    if (!popup && tab) store('tab', tab);
  });
  const anotherTab = () => 1 + Math.max(0, ...tabs.map((x) => x.id));
  /** The tab of the word that has just come on the screen. */
  function settle(word: string, id: number) {
    if (popup) return;
    tab = id;
    const mine = tabs.find((x) => x.id === id);
    if (!mine) tabs.push({ id, word, scroll: 0 });
    else if (mine.word !== word) Object.assign(mine, { word, scroll: 0, gist: undefined, dict: undefined });
  }
  function aside(word: string) {
    const same = tabs.find((x) => x.word === word);
    if (same && same.id === tab) return;
    const id = same?.id ?? anotherTab();
    if (!same) tabs.splice(tabs.findIndex((x) => x.id === tab) + 1 || tabs.length, 0, { id, word, scroll: 0 });
    if (prefs.tabsBehind) say(t('tabOpened', word), { label: t('tabGo'), run: () => openTab(tabs.find((x) => x.id === id)) });
    else openTab(tabs.find((x) => x.id === id));
  }
  function openTab(x?: Tab) {
    if (!x || (screen.at === 'word' && screen.tab === x.id)) return;
    keepPlace();
    go({ at: 'word', word: x.word, tab: x.id }, false, x.scroll);
  }
  function closeTab(x: Tab) {
    const i = tabs.indexOf(x);
    const reading = screen.at === 'word' && tab === x.id;
    tabs.splice(i, 1);
    if (tab !== x.id) return;
    const near = tabs[i] ?? tabs[i - 1];
    tab = near?.id ?? 0;
    if (!reading) return;
    if (near) openTab(near);
    else home();
  }
  function newTab() {
    keepPlace();
    tab = 0;
    query = '';
    if (screen.at === 'search') void suggest();
    else go({ at: 'search' });
    void tick().then(() => input.focus());
  }
  const home = () => {
    query = '';
    go({ at: 'home' });
  };
  function keepPlace() {
    const mine = screen.at === 'word' && tabs.find((x) => x.id === tab);
    if (mine) mine.scroll = main?.scrollTop ?? 0;
  }
  function showTabs() {
    keepPlace();
    go({ at: 'tabs' });
    for (const x of tabs) {
      if (x.gist !== undefined) continue;
      void backend.call('gist', { word: x.word, ...within(dicts) }).then((g) => Object.assign(x, { gist: g.text, dict: g.name }), () => {});
    }
  }

  // ---- navigation

  function remember() {
    history.replaceState({ screen: $state.snapshot(screen), index, scroll: main?.scrollTop ?? 0 } satisfies Entry, '');
  }
  function go(next: Screen, replace = false, scroll = 0) {
    if (!replace) {
      if (!overlay) remember();
      newest = ++index;
    }
    // Whatever was open on top gives its place in the history to the new screen.
    history[replace || overlay ? 'replaceState' : 'pushState']({ screen: next, index, scroll } satisfies Entry, '');
    overlay = '';
    fresh = true;
    show(next, scroll);
  }
  function show(next: Screen, scroll: number) {
    const same = next.at === 'word' && screen.at === 'word' && next.word === screen.word;
    screen = next;
    selection = '';
    bars = true;
    if (next.at !== 'search') input?.blur();
    if (next.at === 'texts') query = next.query;
    if (next.at === 'word') settle(next.word, next.tab);
    if (same && found) return;
    wantScroll = scroll;
    if (next.at === 'word') void lookup(next.word);
    void tick().then(() => main && (main.scrollTop = scroll));
  }
  history.replaceState({ screen: { at: 'home' }, index: 0, scroll: 0 } satisfies Entry, '');

  function onpopstate(e: PopStateEvent) {
    const s = e.state as Entry | null;
    if (!s) return;
    const forward = s.index > index;
    // Pages of closed tabs are passed by. The first and the last page always remain.
    if (s.screen.at === 'word' && !popup && !tabs.some((x) => x.id === (s.screen as { tab: number }).tab)) {
      if (forward && s.index < newest) return history.forward();
      if (forward) newest = s.index - 1;
      return history.back();
    }
    index = s.index;
    overlay = s.overlay ?? '';
    fresh = false;
    show(s.screen, s.scroll);
  }
  /** Sheets are history entries too: the back button closes them. */
  function raise(what: Overlay) {
    remember();
    overlay = what;
    history.pushState({ screen: $state.snapshot(screen), index, scroll: main?.scrollTop ?? 0, overlay } satisfies Entry, '');
  }
  const lower = () => history.back();
  Object.assign(window, {
    /** The system's back button. False when there is nothing to go back to. */
    goBack() {
      const can = index > 0 || !!overlay;
      if (can) history.back();
      return can;
    },
    /** Two fingers: 0 when they come down, then how much farther apart they are. */
    pinch(ratio: number) {
      if (!ratio) pinchFrom = prefs.scale;
      else if (reading) prefs.scale = Math.round(Math.min(300, Math.max(50, pinchFrom * ratio)) / 5) * 5;
    },
  });
  let pinchFrom = 100;

  // ---- search

  function choose(id: string) {
    prefs.group = id;
    if (overlay) lower();
    again();
  }
  /** The set of dictionaries has changed. */
  function again() {
    if (screen.at === 'word') void lookup(screen.word);
    if (query) void suggest();
  }
  let asking = 0;
  async function suggest() {
    const mine = ++asking;
    const r = await backend.call('suggest', { query, limit: prefs.matches, deep: prefs.deep, ...within(dicts) }).catch(fail);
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
  /** With Ctrl, the middle button or a long press words open in a new tab. */
  function open(word: string, e?: Event | boolean) {
    word = word.trim();
    if (!word) return;
    const apart = typeof e === 'object' ? e.type === 'contextmenu' || (e instanceof MouseEvent && (e.ctrlKey || e.metaKey || e.button === 1)) : e;
    if (typeof e === 'object' && apart) e.preventDefault();
    if (apart && !popup) return aside(word);
    query = word;
    if (screen.at === 'word' && screen.word === word) return;
    go({ at: 'word', word, tab: tab || anotherTab() }, screen.at === 'search');
  }
  function onsubmit(e: Event) {
    e.preventDefault();
    // A pattern is not a word: its matches are in the list.
    if (suggestions.mask) return input.blur();
    // Exactly what was typed. When there is no such word, its page offers similar ones.
    open(query);
  }

  async function lookup(word: string) {
    asked = word;
    query = word;
    const r = await backend.call('lookup', { word, ...within(dicts) }).catch(fail);
    if (!r || asked !== word) return;
    found = r;
    voices = {};
    hits = {};
    opened = {};
    everything = false;
    current = r.dicts[0]?.id ?? '';
    if (r.dicts.length) {
      recent = [word, ...recent.filter((w) => w !== word)].slice(0, prefs.historySize);
      store('recent', recent);
      if (sought) {
        const { id, text } = sought;
        void tick().then(() => {
          if (r.dicts.length > 1 && r.dicts.some((d) => d.id === id)) jump(id);
          wanted = text;
          raise('find');
        });
      }
    } else {
      suggestions = { words: [], similar: false };
      void suggest();
    }
    sought = undefined;
  }

  // ---- the text of articles

  /** What to show in the article that is being opened. */
  let sought: { id: string; text: string } | undefined;
  function openHit(h: TextHit, e?: Event) {
    const before = index;
    open(h.word, e);
    if (index > before) sought = { id: h.id, text: h.text[1] ?? '' };
  }
  let building = $state<{ id: string; part: number }>();
  async function build(ids: string[]) {
    for (const id of ids) {
      building = { id, part: 0 };
      while (building.part < 1) {
        const r = await backend.call('index_text', { id }).catch(fail);
        if (!r) break;
        building.part = r.done;
      }
      const d = dicts.find((d) => d.id === id);
      if (d && building.part === 1) d.texts = true;
    }
    building = undefined;
  }

  // ---- articles

  let shown = $derived(found?.dicts.slice(0, prefs.stopAfter && !everything ? prefs.stopAfter : undefined) ?? []);
  const isOpen = (id: string, i: number) => opened[id] ?? (!closed[id] && (!prefs.collapseAfter || i < prefs.collapseAfter));

  function onmessage(m: FrameMessage) {
    if (m.type === 'lookup') open(m.word, m.apart);
    else if (m.type === 'open') backend.open(m.url);
    else if (m.type === 'select') selection = m.text;
    else if (m.type === 'scale') prefs.scale = m.value;
    else if (m.type === 'touch') free();
    else if (m.type === 'found') hits[m.id] = m.count;
    else if (m.type === 'voice') {
      voices[m.id] = m.name;
      if (prefs.autoplay && fresh) void play(m.id, m.name).catch(() => {});
      fresh = false;
    } else {
      const box = main.getBoundingClientRect();
      main.scrollBy({ top: m.top - box.top - (m.center ? box.height / 3 : 60), behavior: m.center ? 'instant' : 'smooth' });
    }
  }

  // ---- find on page

  let wanted = $state('');
  let hits = $state<Record<string, number>>({});
  let hit = $state(0);
  let finder = $state<HTMLInputElement>();
  let finding = $derived(overlay === 'find' ? wanted.trim() : '');
  let total = $derived(shown.reduce((n, d) => n + (hits[d.id] ?? 0), 0));
  /** Which match of which dictionary is the current one. */
  let mark = $derived.by(() => {
    let left = hit;
    for (const d of shown) {
      if (left < (hits[d.id] ?? 0)) return { id: d.id, index: left };
      left -= hits[d.id] ?? 0;
    }
  });
  $effect(() => {
    if (overlay === 'find') finder?.select();
  });
  const step = (by: number) => total && (hit = (hit + by + total) % total);

  // Frames report their heights one by one; keep trying until the place exists.
  function onsize() {
    if (wantScroll) void tick().then(() => (main.scrollTop = wantScroll));
    else if (pinned && main) void tick().then(() => pinned && bring(pinned, 'instant'));
  }
  let bars = $state(true);
  let lastTop = 0;
  /** Set by a jump: the last cards may be too short to reach the top. */
  let pinned = '';
  function onscroll() {
    const at = main.scrollTop;
    if (Math.abs(at - wantScroll) < 2) wantScroll = 0;
    if (Math.abs(at - lastTop) > 12) {
      bars = at < lastTop || at < 80;
      lastTop = at;
    }
    if (screen.at !== 'word') return;
    keepPlace();
    const top = main.getBoundingClientRect().top + 80;
    let id = '';
    for (const c of main.querySelectorAll<HTMLElement>('[data-dict]')) {
      if (id && c.getBoundingClientRect().top > top) break;
      id = c.dataset.dict!;
    }
    if (pinned) id = pinned;
    else if (at > 0 && at + main.clientHeight >= main.scrollHeight - 2) id = shown[shown.length - 1]?.id ?? id;
    if (id !== current) {
      current = id;
      bringChip();
    }
  }
  function bringChip() {
    const chip = chips?.querySelector<HTMLElement>(`[data-chip="${current}"]`);
    chips?.scrollTo({ left: (chip?.offsetLeft ?? 0) - 40, behavior: 'smooth' });
  }
  function bring(id: string, behavior: ScrollBehavior) {
    const card = main.querySelector(`[data-dict="${id}"]`);
    if (card) main.scrollBy({ top: card.getBoundingClientRect().top - main.getBoundingClientRect().top - 52, behavior });
  }
  const free = () => {
    wantScroll = 0;
    pinned = '';
  };
  function jump(id: string) {
    const i = shown.findIndex((d) => d.id === id);
    if (!isOpen(id, i)) toggle(id, i, true);
    pinned = current = id;
    bring(id, 'smooth');
    bringChip();
    onscroll();
  }
  /** To the next or the previous dictionary, in a circle. */
  function turn(by: number) {
    const i = shown.findIndex((d) => d.id === current);
    const card = main.querySelector(`[data-dict="${current}"]`);
    // Up goes to the start of the dictionary being read first.
    const inside = by < 0 && !pinned && card && card.getBoundingClientRect().top < main.getBoundingClientRect().top;
    jump(shown[(i + (inside ? 0 : by) + shown.length) % shown.length].id);
  }
  function toggle(id: string, i: number, on: boolean) {
    opened[id] = on;
    // Remembered, unless the card was folded only for its place on the page.
    if (on) delete closed[id];
    else if (!prefs.collapseAfter || i < prefs.collapseAfter) closed[id] = true;
    store('closed', closed);
  }

  /** The middle button: a tap does one thing, holding does the other. */
  let pressed = 0;
  let held = $state(false);
  let timer: ReturnType<typeof setTimeout>;
  function press() {
    pressed = Date.now();
    timer = setTimeout(() => {
      held = true;
      navigator.vibrate?.(15);
    }, 450);
  }
  function release(e?: Event) {
    clearTimeout(timer);
    if (!pressed) return;
    const long = held;
    pressed = 0;
    held = false;
    if (!e) return;
    const word = screen.at === 'word' && found?.dicts.length;
    if (!word || long !== prefs.centerTypes) {
      query = word ? query : '';
      // Focused already, it would not bring the keyboard back.
      input.blur();
      input.focus();
    } else void speak();
  }

  async function copy() {
    await backend.copy(found?.word ?? query).then(() => say(t('copied')), fail);
  }
  /** The article being read, to another app or to the clipboard. */
  async function send(share: boolean) {
    const d = found?.dicts.find((d) => d.id === current) ?? found?.dicts[0];
    if (!d) return;
    const text = await backend.call('text', { id: d.id, word: d.word }).catch(fail);
    if (text === undefined) return;
    if (share && (await backend.share(d.word, text).catch(() => false))) return;
    await backend.copy(text).then(() => say(t('copied')), fail);
  }
  async function paste() {
    const text = (await backend.paste().catch(() => ''))?.trim().slice(0, 200);
    if (text) open(text);
    else say(t('clipboardEmpty'));
  }
  async function saveHistory() {
    const done = await backend.save('history.txt', recent.join('\n') + '\n').catch(fail);
    if (done) say(t('saved'));
  }
  function clearHistory() {
    if (!confirm(t('clearAsk'))) return;
    recent = [];
    store('recent', recent);
  }

  async function speak() {
    // A real recording first: from the dictionary being read, then from any other.
    const id = voices[current] ? current : found?.dicts.find((d) => voices[d.id])?.id;
    if (id && (await play(id, voices[id]).then(() => true, () => false))) return;
    const word = found?.word ?? query;
    const from = dicts.find((d) => d.id === current)?.from ?? '';
    const cyrillic = /\p{Script=Cyrillic}/u.test(word);
    // Dictionaries that work both ways name only one of their languages.
    const fits = from && cyrillic === /^(ru|uk|be|bg|sr|mk|kk|ky|tg|tt|ba|mn)$/.test(from);
    const lang = fits ? from : cyrillic ? 'ru' : 'en';
    await backend.speak(word, lang).catch(() => say(t('noSpeech')));
  }

  // ---- favourites

  function star() {
    const word = found?.word ?? asked;
    if (kept(word)) {
      const from = favorites.folders.filter((f) => f.words.includes(word)).map((f) => f.id);
      drop(word);
      return say(t('dropped', word), { label: t('undo'), run: () => from.forEach((id) => keep(word, id)) });
    }
    const f = keep(word, group()?.folder);
    say(t('kept', f.name), favorites.folders.length > 1 ? { label: t('folderOther'), run: () => raise('folders') } : undefined);
  }

  // ---- groups

  function editGroup(g?: Group) {
    if (!g) prefs.groups.push((g = { id: newId(), name: '', dicts: [] }));
    go({ at: 'group', id: g.id });
  }
  let edited = $derived(screen.at === 'group' ? prefs.groups.find((g) => g.id === (screen as { id: string }).id) : undefined);
  $effect(() => {
    // Left without a name.
    const id = edited?.id;
    if (!id) return;
    return () => {
      const g = prefs.groups.find((g) => g.id === id);
      if (g && !g.name.trim()) {
        if (g.dicts.length) g.name = t('groupUnnamed');
        else dropGroup(g);
      }
    };
  });
  function dropGroup(g: Group) {
    prefs.groups = prefs.groups.filter((x) => x.id !== g.id);
    if (prefs.group === g.id) prefs.group = '';
  }
  function removeGroup(g: Group) {
    if (g.dicts.length && !confirm(t('groupRemoveAsk', g.name))) return;
    dropGroup(g);
    history.back();
  }
  /** Silences a dictionary, or all the others, until the app is closed. */
  function mute(id: string, others = false) {
    muted.ids = others ? dicts.map((d) => d.id).filter((x) => x !== id) : [...muted.ids, id];
    lower();
    again();
  }

  // ---- dictionaries

  let quiet: ReturnType<typeof setTimeout>;
  function say(text: string, action?: Action) {
    notice = { text, action };
    clearTimeout(quiet);
    quiet = setTimeout(() => (notice = undefined), action ? 4500 : 2800);
  }
  function fail(e: unknown): undefined {
    say(String(e) === 'busy' ? t('busy') : t('error', String(e)));
  }

  async function refresh(quick = false) {
    const list = await backend.call('refresh', { quick }).catch(fail);
    loaded = true;
    if (!list) return;
    dicts = list;
    // The popup leaves indexing to the app, unless there is nothing to show yet.
    if (popup && list.some((d) => d.state === 'ready')) return;
    // One by one, so that finished dictionaries can be used right away.
    for (const d of list.filter((d) => d.state === 'new')) {
      if (!dicts.find((x) => x.id === d.id)?.enabled) continue;
      working = d.id;
      const done = await backend.call('index', { id: d.id }).catch(fail);
      const i = dicts.findIndex((x) => x.id === d.id);
      if (done && i >= 0) dicts[i] = { ...done, enabled: dicts[i].enabled };
    }
    working = '';
    if (screen.at === 'word') void lookup(screen.word);
    void backend.call('warm', {}).catch(fail);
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
  let about = $state('');
  let chosen = $derived(dicts.find((d) => d.id === about));
  async function reindex(d: Dict) {
    lower();
    working = d.id;
    const done = await backend.call('index', { id: d.id, again: true }).catch(fail);
    working = '';
    if (!done) return;
    dicts[dicts.findIndex((x) => x.id === d.id)] = done;
    if (done.state === 'ready') say(count('words', done.words));
  }
  async function remove(d: Dict) {
    const paths = await backend.call('files', { id: d.id }).catch(fail);
    if (!paths || !confirm(t(backend.copies ? 'removeAsk' : 'deleteAsk', d.name) + '\n\n' + paths.join('\n'))) return;
    lower();
    const gone = await backend.remove(paths).then(() => true, (e) => say(String(e).includes('readonly') ? t('readonly') : t('error', String(e))));
    if (gone) await backend.call('forget', { id: d.id }).catch(fail);
    await refresh();
  }
  function ondrop(e: DragEvent) {
    e.preventDefault();
    if (backend.copies && e.dataTransfer?.files.length) {
      if (screen.at !== 'dicts') go({ at: 'dicts' });
      void add([...e.dataTransfer.files]);
    }
  }

  // ---- start

  /** A small window over another app. */
  let popup = $state(false);
  void backend.start().catch(() => ({}) as { query?: string; popup?: boolean }).then(async (start) => {
    await learnNames().catch(() => {});
    popup = !!start.popup;
    // What was known last time is enough to begin with.
    await refresh(true);
    // In the popup there is nothing to go back to before that word.
    if (start.query) go({ at: 'word', word: start.query, tab: popup ? 0 : anotherTab() }, popup);
    else if (popup) input.focus();
    backend.onQuery(open);
    if (!popup && native) await refresh();
  });
  $effect(() => backend.popupFull(prefs.popupFull));

  let broad = $state(innerWidth >= 900);
  /** The on-screen keyboard takes a part of the window. */
  let typing = $state(false);
  let tallest = innerHeight, widest = innerWidth;
  function onresize() {
    broad = innerWidth >= 900;
    tallest = innerWidth === widest ? Math.max(tallest, innerHeight) : innerHeight;
    widest = innerWidth;
    typing = innerHeight < tallest * 0.8;
  }
  let wide = $derived(broad && !popup);
  let here = $derived(within(dicts));
  let choosable = $derived(!!prefs.groups.length || dicts.length > 1);
  let strip = $derived((wide || prefs.tabs === 'strip') && !popup && tabs.length > 1);
  /** With one tab there is nothing to switch to, unless it is not the one in use. */
  let counter = $derived(!popup && !strip && (tabs.length > 1 || (tabs.length === 1 && !tab)));
  let reading = $derived(screen.at === 'word' && !!found?.dicts.length);
  let full = $derived(!['home', 'search', 'word'].includes(screen.at));
  let showList = $derived(screen.at === 'search' || (wide && !full));
  let showMain = $derived(screen.at !== 'search' || wide);
</script>

<svelte:window {onpopstate} {ondrop} ondragover={(e) => e.preventDefault()} {onresize} onstorage={(e) => e.key === 'recent' && (recent = load('recent', []))}
  onkeydown={(e) => {
    if (e.key === '/' && document.activeElement !== input) { e.preventDefault(); input.focus(); }
    if (e.key === 'Escape' && (overlay || (screen.at === 'search' && index))) history.back();
    if (e.key === 'f' && (e.ctrlKey || e.metaKey) && screen.at === 'word' && !overlay) { e.preventDefault(); raise('find'); }
  }} />

{#snippet words()}
  {#if prefs.groups.length && !wide && screen.at !== 'word'}
    <div class="chips still">
      <button class={{ active: !prefs.group }} onclick={() => choose('')}>{t('groupEvery')}</button>
      {#each prefs.groups as g (g.id)}<button class={{ active: prefs.group === g.id }} onclick={() => choose(g.id)}>{g.name}</button>{/each}
    </div>
  {/if}
  {#if query.trim()}
    {#if suggestions.similar && suggestions.words.length}<p class="hint">{t('similar')}</p>{/if}
    {#if !suggestions.words.length}<p class="hint">{t('nothing')}</p>{/if}
    {#each suggestions.words as s, i (s.word)}
      {#if s.inner && !suggestions.words[i - 1]?.inner}<p class="hint">{t('inPhrases')}</p>{/if}
      <button class={['word', { active: screen.at === 'word' && screen.word === s.word }]} onclick={(e) => open(s.word, e)}
        onauxclick={(e) => e.button === 1 && open(s.word, e)} oncontextmenu={(e) => open(s.word, e)}>
        <span>{s.word}</span>{#if s.dicts > 1}<small>{s.dicts}</small>{/if}
      </button>
    {/each}
    <button class="word deeper" onclick={() => go({ at: 'texts', query: query.trim() })}><Icon name="search" /><span>{t('textsFind', query.trim())}</span></button>
  {:else}
    {#if recent.length}
      <p class="hint">{t('recent')}<button onclick={clearHistory}>{t('clear')}</button></p>
    {/if}
    {#each recent as w (w)}<button class="word" onclick={(e) => open(w, e)} onauxclick={(e) => e.button === 1 && open(w, e)} oncontextmenu={(e) => open(w, e)}><span>{w}</span></button>{/each}
  {/if}
{/snippet}

<div class={['app', { wide, sheeted: strip && !full, floating: prefs.hideBars && screen.at === 'word', away: !bars && !overlay }]}>
  <header>
    {#if overlay === 'find'}
      <form onsubmit={(e) => { e.preventDefault(); step(1); }} role="search">
        <button type="button" class="icon" aria-label={t('back')} onclick={lower}><Icon name="back" /></button>
        <input bind:this={finder} bind:value={wanted} oninput={() => (hit = 0)} type="text" enterkeyhint="next" placeholder={t('findOnPage')}
          aria-label={t('findOnPage')} autocomplete="off" autocapitalize="off" spellcheck="false" />
        {#if finding}<output>{total ? `${hit + 1}/${total}` : '0'}</output>{/if}
        <button type="button" class="icon" aria-label={t('previous')} disabled={!total} onclick={() => step(-1)}><Icon name="up" /></button>
        <button type="button" class="icon" aria-label={t('next')} disabled={!total} onclick={() => step(1)}><Icon name="down" /></button>
      </form>
    {:else}
      <form {onsubmit} role="search">
        {#if index > 0}
          <button type="button" class="icon" aria-label={t('back')} onclick={() => history.back()}><Icon name="back" /></button>
        {:else if popup}
          <button type="button" class="icon" aria-label={t('close')} onclick={() => backend.close()}><Icon name="close" /></button>
        {:else}<i class="lens"><Icon name="search" /></i>{/if}
        <input bind:this={input} bind:value={query} {oninput} {onfocus} type="text" inputmode="search" enterkeyhint="search"
          placeholder={t('search')} aria-label={t('search')} autocomplete="off" autocapitalize="off" spellcheck="false" />
        {#if choosable && (wide || !prefs.groups.length || screen.at === 'word' || screen.at === 'texts')}
          <button type="button" class={['group', { on: prefs.group || muted.ids.length }]} aria-label={t('groups')} onclick={() => raise('groups')}>{group()?.name ?? t('groupEvery')}</button>
        {/if}
        {#if screen.at === 'word' && reading}
          <button type="button" class={['icon', 'star', { on: kept(found!.word) }]} aria-label={t('favoritesAdd')} aria-pressed={kept(found!.word)} onclick={star}><Icon name="star" /></button>
        {/if}
        {#if popup && screen.at === 'word'}
          <button type="button" class="icon" aria-label={t('openApp')} onclick={() => backend.openMain(query)}><Icon name="expand" /></button>
        {:else if screen.at === 'word' && reading && !wide}
          <!-- A tap on the word selects it, so there is no need to clear it. -->
        {:else if query}
          <button type="button" class="icon" aria-label={t('clear')} onclick={() => { query = ''; input.focus(); void suggest(); }}><Icon name="close" /></button>
        {:else}
          <button type="button" class="icon" aria-label={t('paste')} onclick={paste}><Icon name="paste" /></button>
        {/if}
        {#if counter && screen.at !== 'search'}
          <button type="button" class="icon" aria-label={count('tabsOpen', tabs.length)} onclick={showTabs}><b class="count">{tabs.length}</b></button>
        {/if}
      </form>
    {/if}
  </header>

  {#if strip && !full}<TabStrip {tabs} tab={screen.at === 'word' ? tab : 0} {wide} onopen={openTab} onclose={closeTab} onnew={newTab} />{/if}

  <div class="panes">
    {#if showList}<nav class="list">{@render words()}</nav>{/if}
    {#if showMain}
      <main bind:this={main} {onscroll} onpointerdown={free} onwheel={free}>
        {#if screen.at === 'settings'}
          <Settings history={recent.length} onsave={saveHistory} onclear={clearHistory} />
        {:else if screen.at === 'dicts' || (loaded && !dicts.length)}
          {#if dicts.length}<h1>{t('dicts')}</h1>{/if}
          <Dicts bind:dicts {dark} {working} {busy} onadd={add} onfolders={() => refresh()} oninfo={(d) => { about = d.id; raise('dict'); }} />
        {:else if screen.at === 'tabs'}
          <TabCards {tabs} {tab} onopen={openTab} onclose={closeTab} oncloseall={() => { tabs = []; tab = 0; home(); }} onnew={newTab} />
        {:else if screen.at === 'favorites'}
          <Favorites {dicts} onopen={open} onsay={say} />
        {:else if screen.at === 'group'}
          {#if edited}<GroupEdit group={edited} {dicts} {dark} onremove={() => removeGroup(edited!)} />{/if}
        {:else if screen.at === 'headwords'}
          {#each dicts.filter((d) => screen.at === 'headwords' && d.id === screen.id) as d (d.id)}<Headwords dict={d} onopen={open} onsay={say} />{/each}
        {:else if screen.at === 'texts'}
          <Texts query={screen.query} {dicts} within={here} {building} onopen={openHit} onbuild={build} />
        {:else if screen.at === 'word' && found}
          {#if found.dicts.length}
            {#if shown.length > 1}
              <div class="chips" bind:this={chips}>
                {#each shown as d (d.id)}
                  <button data-chip={d.id} class={{ active: d.id === current }} onclick={() => jump(d.id)}>{d.name}</button>
                {/each}
              </div>
            {:else}<div class="gap"></div>{/if}
            {#if found.word !== asked}<p class="hint form">{t('baseForm', asked)}</p>{/if}
            {#key found}
              {#each shown as d, i (d.id)}
                <Card id={d.id} name={d.name} word={d.word} look={looks} scale={prefs.scale} colored={prefs.colored} {dark}
                  eager={i < 3 || !!finding} {finding} mark={mark?.id === d.id ? mark.index : -1}
                  bind:open={() => isOpen(d.id, i), (v) => toggle(d.id, i, v)} {onmessage} {onsize} />
              {/each}
            {/key}
            {#if shown.length < found.dicts.length}
              <button class="plain rest" onclick={() => (everything = true)}>{t('showMore', String(found.dicts.length - shown.length))}</button>
            {/if}
            <Sites word={found.word} />
          {:else}
            <div class="none"><h2>{asked}</h2><p>{t('notIn')}</p>
              {#if prefs.group || muted.ids.length}<button class="plain" onclick={() => { muted.ids = []; choose(''); }}>{t('searchAll')}</button>{/if}
              {#if found.parts.some((p) => p.word)}
                <p class="parts">{t('parts')}</p>
                <div class="pieces">
                  {#each found.parts as p, i (i)}
                    {#if p.word}<button onclick={(e) => open(p.word!, e)}>{p.text}</button>{:else}<span>{p.text}</span>{/if}
                  {/each}
                </div>
              {/if}
            </div>
            <Sites word={asked} />
            {#if !wide}{@render words()}{/if}
          {/if}
        {:else if screen.at === 'home' && !wide}
          {@render words()}
          {#if loaded && !recent.length}<p class="start">{t(native ? 'startApp' : 'startWeb')}</p>{/if}
        {/if}
      </main>
    {/if}
  </div>

  {#if selection && screen.at === 'word' && !overlay}
    <button class="pick" onclick={(e) => open(selection, e)}><Icon name="search" /><span>{t('find', selection.length > 40 ? selection.slice(0, 40) + '…' : selection)}</span></button>
  {/if}
  {#if notice}
    <p class="notice" role="status">{notice.text}{#if notice.action}<button onclick={() => { const run = notice!.action!.run; notice = undefined; run(); }}>{notice.action.label}</button>{/if}</p>
  {/if}
  {#if building && screen.at !== 'texts' && !working && !notice}
    <p class="notice" role="status">{t('textsBuilding', dicts.find((d) => d.id === building?.id)?.name)} {Math.round(building.part * 100)}%</p>
  {/if}
  {#if working && screen.at !== 'dicts'}
    <button class="notice" onclick={() => go({ at: 'dicts' })}>{t('indexing')} {dicts.find((d) => d.id === working)?.name}</button>
  {/if}

  {#if (screen.at !== 'search' || wide || !typing) && overlay !== 'find'}
    <footer>
      <button class="icon" aria-label={t('jumpTo')} disabled={!reading && !muted.ids.length} onclick={() => raise('toc')}><Icon name="list" /></button>
      {#if prefs.altBar}
        <button class="icon" aria-label={t('theme')} onclick={flip}><Icon name="theme" /></button>
      {:else}
        <button class="icon" aria-label={t('nextDict')} disabled={!reading} onclick={() => turn(1)}><Icon name="down" /></button>
      {/if}
      <button class={['icon', 'main', { held }]} aria-label={t(reading && !prefs.centerTypes ? 'speak' : 'search')} onpointerdown={press}
        onpointerup={release} onpointercancel={() => release()} onpointerleave={() => release()} oncontextmenu={(e) => e.preventDefault()}
        onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); pressed = 1; release(e); } }}>
        <Icon name={reading && !prefs.centerTypes !== held ? 'speak' : 'keyboard'} />
      </button>
      {#if prefs.altBar}
        <button class="icon" aria-label={t('findOnPage')} disabled={!reading} onclick={() => raise('find')}><Icon name="search" /></button>
      {:else}
        <button class="icon" aria-label={t('previousDict')} disabled={!reading} onclick={() => turn(-1)}><Icon name="up" /></button>
      {/if}
      <button class="icon" aria-label={t('menu')} onclick={() => raise('menu')}><Icon name="more" /></button>
    </footer>
  {/if}

  {#if overlay === 'menu'}
    <Sheet onclose={lower}>
      <div class="quick">
        <button class="icon" aria-label={t('forward')} disabled={index >= newest} onclick={() => { overlay = ''; history.go(2); }}><Icon name="forward" /></button>
        <button class="icon" aria-label={t('theme')} onclick={flip}><Icon name="theme" /></button>
        <button class="icon" aria-label={t('smaller')} disabled={prefs.scale <= 50} onclick={() => (prefs.scale -= 10)}><Icon name="smaller" /></button>
        <output>{prefs.scale}%</output>
        <button class="icon" aria-label={t('bigger')} disabled={prefs.scale >= 300} onclick={() => (prefs.scale += 10)}><Icon name="bigger" /></button>
      </div>
      {#if screen.at === 'word' && found?.dicts.length}
        <button class="item" onclick={() => { overlay = 'find'; history.replaceState({ ...history.state, overlay }, ''); }}><Icon name="search" />{t('findOnPage')}</button>
        <button class="item" onclick={() => { void copy(); lower(); }}><Icon name="copy" />{t('copyWord', found.word)}</button>
        <button class="item" onclick={() => { void send(false); lower(); }}><Icon name="copy" />{t('copyArticle')}</button>
        <button class="item" onclick={() => { void send(true); lower(); }}><Icon name="share" />{t('shareArticle')}</button>
      {/if}
      {#if !popup}
        <button class="item" onclick={newTab}><Icon name="plus" />{t('tabNew')}</button>
        <button class="item" onclick={() => go({ at: 'favorites' })}><Icon name="star" />{t('favorites')}</button>
      {/if}
      <button class="item" onclick={home}><Icon name="clock" />{t('history')}</button>
      <button class="item" onclick={() => go({ at: 'dicts' })}><Icon name="books" />{t('dicts')}</button>
      <button class="item" onclick={() => go({ at: 'settings' })}><Icon name="gear" />{t('settings')}</button>
    </Sheet>
  {:else if overlay === 'groups'}
    <Sheet title={t('groups')} onclose={lower}><Groups {dicts} onchoose={choose} onedit={editGroup} onsay={say} /></Sheet>
  {:else if overlay === 'folders'}
    <Sheet title={t('folderOther')} onclose={lower}>
      {#each favorites.folders as f (f.id)}
        <button class={['item', { active: f.words.includes(found?.word ?? asked) }]} onclick={() => { const w = found?.word ?? asked; drop(w); keep(w, f.id); favorites.active = f.id; lower(); }}><Icon name="folder" />{f.name}</button>
      {/each}
    </Sheet>
  {:else if overlay === 'dict' && chosen}
    <Sheet title={chosen.name} onclose={lower}>
      <DictInfo dict={chosen} onchange={(all) => (dicts = all)} onreindex={() => reindex(chosen!)} onremove={() => remove(chosen!)}
        onwords={() => go({ at: 'headwords', id: chosen!.id })}
        onbuild={() => { void build([chosen!.id]); lower(); }} building={building?.id === chosen.id} />
    </Sheet>
  {:else if overlay === 'toc'}
    <Sheet title={t('jumpTo')} onclose={lower}>
      {#each shown as d (d.id)}
        <div class="jump">
          <button class={['item', { active: d.id === current }]} onclick={() => { lower(); setTimeout(() => jump(d.id), 60); }}>{d.name}</button>
          {#if shown.length > 1}
            <button class="icon" aria-label={t('muteOthers', d.name)} onclick={() => mute(d.id, true)}><Icon name="only" /></button>
            <button class="icon" aria-label={t('mute', d.name)} onclick={() => mute(d.id)}><Icon name="hide" /></button>
          {/if}
        </div>
      {/each}
      {#if muted.ids.length}
        <button class="item" onclick={() => { muted.ids = []; lower(); again(); }}><Icon name="show" />{t('unmute')}</button>
      {/if}
    </Sheet>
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
    border-radius: 26px;
    background: var(--card);
    box-shadow: var(--shadow);
    color: var(--dim);
  }
  form:focus-within {
    box-shadow: 0 0 0 2px var(--accent);
  }
  .lens {
    padding: 0 0 0 16px;
  }
  form .icon,
  .lens {
    color: var(--dim);
  }
  output {
    color: var(--dim);
    font-size: 14px;
    white-space: nowrap;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 8px 0 12px;
    border: 0;
    outline: 0 !important;
    box-shadow: none !important;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 18px;
  }
  input::placeholder {
    color: var(--dim);
  }
  .group {
    flex: none;
    max-width: 112px;
    overflow: hidden;
    text-overflow: ellipsis;
    height: 34px;
    padding: 0 12px;
    border-radius: 17px;
    background: var(--soft);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
  .group.on {
    color: var(--accent);
  }
  form .star {
    width: 44px;
  }
  form .star.on {
    color: var(--accent);
  }
  .star.on :global(path) {
    fill: currentColor;
  }
  .count {
    min-width: 24px;
    height: 24px;
    padding: 0 3px;
    border: 2px solid var(--fg);
    border-radius: 7px;
    color: var(--fg);
    font-size: 13px;
    line-height: 20px;
    text-align: center;
  }
  .sheeted .panes {
    background: var(--card);
  }
  .sheeted .chips {
    background: linear-gradient(var(--card) 85%, transparent);
    padding-top: 10px;
  }
  .sheeted main :global(section[data-dict]) {
    border-bottom: 1px solid var(--line);
    border-radius: 0;
    box-shadow: none;
    margin: 0 0 10px;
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
  .deeper {
    color: var(--accent);
  }
  .deeper span {
    margin-left: 12px;
    font-size: 15px;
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
  .chips.still {
    position: static;
    background: none;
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
    margin: 0 0 14px;
    color: var(--dim);
  }
  .none .parts {
    margin: 20px 0 8px;
  }
  .pieces {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    margin: 0 -4px;
  }
  .pieces > * {
    margin: 4px;
  }
  .pieces button {
    min-height: 40px;
    padding: 0 16px;
    border-radius: 20px;
    background: var(--soft);
    color: var(--accent);
    font-weight: 600;
  }
  .pieces span {
    color: var(--dim);
  }
  .jump {
    display: flex;
    align-items: center;
    padding-right: 8px;
  }
  .jump .item {
    flex: 1;
    min-width: 0;
  }
  .jump .icon {
    width: 44px;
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
  footer .main {
    background: var(--accent);
    color: var(--on-accent);
    width: 64px;
    touch-action: none;
    transition: transform 0.12s;
  }
  footer .main:active:not(:disabled) {
    background: var(--accent);
  }
  footer .held {
    transform: scale(1.15);
  }
  .floating header,
  .floating footer {
    position: absolute;
    left: 0;
    right: 0;
    z-index: 3;
    background: var(--bg);
    transition: transform 0.2s;
  }
  .floating header {
    top: 0;
  }
  .floating footer {
    bottom: 0;
  }
  .floating main,
  .floating .list {
    padding: 68px 0 64px;
  }
  .floating .chips {
    top: 0;
    transition: transform 0.2s;
  }
  .floating.away header {
    transform: translateY(-100%);
  }
  .floating.away footer {
    transform: translateY(100%);
  }
  .floating.away .chips {
    transform: translateY(-68px);
  }
  .quick {
    display: flex;
    align-items: center;
    justify-content: space-around;
    padding: 0 12px 8px;
    border-bottom: 1px solid var(--line);
    margin-bottom: 8px;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 18px;
    width: 100%;
    min-height: 52px;
    padding: 8px 24px;
    text-align: left;
    overflow-wrap: anywhere;
  }
  .item:active {
    background: var(--soft);
  }
  .item.active {
    color: var(--accent);
    font-weight: 600;
  }
  .rest {
    display: block;
    margin: 4px auto 20px;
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
  .notice button {
    margin: -12px -12px -12px 8px;
    padding: 12px;
    font-weight: 700;
    text-decoration: underline;
    text-underline-offset: 3px;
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
