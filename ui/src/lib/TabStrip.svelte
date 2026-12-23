<script lang="ts">
  // Open words as tabs of a paper card index.
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import type { Tab } from './tabs';

  import { count } from './i18n';
  import { prefs } from './settings.svelte';

  let { tabs, tab, wide, onopen, onclose, onnew, onall }: {
    tabs: Tab[];
    tab: number;
    wide: boolean;
    onopen: (t: Tab) => void;
    onclose: (t: Tab) => void;
    onnew: () => void;
    /** Show them all as cards. */
    onall: () => void;
  } = $props();

  let strip: HTMLElement;
  $effect(() => {
    void tabs.length;
    const on = strip.querySelector<HTMLElement>(`[data-tab="${tab}"]`);
    if (on) strip.scrollTo({ left: on.offsetLeft - (strip.clientWidth - on.offsetWidth) / 2, behavior: prefs.reader ? 'auto' : 'smooth' });
  });
</script>

<div class="bar">
<div class={['strip', { wide }]} bind:this={strip} role="tablist">
  {#each tabs as item (item.id)}
    <div class={['tab', { on: item.id === tab }]} data-tab={item.id}>
      <button class="open" role="tab" aria-selected={item.id === tab} onclick={() => onopen(item)}
        onauxclick={(e) => e.button === 1 && onclose(item)}>{item.word}</button>
      {#if wide || item.id === tab}<button class="x" aria-label={t('tabClose', item.word)} onclick={() => onclose(item)}><Icon name="close" /></button>{/if}
    </div>
  {/each}
  <button class="new" aria-label={t('tabNew')} onclick={onnew}><Icon name="plus" /></button>
</div>
<button class="all" aria-label={count('tabsOpen', tabs.length)} onclick={onall}><b class="count">{tabs.length}</b></button>
</div>

<style>
  .bar {
    display: flex;
    flex: none;
  }
  .all {
    flex: none;
    width: 46px;
    height: 42px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .strip {
    flex: 1;
    min-width: 0;
    position: relative;
    display: flex;
    align-items: flex-end;
    height: 42px;
    padding: 0 0 0 10px;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
  }
  .strip::-webkit-scrollbar {
    display: none;
  }
  .tab {
    flex: none;
    display: flex;
    align-items: center;
    max-width: 200px;
    height: 36px;
    margin-right: 3px;
    border-radius: 14px 14px 0 0;
    background: var(--soft);
    color: var(--dim);
  }
  .on {
    height: 40px;
    background: var(--card);
    color: var(--fg);
    font-weight: 600;
  }
  .open {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 14px;
    text-align: left;
    font-size: 15px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .x {
    width: 34px;
    height: 100%;
    margin-left: -10px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--dim);
  }
  .x :global(svg) {
    width: 16px;
    height: 16px;
  }
  .wide .tab {
    min-width: 120px;
  }
  .new {
    flex: none;
    width: 44px;
    height: 42px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--dim);
  }
</style>
