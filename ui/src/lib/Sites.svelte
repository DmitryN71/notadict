<script lang="ts">
  // The reader's own sites: opened by a tap, never by themselves.
  import { backend } from './backend';
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import { prefs } from './settings.svelte';

  let { word }: { word: string } = $props();
</script>

{#if prefs.sites.length}
  <div class="sites" aria-label={t('sites')}>
    <Icon name="globe" />
    {#each prefs.sites as s (s.name + s.url)}
      <button onclick={() => backend.open(s.url.replaceAll('%GDWORD%', encodeURIComponent(word)))}>{s.name}</button>
    {/each}
  </div>
{/if}

<style>
  .sites {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    padding: 2px 14px 18px 20px;
    color: var(--dim);
  }
  button {
    min-height: 38px;
    margin: 4px 0 4px 8px;
    padding: 0 14px;
    border-radius: 19px;
    background: var(--soft);
    color: var(--accent);
    font-size: 14px;
    font-weight: 600;
  }
</style>
