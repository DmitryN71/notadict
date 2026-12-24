<script lang="ts">
  // One dictionary's articles for a word, in a frame of its own.
  import { backend, native } from './backend';
  import { untrack } from 'svelte';
  import DictIcon from './DictIcon.svelte';
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import type { Look } from './settings.svelte';
  import { play } from './sound';

  export type FrameMessage =
    | { type: 'lookup'; word: string; apart?: boolean }
    | { type: 'open'; url: string }
    | { type: 'select'; text: string }
    | { type: 'scroll'; top: number; center?: boolean }
    | { type: 'scale'; value: number }
    | { type: 'touch' }
    | { type: 'found'; id: string; count: number }
    | { type: 'voice'; id: string; name: string };

  let { id, name, word, asked: wanted, guess, dark, look, scale, colored, eager, finding, mark, open = $bindable(), onmessage, onsize, onmenu }: {
    id: string;
    name: string;
    word: string;
    /** What was looked up, when the article is under another word. */
    asked?: string;
    /** The other word is only a guess. */
    guess: boolean;
    dark: boolean;
    look: Omit<Look, 'scale'>;
    scale: number;
    /** A colour of its own for the heading. */
    colored: boolean;
    eager: boolean;
    /** Text to find in the article. */
    finding: string;
    /** The match to go to, or -1. */
    mark: number;
    open: boolean;
    onmessage: (m: FrameMessage) => void;
    onsize: () => void;
    onmenu: () => void;
  } = $props();

  let card: HTMLElement;
  let frame = $state<HTMLIFrameElement>();
  let near = $state(false);
  let html = $state('');
  let src = $state('');
  /** Stays in memory once it was opened. */
  let loaded = $state(false);
  let error = $state('');
  let height = $state(0);
  let ready = $state(false);

  $effect(() => {
    if (eager) near = true;
    if (near) return;
    // Far cards wait: a word may be in twenty dictionaries.
    const seen = new IntersectionObserver((e) => e.some((x) => x.isIntersecting) && (near = true), { rootMargin: '1000px' });
    seen.observe(card);
    return () => seen.disconnect();
  });

  $effect(() => {
    if (open) loaded = true;
  });
  /** As text, so that an equal answer from a new lookup does not load the article again. */
  let asked = $derived(JSON.stringify({ id, word, look }));
  $effect(() => {
    if (!near || !loaded) return;
    const { id, word, look } = JSON.parse(asked);
    let stale = false;
    ready = false;
    error = '';
    if (backend.page) return void (src = backend.page(id, word, { ...look, scale: untrack(() => scale) }));
    backend.call('article', { id, word, look: { ...look, scale: untrack(() => scale) } }).then(
      (a) => !stale && (html = a.html),
      (e) => !stale && (error = String(e)),
    );
    return () => (stale = true);
  });

  const send = (m: object) => frame?.contentWindow?.postMessage(m, '*');
  $effect(() => {
    // In the app the window itself follows two fingers.
    if (ready) send({ type: 'scale', value: scale, pinch: !native });
  });
  let searched = '';
  $effect(() => {
    if (!open) return void (searched && onmessage({ type: 'found', id, count: 0 }));
    if (ready && (finding || searched)) send({ type: 'find', text: (searched = finding) });
  });
  $effect(() => {
    // Again after every new search: the frame forgets the current match.
    if (ready && finding) send({ type: 'mark', index: mark });
  });
  let hue = $derived(parseInt(id.slice(0, 6), 16) % 360);

  function receive(e: MessageEvent) {
    if (!frame || e.source !== frame.contentWindow) return;
    const m = e.data;
    if (m.type === 'size') {
      if (!m.height) return;
      height = m.height;
      onsize();
    } else if (m.type === 'ready') {
      ready = true;
      if (m.sound) onmessage({ type: 'voice', id, name: m.sound });
    }
    else if (m.type === 'scroll') onmessage({ type: 'scroll', top: frame.getBoundingClientRect().top + m.y, center: m.center });
    else if (m.type === 'found') {
      if (m.text === finding || !m.count) onmessage({ type: 'found', id, count: m.count });
      if (mark >= 0) send({ type: 'mark', index: mark });
    }
    else if (m.type === 'failed') error = m.text;
    else if (m.type === 'sound') void sound(m.name);
    else if (m.type === 'lookup' || m.type === 'open' || m.type === 'select' || m.type === 'scale' || m.type === 'touch') onmessage(m);
  }

  async function sound(file: string) {
    try {
      await play(id, file);
    } catch {
      error = t('noSound');
      setTimeout(() => (error = ''), 3000);
    }
  }
