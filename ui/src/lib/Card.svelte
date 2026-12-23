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

  let { id, name, word, dark, look, scale, colored, eager, finding, mark, open = $bindable(), onmessage, onsize }: {
    id: string;
    name: string;
    word: string;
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
  } = $props();

  let card: HTMLElement;
  let frame = $state<HTMLIFrameElement>();
  let near = $state(false);
  let html = $state('');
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
    if (!near || !open) return;
    let stale = false;
    ready = false;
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
  <button class="head" style:background={colored ? `hsl(${hue} ${dark ? '32% 22%' : '62% 88%'})` : null}
    style:color={colored ? `hsl(${hue} ${dark ? '50% 80%' : '60% 25%'})` : null} onclick={() => (open = !open)} aria-expanded={open}>
    <DictIcon {id} {name} {dark} size={22} />
    <b>{name}</b>
    <i class={{ open }}><Icon name="down" /></i>
  </button>
  {#if error}<p class="error">{error}</p>{/if}
  {#if open}
    <div class="body" style:height={height ? `${height}px` : '96px'}>
      {#if html}
        {#key html}
          <iframe bind:this={frame} class={{ ready }} title={name} sandbox="allow-scripts" srcdoc={html}></iframe>
        {/key}
      {/if}
    </div>
  {/if}
</section>

<style>
  section {
    background: var(--card);
    border-radius: 18px;
    margin: 0 12px 12px;
    overflow: hidden;
    box-shadow: var(--shadow);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 46px;
    padding: 0 10px 0 14px;
    text-align: left;
    font-size: 13px;
    font-weight: 600;
    color: var(--accent);
  }
  .head b {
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
  }
  iframe {
    display: block;
    width: 100%;
    height: 100%;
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
