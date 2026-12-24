<script lang="ts">
  // Which theme the settings below are for.
  import { t } from '../i18n';
  let { theme = $bindable() }: { theme: 'light' | 'dark' } = $props();
</script>

<div class="switch">
  {#each [['light', 'themeLight'], ['dark', 'themeDark']] as const as [id, name] (id)}
    <button class={{ on: theme === id }} aria-pressed={theme === id} onclick={() => (theme = id)}>{t(name)}</button>
  {/each}
</div>

<style>
  .switch {
    display: flex;
    margin: 12px 16px 4px;
    padding: 3px;
    border-radius: 14px;
    background: var(--soft);
  }
  button {
    flex: 1;
    min-width: 0;
    min-height: 38px;
    padding: 4px 8px;
    border-radius: 11px;
    font-size: 15px;
    color: var(--dim);
    word-break: break-word;
  }
  .on {
    background: var(--card);
    box-shadow: var(--shadow);
    color: var(--fg);
    font-weight: 600;
  }
</style>