</script>

<svelte:window onmessage={receive} />

<section bind:this={card} data-dict={id}>
  <div class="head" style:background={colored ? `hsl(${hue}, ${dark ? '32%, 22%' : '62%, 88%'})` : null}
    style:color={colored ? `hsl(${hue}, ${dark ? '50%, 80%' : '60%, 25%'})` : null}>
    <button class="fold" onclick={() => (open = !open)} aria-expanded={open}>
      <DictIcon {id} {name} {dark} size={22} />
      <b>{name}</b>
      <i class={{ open }}><Icon name="down" /></i>
    </button>
    <button class="menu" aria-label={t('articleMenu', name)} aria-haspopup="dialog" onclick={onmenu}><Icon name="more" /></button>
  </div>
  {#if wanted}
    <p class="form" aria-label={t(guess ? 'formGuess' : 'formKnown', `${wanted}, ${word}`)}><span>{wanted}</span> → <b>{word}</b>{#if guess}<small>{t('formMaybe')}</small>{/if}</p>
  {/if}
  {#if error}<p class="error">{error}</p>{/if}
  {#if loaded}
    <div class={['body', { open }]} style:height={open ? `${height || 96}px` : '0'}>
      {#if html || src}
        {#key html || src}
          <iframe bind:this={frame} class={{ ready }} title={name} sandbox="allow-scripts" srcdoc={html || undefined} src={src || undefined}
            style:height={`${height || 96}px`}></iframe>
        {/key}
      {/if}
    </div>
  {/if}
</section>

<style>
  section {
    background: var(--card);
    border-radius: 16px;
    margin: 0 10px 10px;
    overflow: hidden;
    box-shadow: var(--shadow);
  }
  .head {
    display: flex;
    color: var(--accent);
  }
  .fold {
    display: flex;
    align-items: center;
    flex: 1;
    min-width: 0;
    min-height: 44px;
    padding: 0 4px 0 14px;
    text-align: left;
    font-size: 13px;
    font-weight: 600;
    color: inherit;
  }
  .menu {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 44px;
    color: var(--dim);
  }
  .menu:active {
    background: var(--soft);
  }
  .form {
    margin: 0;
    padding: 2px 16px 6px;
    font-size: 15px;
    color: var(--dim);
    overflow-wrap: anywhere;
  }
  .form b {
    color: var(--fg);
  }
  .form small {
    margin-left: 8px;
    font-size: 13px;
  }
  .fold b {
    margin-left: 10px;
    font-weight: inherit;
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  i {
    color: var(--dim);
    transform: rotate(-90deg);
    transition: transform 0.18s;
  }
  i.open {
    transform: none;
  }
  .body {
    overflow: hidden;
    visibility: hidden;
  }
  .body.open {
    visibility: inherit;
  }
  iframe {
    display: block;
    width: 100%;
    border: 0;
    opacity: 0;
    color-scheme: inherit;
  }
  iframe.ready {
    opacity: 1;
    transition: opacity 0.12s;
  }
  .error {
    margin: 0;
    padding: 4px 16px 12px;
    color: var(--bad);
    font-size: 14px;
  }
</style>
