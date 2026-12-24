<script lang="ts">
  // Settings in cards. Those that draw a card of their own come under their names.
  import { t } from '../i18n';
  import { prefs } from '../settings.svelte.ts';
  import { aboutOf, type Host, type Option } from './options.svelte.ts';

  let { options, host }: { options: Option[]; host: Host } = $props();

  const isBlock = (o: Option) => o.kind === 'view' && !!o.block;
  let cards = $derived.by(() => {
    const all: Option[][] = [];
    for (const o of options) {
      const last = all[all.length - 1];
      if (last && !isBlock(o) && !isBlock(last[0])) last.push(o);
      else all.push([o]);
    }
    return all;
  });
  const set = (key: string, value: unknown) => ((prefs as Record<string, unknown>)[key] = value);
</script>

{#each cards as card (card[0].name)}
  {#if isBlock(card[0])}<h3>{t(card[0].name)}</h3>{/if}
  <section>
    {#each card as o (o.name)}
      {#if o.kind === 'view'}
        <o.view {host} />
      {:else}
        <label class="option">
          <span>{t(o.name)}{#if aboutOf(o)}<small>{t(aboutOf(o)!)}</small>{/if}</span>
          {#if o.kind === 'toggle'}
            <input type="checkbox" role="switch" checked={prefs[o.key]} onchange={(e) => set(o.key, e.currentTarget.checked)} />
          {:else}
            <select bind:value={() => o.now?.() ?? prefs[o.key], (v) => set(o.key, v)}>
              {#each o.choices() as [v, text] (v)}<option value={v}>{text}</option>{/each}
            </select>
          {/if}
        </label>
      {/if}
    {/each}
  </section>
{/each}

<style>
  h3 {
    margin: 20px 24px 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--dim);
  }
  section {
    margin: 0 12px 12px;
    border-radius: 18px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  /* One row, also for the components in this folder. */
  section :global(.option) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    width: 100%;
    min-height: 56px;
    padding: 9px 16px;
    text-align: left;
  }
  section > :global(.option + .option) {
    border-top: 1px solid var(--line);
  }
  /* With large letters what is on the right goes to the next line. */
  section :global(.option > span) {
    flex: 1 1 6em;
    min-width: 0;
    word-break: break-word;
  }
  section :global(.option small) {
    display: block;
    margin-top: 2px;
    color: var(--dim);
    font-size: 13px;
  }
  section :global(.option .act) {
    min-height: 40px;
    margin: 0 -8px;
    padding: 8px;
    color: var(--accent);
  }
  select {
    max-width: 100%;
  }
  :global(.nogap) section :global(.option > * + *) {
    margin-left: 12px;
  }
</style>
