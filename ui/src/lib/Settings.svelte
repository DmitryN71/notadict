<script lang="ts">
  import { backend, native } from './backend';
  import { t, type Key } from './i18n';
  import { prefs, type Prefs } from './settings.svelte';
  import { pack, unpack } from './backup';
  import SiteList from './SiteList.svelte';

  let { history, onsave, onclear, onsay }: { history: number; onsave: () => void; onclear: () => void; onsay: (text: string) => void } = $props();

  type Of<T> = { [K in keyof Prefs]: Prefs[K] extends T ? K : never }[keyof Prefs];
  const deep = [[0, t('no')], ...[1, 2, 3, 4, 5, 6, 7, 8].map((n) => [n, String(n)] as const), [9, '9']] as const;
  const android = native && /Android/.test(navigator.userAgent);
  let picker: HTMLInputElement;
  async function saveAll() {
    const name = `${__APP_NAME__} ${new Date().toISOString().slice(0, 10)}.json`;
    if (await backend.save(name, pack()).catch(() => false)) onsay(t('saved'));
  }
  async function loadAll() {
    const text = await picker.files?.[0]?.text();
    picker.value = '';
    if (text === undefined || !confirm(t('backupAsk'))) return;
    // Everything on the screen comes from what was replaced.
    if (unpack(text)) location.reload();
    else onsay(t('backupBad'));
  }
  const few = [1, 2, 3, 5, 7, 10, 15, 20].map((n) => [n, String(n)] as const);
</script>

