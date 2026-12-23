<script lang="ts">
  // Which set of dictionaries to search in.
  import type { Dict } from './backend';
  import { sortOut } from './groups.svelte';
  import { count, t } from './i18n';
  import Icon from './Icon.svelte';
  import { prefs, type Group } from './settings.svelte';

  let { dicts, onchoose, onedit, onsay }: {
    dicts: Dict[];
    onchoose: (id: string) => void;
    /** Without a group: make a new one. */
    onedit: (g?: Group) => void;
    onsay: (text: string) => void;
  } = $props();

  const size = (g: Group) => dicts.filter((d) => d.enabled && g.dicts.includes(d.id)).length;
  function auto(by: 'folders' | 'languages') {
    const n = sortOut(dicts, by);
    onsay(n ? count('groupsMade', n) : t('groupsSame'));
  }
</script>

{#snippet choice(id: string, name: string, n: number, g?: Group)}
  <div class={['row', { on: prefs.group === id }]}>
    <button class="name" aria-pressed={prefs.group === id} onclick={() => onchoose(id)}>
      <span>{name}</span><small>{n}</small>
    </button>
    {#if g}<button class="icon" aria-label={t('groupEdit', name)} onclick={() => onedit(g)}><Icon name="pencil" /></button>{/if}
  </div>
{/snippet}

{@render choice('', t('groupAll'), dicts.filter((d) => d.enabled).length)}
{#each prefs.groups as g (g.id)}{@render choice(g.id, g.name, size(g), g)}{/each}
<div class="more">
  <button class="item" onclick={() => onedit()}><Icon name="plus" />{t('groupNew')}</button>
  <p>{t('groupsAuto')}<button onclick={() => auto('languages')}>{t('groupsLanguages')}</button><button onclick={() => auto('folders')}>{t('groupsFolders')}</button></p>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    padding-right: 8px;
    min-height: 52px;
  }
  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 12px 12px 24px;
    text-align: left;
  }
  .name span {
    overflow-wrap: anywhere;
  }
  small {
    color: var(--dim);
    font-size: 14px;
  }
  .on .name {
    color: var(--accent);
    font-weight: 600;
  }
  .row .icon {
    color: var(--dim);
  }
  .more {
    margin-top: 8px;
    border-top: 1px solid var(--line);
  }
  .item {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    min-height: 52px;
    padding: 8px 20px;
    text-align: left;
  }
  p {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    margin: 0;
    padding: 0 24px 8px;
    color: var(--dim);
    font-size: 14px;
  }
  p button {
    margin-left: 8px;
    height: 36px;
    padding: 0 14px;
    border-radius: 18px;
    background: var(--soft);
    color: var(--fg);
  }
</style>
