<script lang="ts" generics="T extends { id: string }">
  // Rows that change places when dragged by the handle, or with arrow keys.
  import type { Snippet } from 'svelte';
  import { t } from './i18n';
  import Icon from './Icon.svelte';

  let { items, row, onmove, ondone }: {
    items: T[];
    row: Snippet<[T]>;
    onmove: (from: number, to: number) => void;
    /** The row was put down. */
    ondone?: () => void;
  } = $props();

  let list: HTMLElement;
  let dragged = $state('');

  function drag(e: PointerEvent, id: string) {
    dragged = id;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!dragged) return;
    const from = items.findIndex((d) => d.id === dragged);
    const rows = [...list.children].map((r) => r.getBoundingClientRect());
    // Swap once the pointer passes the middle of a neighbour.
    let to = from;
    while (to > 0 && e.clientY < rows[to - 1].top + rows[to - 1].height / 2) to--;
    while (to < rows.length - 1 && e.clientY > rows[to + 1].top + rows[to + 1].height / 2) to++;
    if (to !== from) onmove(from, to);
  }
  function drop() {
    if (dragged) ondone?.();
    dragged = '';
  }
  function shift(e: KeyboardEvent, i: number) {
    const to = e.key === 'ArrowUp' ? i - 1 : e.key === 'ArrowDown' ? i + 1 : -1;
    if (to < 0 || to >= items.length) return;
    e.preventDefault();
    onmove(i, to);
    ondone?.();
  }
</script>

<ul bind:this={list}>
  {#each items as item, i (item.id)}
    <li class={{ dragged: item.id === dragged }}>
      <button class="grip" aria-label={t('drag')} onpointerdown={(e) => drag(e, item.id)} onpointermove={move} onpointerup={drop}
        onpointercancel={drop} onkeydown={(e) => shift(e, i)}><Icon name="drag" /></button>
      {@render row(item)}
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 4px 12px;
    padding: 0;
    border-radius: 18px;
    background: var(--card);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  li {
    display: flex;
    align-items: center;
    min-height: 60px;
    background: var(--card);
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  li.dragged {
    background: var(--soft);
  }
  .grip {
    flex: none;
    width: 40px;
    align-self: stretch;
    display: grid;
    place-items: center;
    color: var(--dim);
    touch-action: none;
    cursor: grab;
  }
</style>
