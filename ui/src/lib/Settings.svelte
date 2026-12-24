<script lang="ts">
  // Categories and search over them. What there is to set is in options/options.svelte.ts.
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import { asked, findOptions, parts, shownIn, type Host, type PartId } from './options/options.svelte.ts';
  import Options from './options/Options.svelte';

  let { part, wide, onpart, ...host }: { part?: PartId; wide: boolean; onpart: (id: PartId) => void } & Host = $props();

  let seeking = $derived(!!asked.query.trim());
  let found = $derived(findOptions(asked.query));
  // A wide screen has room for a category beside the list.
  let open = $derived(parts.find((p) => p.id === (part ?? (wide ? 'look' : ''))));
  function choose(id: PartId) {
    asked.query = '';
    onpart(id);
  }
</script>

<div class={['settings', { wide }]}>
  {#if wide || !part}
    <div class="index">
      <h1>{t('settings')}</h1>
      <div class="seek">
        <Icon name="search" />
        <input bind:value={asked.query} type="text" inputmode="search" enterkeyhint="search" placeholder={t('setFind')} aria-label={t('setFind')}
          autocomplete="off" autocapitalize="off" spellcheck="false" onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
        {#if asked.query}<button class="icon" aria-label={t('clear')} onclick={() => (asked.query = '')}><Icon name="close" /></button>{/if}
      </div>
      {#if wide || !seeking}
        <div class="parts">
          {#each parts as p (p.id)}
            <button class={{ on: wide && !seeking && p.id === open?.id }} onclick={() => choose(p.id)}>
              <i><Icon name={p.icon} /></i><span><b>{t(p.name)}</b><small>{t(p.about)}</small></span>{#if !wide}<Icon name="forward" />{/if}
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
  <div class="body">
    {#if seeking && (wide || !part)}
      {#each found as f (f.part.id)}
        <h2><button onclick={() => choose(f.part.id)}>{t(f.part.name)}<Icon name="forward" /></button></h2>
        <Options options={f.options} {host} />
      {:else}
        <p role="status">{t('setNothing')}</p>
      {/each}
    {:else if open}
      {#if wide}<h1>{t(open.name)}</h1>{/if}
      {#key open.id}<Options options={shownIn(open.id)} {host} />{/key}
    {/if}
  </div>
</div>

<style>
  .settings {
    padding-bottom: 24px;
  }
  .wide {
    display: flex;
    align-items: flex-start;
  }
  .wide .index {
    width: 320px;
    flex: none;
  }
  .wide .body {
    flex: 1;
    min-width: 0;
  }
  h1 {
    font-size: 26px;
    line-height: 1.2;
    margin: 10px 24px 14px;
    word-break: break-word;
  }
  h2 {
    margin: 12px 24px 4px;
    font-size: 14px;
    color: var(--accent);
  }
  h2 button {
    display: flex;
    align-items: center;
    min-height: 40px;
    font-weight: 600;
    text-align: left;
  }
  h2 :global(svg) {
    width: 18px;
    height: 18px;
    margin-left: 2px;
  }
  .seek {
    display: flex;
    align-items: center;
    height: 46px;
    margin: 0 12px 14px;
    padding-left: 16px;
    border-radius: 16px;
    background: var(--soft);
    color: var(--dim);
  }
  .seek:focus-within {
    box-shadow: 0 0 0 2px var(--accent);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 12px;
    border: 0;
    outline: 0 !important;
    box-shadow: none !important;
    background: none;
    color: var(--fg);
    font: inherit;
  }
  input::placeholder {
    color: var(--dim);
  }
  .parts {
    margin: 0 12px;
    border-radius: 18px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  .parts button {
    display: flex;
    align-items: center;
    width: 100%;
    min-height: 68px;
    padding: 10px 14px 10px 16px;
    text-align: left;
  }
  .parts button + button {
    border-top: 1px solid var(--line);
  }
  .parts button:active,
  .parts .on {
    background: var(--soft);
  }
  .parts > button > :global(svg) {
    width: 20px;
    height: 20px;
    color: var(--dim);
  }
  i {
    flex: none;
    margin-right: 16px;
    color: var(--accent);
  }
  span {
    flex: 1;
    min-width: 0;
    word-break: break-word;
  }
  b {
    font-weight: 600;
  }
  small {
    display: block;
    margin-top: 1px;
    color: var(--dim);
    font-size: 13px;
  }
  p {
    margin: 12vh 40px;
    text-align: center;
    color: var(--dim);
  }
</style>
