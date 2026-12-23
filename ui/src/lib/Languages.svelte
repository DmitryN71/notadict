<script lang="ts">
  // Which languages to search in.
  import type { Dict } from './backend';
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import { languageName, pairName } from './lang';
  import { prefs } from './settings.svelte';

  let { dicts, onchange }: { dicts: Dict[]; onchange: (close: boolean) => void } = $props();

  const list = (key: 'from' | 'to') =>
    ['', ...[...new Set(dicts.filter((d) => d.enabled).map((d) => d[key]))].filter(Boolean).sort((a, b) => languageName(a).localeCompare(languageName(b)))];
  /** Dictionaries that would remain with this choice. */
  const count = (from: string, to: string) =>
    dicts.filter((d) => d.enabled && (!from || d.from === from) && (!to || d.to === to)).length;

  function set(from: string, to: string, close = false) {
    prefs.from = from;
    prefs.to = to;
    onchange(close);
  }
</script>

{#if prefs.pairs.length}
  <div class="recent">
    <button class={{ on: !prefs.from && !prefs.to }} onclick={() => set('', '', true)}>{t('langAny')}</button>
    {#each prefs.pairs as [from, to] (from + to)}
      <button class={{ on: from === prefs.from && to === prefs.to }} onclick={() => set(from, to, true)}>{pairName(from, to)}</button>
    {/each}
  </div>
{/if}
<div class="columns">
  {#each [['from', 'langFrom'], ['to', 'langTo']] as const as [key, title] (key)}
    <fieldset>
      <legend>{t(title)}</legend>
      {#each list(key) as code (code)}
        <label class={{ on: prefs[key] === code, none: !(key === 'from' ? count(code, prefs.to) : count(prefs.from, code)) }}>
          <input type="radio" name={key} checked={prefs[key] === code}
            onchange={() => (key === 'from' ? set(code, prefs.to) : set(prefs.from, code))} />
          {code ? languageName(code) : t('langAny')}
        </label>
      {/each}
    </fieldset>
  {/each}
</div>
<p>{t('langCount', String(count(prefs.from, prefs.to)))}
  <button class="icon" aria-label={t('langSwap')} disabled={prefs.from === prefs.to} onclick={() => set(prefs.to, prefs.from)}><Icon name="swap" /></button>
</p>
<label class="swap">
  <span>{t('setSwap')}<small>{t('setSwapAbout')}</small></span>
  <input type="checkbox" role="switch" bind:checked={prefs.swap} />
</label>

<style>
  .recent {
    display: flex;
    gap: 6px;
    padding: 2px 16px 12px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .recent button {
    flex: none;
    height: 36px;
    padding: 0 14px;
    border-radius: 18px;
    background: var(--soft);
    font-size: 14px;
  }
  .recent .on {
    background: var(--accent);
    color: var(--on-accent);
  }
  .columns {
    display: flex;
    gap: 8px;
    padding: 0 12px;
  }
  fieldset {
    flex: 1;
    min-width: 0;
    border: 0;
    margin: 0;
    padding: 0;
  }
  legend {
    padding: 0 12px 4px;
    color: var(--dim);
    font-size: 13px;
  }
  fieldset label {
    display: flex;
    align-items: center;
    min-height: 44px;
    padding: 6px 12px;
    border-radius: 12px;
    overflow-wrap: anywhere;
  }
  fieldset .on {
    background: var(--soft);
    color: var(--accent);
    font-weight: 600;
  }
  .none {
    opacity: 0.45;
  }
  input[type='radio'] {
    position: absolute;
    opacity: 0;
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--accent);
  }
  p {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 4px 16px 4px 24px;
    color: var(--dim);
    font-size: 14px;
  }
  .swap {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 24px;
    border-top: 1px solid var(--line);
  }
  .swap span {
    flex: 1;
  }
  small {
    display: block;
    color: var(--dim);
    font-size: 13px;
  }
</style>
