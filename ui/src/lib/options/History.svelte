<script lang="ts">
  import { t } from '../i18n';
  import type { Host } from './options.svelte.ts';
  let { host }: { host: Host } = $props();
</script>

<div class="option">
  <span>{t('history')}<small>{host.history}</small></span>
  <button class="act" disabled={!host.history} onclick={host.onsave}>{t('save')}</button>
  <button class="act" disabled={!host.history} onclick={host.onclear}>{t('clear')}</button>
</div>
