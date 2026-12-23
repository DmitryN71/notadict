<script lang="ts">
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import { prefs, type Site } from './settings.svelte';

  const ru = document.documentElement.lang === 'ru';
  const known: Site[] = [
    ru ? { name: 'Викисловарь', url: 'https://ru.wiktionary.org/wiki/%GDWORD%' } : { name: 'Wiktionary', url: 'https://en.wiktionary.org/wiki/%GDWORD%' },
    ru ? { name: 'Википедия', url: 'https://ru.wikipedia.org/w/index.php?search=%GDWORD%' } : { name: 'Wikipedia', url: 'https://en.wikipedia.org/w/index.php?search=%GDWORD%' },
    { name: 'Forvo', url: 'https://forvo.com/word/%GDWORD%/' },
    { name: 'Google', url: 'https://www.google.com/search?q=%GDWORD%' },
  ];
  let others = $derived(known.filter((k) => !prefs.sites.some((s) => s.url === k.url)));
  let name = $state('');
  let url = $state('');
  let right = $derived(/^https?:\/\/\S+$/.test(url.trim()) && url.includes('%GDWORD%'));

  function add(e: Event) {
    e.preventDefault();
    if (!right) return;
    if (!prefs.sites.some((s) => s.url === url.trim())) prefs.sites.push({ name: name.trim() || new URL(url.trim()).hostname, url: url.trim() });
    name = url = '';
  }
</script>

{#each prefs.sites as s, i (s.url)}
  <div class="row"><span>{s.name}<small>{s.url}</small></span>
    <button class="icon" aria-label={t('siteRemove', s.name)} onclick={() => prefs.sites.splice(i, 1)}><Icon name="close" /></button></div>
{/each}
{#if others.length}
  <div class="known">{#each others as k (k.url)}<button onclick={() => prefs.sites.push(k)}>+ {k.name}</button>{/each}</div>
{/if}
<form onsubmit={add}>
  <input bind:value={name} type="text" placeholder={t('siteName')} aria-label={t('siteName')} autocomplete="off" />
  <input bind:value={url} type="text" inputmode="url" placeholder="https://site.org/%GDWORD%" aria-label={t('siteUrl')} autocomplete="off" autocapitalize="off" spellcheck="false" />
  <p>{t('siteAbout')}</p>
  <button class="plain" disabled={!right}>{t('siteAdd')}</button>
</form>

<style>
  .row {
    display: flex;
    align-items: center;
    min-height: 56px;
    padding: 8px 4px 8px 20px;
    border-bottom: 1px solid var(--line);
  }
  .row span {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    display: block;
    color: var(--dim);
    font-size: 13px;
  }
  .icon {
    color: var(--dim);
  }
  .known {
    display: flex;
    flex-wrap: wrap;
    padding: 12px 16px 0;
  }
  .known button {
    min-height: 38px;
    margin: 0 6px 6px 0;
    padding: 0 14px;
    border-radius: 19px;
    background: var(--soft);
    font-size: 14px;
  }
  form {
    padding: 10px 16px 16px;
  }
  input {
    display: block;
    width: 100%;
    height: 46px;
    margin-bottom: 8px;
    padding: 0 14px;
    border: 0;
    border-radius: 14px;
    background: var(--soft);
    color: var(--fg);
    font: inherit;
  }
  p {
    margin: 0 4px 10px;
    color: var(--dim);
    font-size: 13px;
  }
</style>
