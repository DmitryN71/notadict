<script lang="ts">
  // Which buttons stand on the bars. The bar at the top of the screen is the one being arranged.
  import { arrange, bar, buttons, isOwn, places, restore, type ButtonId, type Place } from './bars.svelte';
  import { fit } from './fit';
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import { prefs } from './settings.svelte.ts';
  import Sortable from './Sortable.svelte';

  let { place = $bindable() }: { place: Place } = $props();

  let now = $derived(bar(place));
  let rows = $derived(now.map((id) => ({ id })));
  let free = $derived(places[place].offer.filter((id) => !now.includes(id)));
  let full = $derived(now.length >= places[place].most);
  const name = (id: ButtonId) => t(buttons[id][1]);

  function move(from: number, to: number) {
    const list = [...now];
    list.splice(to, 0, ...list.splice(from, 1));
    arrange(place, list);
  }
  function add(id: ButtonId) {
    const list = [...now];
    // The menu stays at the edge, where it is looked for.
    list.splice(list[list.length - 1] === 'more' ? -1 : list.length, 0, id);
    arrange(place, list);
  }
</script>

{#snippet picture(id: ButtonId)}
  <span class={['piece', { main: id === 'speak' && place === 'bottom' }]}><i><Icon name={buttons[id][0]} /></i>{#if place === 'main' || (place === 'bottom' && prefs.captions)}<small data-cap={id === 'prev' || id === 'next' ? 'any' : ''}>{t(buttons[id][2])}</small>{/if}</span>
{/snippet}

<div class="places" role="tablist" aria-label={t('bars')}>
  {#each Object.keys(places) as Place[] as p (p)}
    <button role="tab" aria-selected={p === place} onclick={() => (place = p)}>{t(places[p].name)}</button>
  {/each}
</div>
<p>{t(places[place].about)}</p>

<div class={['preview', place]} aria-hidden="true" {@attach (el) => { void [now, prefs.captions]; fit(el); }}>
  {#if place === 'top'}<Icon name="back" /><b>{t('helpWord')}</b>{/if}
  {#each now.filter((id) => id !== 'groups' || place !== 'top' || prefs.groups.length) as id (id)}{@render picture(id)}{/each}
</div>

<h2>{t('barNow')}</h2>
{#if rows.length}
  <Sortable items={rows} onmove={move}>
    {#snippet row({ id })}
      <span class="line"><Icon name={buttons[id][0]} /><span>{name(id)}{#if id === 'groups' && place === 'top' && !prefs.groups.length}<small>{t('barGroups')}</small>{/if}</span></span>
      {#if places[place].locked.includes(id)}<span class="lock" role="img" aria-label={t('barLocked', name(id))} title={t('barLocked', name(id))}><Icon name="lock" /></span>
      {:else}<button class="icon" aria-label={t('barRemove', name(id))} onclick={() => arrange(place, now.filter((x) => x !== id))}><Icon name="close" /></button>{/if}
    {/snippet}
  </Sortable>
{:else}<p>{t('barEmpty')}</p>{/if}

{#if place === 'bottom'}
  <label class="box line"><span>{t('barCaptions')}</span><input type="checkbox" role="switch" bind:checked={prefs.captions} /></label>
{/if}

<h2>{t('barMore')}</h2>
{#if full}<p>{t('barFull')}</p>{/if}
<div class="box">
  {#each free as id (id)}
    <button class="line add" disabled={full} aria-label={t('barAdd', name(id))} onclick={() => add(id)}><Icon name={buttons[id][0]} /><span>{name(id)}</span><i><Icon name="plus" /></i></button>
  {/each}
</div>
{#if isOwn(place)}<button class="plain" onclick={() => restore(place)}>{t('barReset')}</button>{/if}

<style>
  .places {
    display: flex;
    flex-wrap: wrap;
    margin: 4px 7px 6px;
  }
  .places button {
    margin: 3px;
    height: 38px;
    padding: 0 14px;
    border-radius: 19px;
    background: var(--soft);
    font-size: 15px;
  }
  .places [aria-selected='true'] {
    background: var(--accent);
    color: var(--on-accent);
  }
  p {
    margin: 0 24px 10px;
    color: var(--dim);
    font-size: 14px;
  }
  h2 {
    margin: 18px 24px 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--accent);
  }
  .line small {
    display: block;
    color: var(--dim);
    font-size: 13px;
  }
  /* Stays in sight while buttons are chosen below. */
  .preview {
    position: -webkit-sticky;
    position: sticky;
    top: 0;
    z-index: 3;
    display: flex;
    align-items: center;
    min-height: 56px;
    margin: 0 10px;
    padding: 2px 0;
    border: 1.5px dashed var(--off);
    border-radius: 16px;
    background: var(--bg);
  }
  .preview.top {
    padding: 0 6px 0 10px;
    border-radius: 28px;
    background: var(--card);
  }
  .preview b {
    flex: 1;
    min-width: 0;
    padding-left: 10px;
    font-size: 18px;
    font-weight: 400;
  }
  .piece {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .terse small {
    display: none;
  }
  .top .piece {
    flex: 0 0 44px;
  }
  .piece i {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 48px;
    max-width: 100%;
    height: 28px;
    border-radius: 14px;
  }
  .piece.main i {
    background: var(--accent);
    color: var(--on-accent);
  }
  .piece small {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: inherit;
    line-height: 16px;
    color: var(--dim);
  }
  .line {
    display: flex;
    align-items: center;
    flex: 1;
    min-width: 0;
    min-height: 48px;
    text-align: left;
  }
  .line > span {
    flex: 1;
    min-width: 0;
    padding: 6px 12px;
    overflow-wrap: anywhere;
  }
  .lock {
    display: flex;
    justify-content: center;
    width: 48px;
    color: var(--off);
  }
  .lock :global(svg) {
    width: 20px;
    height: 20px;
  }
  .icon {
    color: var(--dim);
  }
  .box {
    margin: 0 10px;
    border-radius: 16px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  label.box {
    margin-top: 10px;
    padding: 0 14px 0 4px;
  }
  .add {
    width: 100%;
    padding: 0 12px 0 16px;
  }
  .add + .add {
    border-top: 1px solid var(--line);
  }
  .add i {
    color: var(--accent);
  }
  .plain {
    display: block;
    margin: 18px auto 28px;
  }
  .box:last-child {
    margin-bottom: 28px;
  }
</style>
