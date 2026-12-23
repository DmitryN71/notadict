<script lang="ts">
  import { t } from './i18n';
  import { noteOf, setNote } from './notes.svelte';

  let { word, onclose }: { word: string; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally
  const old = noteOf(word);
  let mine = $state(old?.mine ?? '');
  let text = $state(old?.text ?? '');
  let first: HTMLInputElement;
  $effect(() => first.focus());
  function save(e: Event) {
    e.preventDefault();
    setNote(word, mine, text);
    onclose();
  }
</script>

<form onsubmit={save}>
  <label>{t('noteMine')}<input bind:this={first} bind:value={mine} type="text" maxlength="300" autocomplete="off" /></label>
  <label>{t('noteText')}<textarea bind:value={text} rows="4" maxlength="4000"></textarea></label>
  <div>
    {#if old}<button type="button" class="plain" onclick={() => { setNote(word, '', ''); onclose(); }}>{t('noteRemove')}</button>{/if}
    <button class="primary" disabled={!old && !mine.trim() && !text.trim()}>{t('save')}</button>
  </div>
</form>

<style>
  form {
    padding: 0 20px 8px;
  }
  label {
    display: block;
    margin-bottom: 12px;
    color: var(--dim);
    font-size: 14px;
  }
  input,
  textarea {
    display: block;
    width: 100%;
    margin-top: 6px;
    padding: 11px 14px;
    border: 0;
    border-radius: 14px;
    background: var(--soft);
    color: var(--fg);
    font: inherit;
    font-size: 16px;
    resize: vertical;
  }
  div {
    display: flex;
    justify-content: flex-end;
  }
  div button {
    margin-left: 10px;
  }
</style>