{#snippet toggle(key: Of<boolean>, name: Key, about?: Key)}
  <label class="row">
    <span>{t(name)}{#if about}<small>{t(about)}</small>{/if}</span>
    <input type="checkbox" role="switch" bind:checked={prefs[key] as boolean} />
  </label>
{/snippet}
{#snippet choose(key: Of<number>, name: Key, options: readonly (readonly [number, string])[], about?: Key)}
  <label class="row">
    <span>{t(name)}{#if about}<small>{t(about)}</small>{/if}</span>
    <select bind:value={prefs[key]}>{#each options as [v, text] (v)}<option value={v}>{text}</option>{/each}</select>
  </label>
{/snippet}
{#snippet color(theme: 'light' | 'dark', key: 'bg' | 'card' | 'accent', name: Key, now: string)}
  <div class="row">
    <span>{t(name)}</span>
    {#if prefs[theme][key]}<button class="reset" onclick={() => delete prefs[theme][key]}>{t('reset')}</button>{/if}
    <input type="color" aria-label={t(name)} value={prefs[theme][key] ?? now} oninput={(e) => (prefs[theme][key] = e.currentTarget.value)} />
  </div>
{/snippet}

<div class="settings">
  <h1>{t('settings')}</h1>

  <h2>{t('setArticle')}</h2>
  <section>
    <label class="row wrap">
      <span>{t('fontSize')}</span><output>{prefs.scale}%</output>
      <input type="range" min="50" max="300" step="5" bind:value={prefs.scale} />
    </label>
    {@render toggle('extra', 'setExtra', 'setExtraAbout')}
    {@render toggle('condensed', 'setCondensed', 'setCondensedAbout')}
    {@render toggle('stress', 'setStress', 'setStressAbout')}
    {@render choose('colors', 'setColors', [[0, t('colorsOwn')], [1, t('colorsDark')], [2, t('colorsAll')]])}
    {@render toggle('colored', 'setColored', 'setColoredAbout')}
    {@render choose('collapseAfter', 'setCollapse', [[0, t('all')], ...few])}
    {@render choose('stopAfter', 'setStop', [[0, t('all')], ...few])}
  </section>

  <h2>{t('setActions')}</h2>
  <section>
    {@render toggle('tapWord', 'setTap', 'setTapAbout')}
    {@render toggle('autoplay', 'setAutoplay', 'setAutoplayAbout')}
    <label class="row">
      <span>{t('setArrows')}<small>{t('setArrowsAbout')}</small></span>
      <select value={prefs.reader ? prefs.arrows || 'pages' : prefs.arrows} onchange={(e) => (prefs.arrows = e.currentTarget.value as Prefs['arrows'])}>
        {#if !prefs.reader}<option value="">{t('off')}</option>{/if}
        <option value="dicts">{t('arrowsDicts')}</option><option value="pages">{t('arrowsPages')}</option>
      </select>
    </label>
    {#if android}{@render toggle('volumeKeys', 'setVolume')}{/if}
    {@render toggle('hideBars', 'setHideBars')}
    {#if android}{@render toggle('popupFull', 'setPopupFull', 'setPopupFullAbout')}{/if}
  </section>

  <h2>{t('tabs')}</h2>
  <section>
    <label class="row">
      <span>{t('setTabs')}<small>{t('setTabsAbout')}</small></span>
      <select bind:value={prefs.tabs}><option value="strip">{t('tabsStrip')}</option><option value="cards">{t('tabsCards')}</option></select>
    </label>
    {@render toggle('holdTab', 'setHoldTab', prefs.holdTab ? 'setHoldTabOn' : 'setHoldTabOff')}
    {@render toggle('tabsBehind', 'setBehind', 'setBehindAbout')}
  </section>

  <h2>{t('setSearch')}</h2>
  <section>
    {@render choose('deep', 'setDeep', deep, 'setDeepAbout')}
    {@render choose('matches', 'setMatches', [20, 50, 100, 200, 500].map((n) => [n, String(n)] as const))}
    {@render choose('historySize', 'setHistory', [[0, t('off')], ...[50, 100, 250, 500, 1000].map((n) => [n, String(n)] as const)])}
    {@render toggle('stats', 'setStats', 'setStatsAbout')}
    <div class="row">
      <span>{t('history')}<small>{history}</small></span>
      <button class="reset" disabled={!history} onclick={onsave}>{t('save')}</button>
      <button class="reset" disabled={!history} onclick={onclear}>{t('clear')}</button>
    </div>
  </section>

  <h2>{t('backup')}</h2>
  <section>
    <div class="row wrap">
      <span><small>{t('backupAbout')}</small></span>
      <button class="reset" onclick={saveAll}>{t('save')}</button>
      <button class="reset" onclick={() => picker.click()}>{t('backupLoad')}</button>
      <input bind:this={picker} type="file" accept=".json,application/json" hidden onchange={loadAll} />
    </div>
  </section>

  <h2>{t('sites')}</h2>
  <section><SiteList /></section>

  <h2>{t('setLook')}</h2>
  <section>
    <label class="row">
      <span>{t('setTheme')}</span>
      <select bind:value={prefs.theme}>
        <option value="">{t('themeSystem')}</option><option value="light">{t('themeLight')}</option><option value="dark">{t('themeDark')}</option>
      </select>
    </label>
    {@render toggle('reader', 'setReader', 'setReaderAbout')}
  </section>
  {#each [['light', 'lightColors', '#f5f3ef', '#fffefc', '#12655f'], ['dark', 'darkColors', '#141615', '#1e2120', '#7fd1c8']] as const as [theme, title, bg, card, accent] (theme)}
    <details>
      <summary>{t(title)}</summary>
      <section>
        {@render color(theme, 'bg', 'colorBg', bg)}
        {@render color(theme, 'card', 'colorCard', card)}
        {@render color(theme, 'accent', 'colorAccent', accent)}
        <label class="row wrap">
          <span>{t('customCss')}<small>{t('customCssAbout')}</small></span>
          <textarea rows="5" spellcheck="false" autocapitalize="off" placeholder={'.heads h3 { font-size: 1.6em }\na { color: #304ffe }'}
            bind:value={prefs[theme === 'light' ? 'cssLight' : 'cssDark']}></textarea>
        </label>
      </section>
    </details>
  {/each}
</div>

<style>
  .settings {
    padding-bottom: 24px;
  }
  h1 {
    font-size: 26px;
    margin: 10px 24px 14px;
  }
  h2,
  summary {
    margin: 20px 24px 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--accent);
  }
  summary {
    cursor: pointer;
    padding: 8px 0;
    margin-bottom: 0;
  }
  section {
    margin: 0 12px;
    border-radius: 18px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 56px;
    padding: 9px 16px;
  }
  .row + .row {
    border-top: 1px solid var(--line);
  }
  .wrap {
    flex-wrap: wrap;
  }
  span {
    flex: 1;
    min-width: 0;
  }
  small {
    display: block;
    margin-top: 2px;
    color: var(--dim);
    font-size: 13px;
  }
  select {
    max-width: 46%;
  }
  output {
    color: var(--dim);
  }
  input[type='range'],
  textarea {
    width: 100%;
  }
  input[type='range'] {
    accent-color: var(--accent);
    height: 32px;
    margin: 0;
  }
  input[type='color'] {
    width: 52px;
    height: 36px;
    padding: 0;
    border: 0;
    background: none;
  }
  textarea {
    font: 13px/1.5 monospace;
    padding: 10px 12px;
    border: 0;
    border-radius: 12px;
    background: var(--soft);
    color: var(--fg);
    resize: vertical;
  }
  .reset {
    color: var(--accent);
    padding: 8px;
  }
</style>
