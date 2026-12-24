<script lang="ts">
  // Which of the articles on the page is meant.
  import type { Article } from './article';
  import DictIcon from './DictIcon.svelte';
  import { t } from './i18n';
  import Icon from './Icon.svelte';

  let { articles, current, dark, onpick }: {
    articles: Article[];
    /** The dictionary on the screen. */
    current: string;
    dark: boolean;
    onpick: (list: Article[]) => void;
  } = $props();
</script>

{#each articles as a (a.id)}
  <button onclick={() => onpick([a])}>
    <DictIcon id={a.id} name={a.name} {dark} size={24} />
    <span>{a.name}{#if a.id === current}<small>{t('articleHere')}</small>{/if}</span>
  </button>
{/each}
<button class="all" onclick={() => onpick(articles)}><Icon name="list" /><span>{t('articlesAll', String(articles.length))}</span></button>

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
  span {
    flex: 1;
    min-width: 0;
    margin-left: 14px;
  }
  small {
    display: block;
    color: var(--accent);
    font-size: 13px;
  }
  .all {
    margin-top: 6px;
    border-top: 1px solid var(--line);
  }
</style>
