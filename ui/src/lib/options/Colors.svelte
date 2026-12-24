<script lang="ts">
  import { t } from '../i18n';
  import { prefs } from '../settings.svelte.ts';
  import ThemeSwitch from './ThemeSwitch.svelte';

  // As in app.css.
  const own = {
    light: { bg: '#f5f3ef', card: '#fffefc', accent: '#12655f' },
    dark: { bg: '#141615', card: '#1e2120', accent: '#7fd1c8' },
  };
  let theme = $state<'light' | 'dark'>(document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light');
</script>

<ThemeSwitch bind:theme />
{#each [['bg', 'colorBg'], ['card', 'colorCard'], ['accent', 'colorAccent']] as const as [key, name] (key)}
  <div class="option">
    <span>{t(name)}</span>
    {#if prefs[theme][key]}<button class="act" onclick={() => delete prefs[theme][key]}>{t('reset')}</button>{/if}
    <input type="color" aria-label={t(name)} value={prefs[theme][key] ?? own[theme][key]} oninput={(e) => (prefs[theme][key] = e.currentTarget.value)} />
  </div>
{/each}

<style>
  input {
    width: 52px;
    height: 36px;
    padding: 0;
    border: 0;
    background: none;
  }
</style>
