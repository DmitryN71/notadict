<script lang="ts">
  // Everything about one dictionary.
  import { backend, type Dict } from './backend';
  import DictLook from './DictLook.svelte';
  import { arrow, formatName, number, t } from './i18n';
  import { languageName } from './lang';

  let { dict, onchange, onreindex, onremove, onwords, onbuild, building }: {
    dict: Dict;
    onchange: (all: Dict[]) => void;
    onreindex: () => void;
    onremove: () => void;
    onwords: () => void;
    /** Index the text of articles. */
    onbuild: () => void;
    building: boolean;
  } = $props();

  let codes = $state<string[]>([]);
  void backend.call('codes', {}).then((c) => (codes = c.sort((a, b) => languageName(a).localeCompare(languageName(b)))));

  async function set(from?: string, to?: string) {
    onchange(await backend.call('languages', { id: dict.id, from, to }));
  }
  const size = (n: number) => (n < 1e6 ? `${Math.max(1, Math.round(n / 1e3))} KB` : `${(n / 1e6).toFixed(1)} MB`);
</script>

<dl>
  <dt>{t('infoFormat')}</dt><dd>{formatName(dict.format) || '?'}, {size(dict.size)}</dd>
  {#if dict.state === 'ready'}<dt>{t('infoWords')}</dt><dd>{number(dict.words)}</dd>{/if}
  <dt>{t('infoFile')}</dt><dd>{dict.path}</dd>
  {#if dict.error}<dt>{t('infoError')}</dt><dd class="bad">{dict.error}</dd>{/if}
</dl>
<div class="langs">
  {#each [['from', 'langFrom'], ['to', 'langTo']] as const as [key, title] (key)}
    <label>{t(title)}
      <select value={dict[key]} onchange={(e) => (key === 'from' ? set(e.currentTarget.value, dict.to) : set(dict.from, e.currentTarget.value))}>
        <option value="">{t('langUnknown')}</option>
        {#each codes as c (c)}<option value={c}>{languageName(c)}</option>{/each}
      </select>
    </label>
  {/each}
</div>
{#if dict.own}
  <button class="item" onclick={() => set()}>{t('langOwn', `${languageName(dict.own[0])} ${arrow()} ${languageName(dict.own[1])}`)}</button>
{/if}
{#if dict.state === 'ready'}
  <DictLook id={dict.id} />
  <button class="item" onclick={onwords}>{t('allWords')}</button>
  {#if dict.texts}<button class="item" onclick={async () => onchange(await backend.call('forget_text', { id: dict.id }))}>{t('textsForget')}</button>
  {:else}<button class="item" disabled={building} onclick={onbuild}>{t('textsBuildOne')}</button>{/if}
{/if}
<button class="item" onclick={onreindex}>{t('reindex')}</button>
<button class="item bad" onclick={onremove}>{t(backend.copies ? 'remove' : 'deleteFiles')}</button>

<style>
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 16px;
    margin: 0 24px 16px;
    font-size: 15px;
  }
  dt {
    color: var(--dim);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .langs {
    display: flex;
    gap: 12px;
    padding: 0 24px 12px;
  }
  .langs label {
    flex: 1;
    min-width: 0;
    color: var(--dim);
    font-size: 13px;
  }
  .langs select {
    width: 100%;
    margin-top: 4px;
  }
  .item {
    display: block;
    width: 100%;
    min-height: 50px;
    padding: 8px 24px;
    text-align: left;
  }
  .item:active {
    background: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
