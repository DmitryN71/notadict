<script lang="ts">
  // One dictionary's articles for a word, in a frame of its own.
  import { backend } from './backend';
  import { t } from './i18n';
  import Icon from './Icon.svelte';

  export type FrameMessage =
    | { type: 'lookup'; word: string }
    | { type: 'open'; url: string }
    | { type: 'select'; text: string }
    | { type: 'scroll'; top: number };

  let { id, name, word, dark, eager, open = $bindable(), onmessage, onsize }: {
    id: string;
    name: string;
    word: string;
    dark: boolean;
    eager: boolean;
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
    backend.call('article', { id, word, dark }).then(
      (a) => !stale && (html = a.html),
      (e) => !stale && (error = String(e)),
    );
    return () => (stale = true);
  });

  function receive(e: MessageEvent) {
    if (!frame || e.source !== frame.contentWindow) return;
    const m = e.data;
    if (m.type === 'size') {
      height = m.height;
      onsize();
    } else if (m.type === 'ready') ready = true;
    else if (m.type === 'scroll') onmessage({ type: 'scroll', top: frame.getBoundingClientRect().top + m.y });
    else if (m.type === 'sound') void play(m.name);
    else if (m.type === 'lookup' || m.type === 'open' || m.type === 'select') onmessage(m);
  }

  let audio: HTMLAudioElement | undefined;
  async function play(file: string) {
    try {
      const s = await backend.call('media', { id, name: file });
      audio?.pause();
      audio = new Audio(`data:${s.mime};base64,${s.data}`);
      await audio.play();
    } catch {
      error = t('noSound');
      setTimeout(() => (error = ''), 3000);
    }
  }
</script>

<svelte:window onmessage={receive} />

<section bind:this={card} data-dict={id}>
  <button class="head" onclick={() => (open = !open)} aria-expanded={open}>
    <span>{name}</span>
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
    width: 100%;
    min-height: 46px;
    padding: 0 10px 0 16px;
    text-align: left;
    font-size: 13px;
    font-weight: 600;
    color: var(--accent);
  }
  .head span {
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
