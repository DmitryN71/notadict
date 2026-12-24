<script lang="ts">
  // Goes through the words whose day has come: remembered or not.
  import { untrack } from 'svelte';
  import { backend, type Dict } from './backend';
  import { within } from './groups.svelte';
  import { count, t } from './i18n';
  import { answer, due } from './learn.svelte';
  import { noteOf } from './notes.svelte';

  let { dicts, onopen, ondone }: { dicts: Dict[]; onopen: (word: string, e?: Event) => void; ondone: () => void } = $props();

  /** Enough for one sitting. */
  const MOST = 20;
  let queue = $state(untrack(due).slice(0, MOST));
  const total = untrack(() => queue.length);
  let at = $state(0);
  let good = $state(0);
  let shown = $state(false);
  let gist = $state<{ text: string; name: string }>();
  let word = $derived(queue[at]);
  let note = $derived(word ? noteOf(word) : undefined);

  $effect(() => {
    const w = word;
    gist = undefined;
    if (!w) return;
    // Asked for at once, so that the answer is there when it is wanted.
    void backend.call('gist', { word: w, whole: true, ...untrack(() => within(dicts)) }).then((g) => w === word && (gist = g), () => {});
  });
  /** Forgotten words come once more at the end. */
  let again = new Set<string>();
  function next(remembered: boolean) {
    if (!again.has(word)) {
      answer(word, remembered);
      if (remembered) good++;
    }
    if (!remembered) {
      again.add(word);
      queue.push(word);
    }
    shown = false;
    at++;
  }
</script>

<svelte:window onkeydown={(e) => {
  if (!word || (e.target as Element).closest?.('input, textarea')) return;
  if (!shown && (e.key === ' ' || e.key === 'Enter')) shown = true;
  else if (shown && (e.key === '1' || e.key === 'ArrowLeft')) next(false);
  else if (shown && (e.key === '2' || e.key === 'ArrowRight')) next(true);
  else return;
  e.preventDefault();
}} />

<h1>{t('review')}</h1>
{#if word}
  <i class="bar"><i style:width={`${(at / queue.length) * 100}%`}></i></i>
  <section>
    <h2>{word}</h2>
    {#if shown}
      {#if note}<p class="mine"><b>{note.mine}</b>{#if note.text}<span>{note.text}</span>{/if}</p>{/if}
      {#if gist?.text}<p class="gist">{gist.text}</p><small class="from">{gist.name}</small>{/if}
      <button class="open" onclick={(e) => onopen(word, e)}>{t('reviewOpen')}</button>
    {:else}
      <button class="show" onclick={() => (shown = true)}>{t('reviewShow')}</button>
    {/if}
  </section>
  {#if shown}
    <div class="answers">
      <button onclick={() => next(false)}>{t('reviewForgot')}</button>
      <button class="good" onclick={() => next(true)}>{t('reviewKnew')}</button>
    </div>
  {/if}
{:else if total}
  <div class="end"><b>{good} / {total}</b><p>{t('reviewDone')}</p>
    {#if due().length}<p>{count('words', due().length)} {t('reviewLeft')}</p>{/if}
    <button class="good" onclick={ondone}>{t('reviewClose')}</button></div>
{:else}
  <div class="end"><p>{t('reviewNone')}</p></div>
{/if}

<style>
  h1 {
    font-size: 26px;
    margin: 10px 24px 14px;
  }
  .from {
    display: block;
    margin-bottom: 12px;
    color: var(--dim);
  }
  .bar {
    display: block;
    height: 4px;
    margin: 0 24px 14px;
    border-radius: 2px;
    background: var(--soft);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent);
    transition: width 0.2s;
  }
  section {
    margin: 0 12px;
    padding: 28px 20px 20px;
    min-height: 220px;
    border-radius: 20px;
    background: var(--card);
    box-shadow: var(--shadow);
    text-align: center;
  }
  h2 {
    margin: 0 0 18px;
    font-size: 30px;
    line-height: 1.2;
    overflow-wrap: break-word;
  }
  .show {
    width: 100%;
    min-height: 110px;
    border-radius: 14px;
    background: var(--soft);
    color: var(--dim);
  }
  .mine {
    margin: 0 0 14px;
  }
  .mine b {
    display: block;
    font-size: 19px;
    color: var(--accent);
  }
  .mine span {
    color: var(--dim);
  }
  .gist {
    max-height: 38vh;
    margin: 0;
    overflow-y: auto;
    text-align: left;
    line-height: 1.5;
    white-space: pre-line;
    overflow-wrap: break-word;
  }
  .open {
    min-height: 44px;
    margin-top: 8px;
    padding: 0 16px;
    color: var(--accent);
    font-weight: 600;
  }
  .answers {
    display: flex;
    margin: 14px 8px 24px;
  }
  .answers button {
    flex: 1;
    min-height: 54px;
    margin: 0 4px;
    border-radius: 27px;
    background: var(--soft);
    font-weight: 600;
  }
  .good,
  .answers .good {
    background: var(--accent);
    color: var(--on-accent);
  }
  .end {
    margin: 12vh 32px;
    text-align: center;
    line-height: 1.5;
    color: var(--dim);
  }
  .end b {
    font-size: 40px;
    color: var(--accent);
  }
  .end p {
    margin: 6px 0;
  }
  .end .good {
    min-height: 48px;
    margin-top: 16px;
    padding: 0 28px;
    border-radius: 24px;
    font-weight: 600;
  }
</style>
