<script lang="ts">
  // What can be done with one article. The sheet around it bears the name of its dictionary.
  import { readable, type Article } from './article';
  import { t } from './i18n';
  import Icon from './Icon.svelte';

  let { article, voice, several, oncopy, onshare, onplay, ononly, onmute, onabout }: {
    article: Article;
    /** It has a recording. */
    voice: boolean;
    /** There are other dictionaries on the page. */
    several: boolean;
    oncopy: () => void;
    onshare: () => void;
    onplay: () => void;
    ononly: () => void;
    onmute: () => void;
    onabout: () => void;
  } = $props();
</script>

{#if readable(article)}
  <button onclick={oncopy}><Icon name="copy" />{t('articleCopy', article.words.join(', '))}</button>
  <button onclick={onshare}><Icon name="share" />{t('articleShare', article.words.join(', '))}</button>
{/if}
{#if voice}<button onclick={onplay}><Icon name="speak" />{t('articlePlay')}</button>{/if}
{#if several}
  <button onclick={ononly}><Icon name="only" />{t('articleOnly')}</button>
  <button onclick={onmute}><Icon name="hide" />{t('articleMute')}</button>
{/if}
<button onclick={onabout}><Icon name="books" />{t('articleAbout')}</button>

<style>
  button {
    display: flex;
    align-items: center;
    width: 100%;
    min-height: 48px;
    padding: 8px 24px;
    text-align: left;
    overflow-wrap: anywhere;
  }
  button:active {
    background: var(--soft);
  }
  button > :global(svg) {
    margin-right: 18px;
  }
</style>
