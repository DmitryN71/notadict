<script lang="ts">
  // What the reader wrote about a word, above the dictionaries.
  import { t } from './i18n';
  import Icon from './Icon.svelte';
  import { noteOf } from './notes.svelte';

  let { word, onedit }: { word: string; onedit: () => void } = $props();
  let note = $derived(noteOf(word));
</script>

{#if note}
  <button class="note" aria-label={t('noteEdit')} onclick={onedit}>
    <span>{#if note.mine}<b>{note.mine}</b>{/if}{#if note.text}<small>{note.text}</small>{/if}</span><Icon name="pencil" />
  </button>
{/if}

<style>
  .note {
    display: flex;
    align-items: center;
    width: calc(100% - 20px);
    margin: 0 10px 10px;
    padding: 10px 14px 10px 16px;
    border-radius: 16px;
    background: var(--card);
    box-shadow: var(--shadow), inset 4px 0 0 var(--accent);
    text-align: left;
  }
  span {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  b {
    display: block;
    font-size: 17px;
    font-weight: 600;
  }
  small {
    font-size: 14px;
    color: var(--dim);
  }
  .note > :global(svg) {
    width: 18px;
    height: 18px;
    margin-left: 10px;
    color: var(--dim);
  }
</style>
