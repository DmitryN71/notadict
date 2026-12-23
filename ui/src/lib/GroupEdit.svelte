<script lang="ts">
  // The name, the dictionaries and the order of one group.
  import type { Dict } from './backend';
  import DictIcon from './DictIcon.svelte';
  import { favorites } from './favorites.svelte';
  import { formatName, t } from './i18n';
  import Icon from './Icon.svelte';
  import { pairName } from './lang';
  import type { Group } from './settings.svelte';
  import Sortable from './Sortable.svelte';

  let { group, dicts, dark, onremove }: { group: Group; dicts: Dict[]; dark: boolean; onremove: () => void } = $props();

  let chosen = $derived(group.dicts.flatMap((id) => dicts.find((d) => d.id === id) ?? []));
  let others = $derived(dicts.filter((d) => !group.dicts.includes(d.id)));
  function move(from: number, to: number) {
    const ids = chosen.map((d) => d.id);
    // Dictionaries that are missing now, say on a card that was taken out, stay in the group.
    const missing = group.dicts.filter((id) => !ids.includes(id));
    ids.splice(to, 0, ...ids.splice(from, 1));
    group.dicts = [...ids, ...missing];
  }
  let name: HTMLInputElement;
  $effect(() => {
    if (!group.name) name.focus();
  });
</script>

{#snippet about(d: Dict)}
  <DictIcon id={d.id} name={d.name} {dark} ready={d.state === 'ready'} />
  <span class={['text', { off: !d.enabled }]}><b>{d.name}</b><small>{formatName(d.format)}{#if d.from || d.to}&ensp;{pairName(d.from, d.to, '?')}{/if}{#if !d.enabled}&ensp;{t('dictOff')}{/if}</small></span>
{/snippet}

<label class="name"><span>{t('groupName')}</span><input bind:this={name} bind:value={group.name} type="text" maxlength="40" autocomplete="off" placeholder={t('groupNameSample')} /></label>

{#if chosen.length}
  <h2>{t('groupHas')}</h2>
  <Sortable items={chosen} onmove={move}>
    {#snippet row(d)}
      {@render about(d)}
      <button class="icon" aria-label={t('groupTake', d.name)} onclick={() => (group.dicts = group.dicts.filter((id) => id !== d.id))}><Icon name="close" /></button>
    {/snippet}
  </Sortable>
{/if}
{#if others.length}
  <h2>{t(chosen.length ? 'groupOthers' : 'groupChoose')}</h2>
  <ul>
    {#each others as d (d.id)}
      <li><button class="add" onclick={() => group.dicts.push(d.id)}>{@render about(d)}<i><Icon name="plus" /></i></button></li>
    {/each}
  </ul>
{/if}
{#if favorites.folders.length > 1}
  <label class="folder"><span>{t('groupFolder')}</span>
    <select value={group.folder ?? ''} onchange={(e) => (group.folder = e.currentTarget.value || undefined)}>
      <option value="">{t('folderAny')}</option>
      {#each favorites.folders as f (f.id)}<option value={f.id}>{f.name}</option>{/each}
    </select>
  </label>
{/if}
<div class="end"><button class="plain bad" onclick={onremove}>{t('groupRemove')}</button></div>

<style>
  .name {
    display: block;
    margin: 0 24px 8px;
    color: var(--dim);
    font-size: 14px;
  }
  .name input {
    display: block;
    width: 100%;
    margin-top: 6px;
    height: 52px;
    padding: 0 18px;
    border: 0;
    border-radius: 18px;
    background: var(--card);
    box-shadow: var(--shadow);
    color: var(--fg);
    font: inherit;
    font-size: 18px;
  }
  h2 {
    margin: 20px 24px 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--dim);
  }
  ul {
    list-style: none;
    margin: 4px 12px;
    padding: 0;
    border-radius: 18px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  .add {
    display: flex;
    align-items: center;
    width: 100%;
    min-height: 60px;
    padding-left: 16px;
    text-align: left;
  }
  .add i {
    width: 48px;
    display: grid;
    place-items: center;
    color: var(--accent);
  }
  .icon {
    color: var(--dim);
  }
  .text {
    flex: 1;
    min-width: 0;
    padding: 10px 8px 10px 12px;
  }
  .off {
    opacity: 0.5;
  }
  b {
    display: block;
    font-weight: 550;
    line-height: 1.3;
    overflow-wrap: anywhere;
  }
  small {
    color: var(--dim);
    font-size: 13px;
  }
  .folder {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin: 20px 24px 0;
  }
  .end {
    padding: 24px;
    text-align: center;
  }
  .bad {
    color: var(--bad);
  }
</style>
