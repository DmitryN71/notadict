<script lang="ts">
  import { backend, type Dict } from './backend';
  import { t } from './i18n';
  import Icon from './Icon.svelte';

  let { dicts = $bindable(), working, busy, onadd, onremove }: {
    dicts: Dict[];
    /** Id of the dictionary being indexed. */
    working: string;
    busy: string;
    onadd: (files?: File[]) => void;
    onremove: (d: Dict) => void;
  } = $props();

  let folderInput = $state<HTMLInputElement>();
  let fileInput = $state<HTMLInputElement>();
  let list = $state<HTMLElement>();
  let dragged = $state('');

  const save = () =>
    backend.call('arrange', { order: dicts.map((d) => d.id), off: dicts.filter((d) => !d.enabled).map((d) => d.id) });

  function drag(e: PointerEvent, id: string) {
    dragged = id;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!dragged || !list) return;
    const from = dicts.findIndex((d) => d.id === dragged);
    const rows = [...list.children].map((r) => r.getBoundingClientRect());
    // Swap once the pointer passes the middle of a neighbour.
    let to = from;
    while (to > 0 && e.clientY < rows[to - 1].top + rows[to - 1].height / 2) to--;
    while (to < rows.length - 1 && e.clientY > rows[to + 1].top + rows[to + 1].height / 2) to++;
    if (to !== from) dicts.splice(to, 0, ...dicts.splice(from, 1));
  }
  function drop() {
    if (dragged) void save();
    dragged = '';
  }
  function shift(e: KeyboardEvent, i: number) {
    const to = e.key === 'ArrowUp' ? i - 1 : e.key === 'ArrowDown' ? i + 1 : -1;
    if (to < 0 || to >= dicts.length) return;
    e.preventDefault();
    dicts.splice(to, 0, ...dicts.splice(i, 1));
    void save();
  }

  const picked = (e: Event) => {
    const input = e.currentTarget as HTMLInputElement;
    onadd([...(input.files ?? [])]);
    input.value = '';
  };
  const status = (d: Dict) =>
    d.id === working ? t('indexing') : d.state === 'new' ? t('waiting') : d.state === 'error' ? d.error : `${d.words.toLocaleString()} ${t('words')}`;
</script>

{#if dicts.length === 0}
  <div class="welcome">
    <img src="./icon.svg" alt="" />
    <h2>{t('welcome')}</h2>
    <p>{backend.copies ? t('welcomeWeb') : t('welcomeApp')}</p>
    <p class="dim">{t('formats')}</p>
  </div>
{:else}
  <ul bind:this={list}>
    {#each dicts as d, i (d.id)}
      <li class={{ dragged: d.id === dragged, off: !d.enabled }}>
        <button
          class="grip" aria-label={t('drag')} onpointerdown={(e) => drag(e, d.id)} onpointermove={move}
          onpointerup={drop} onpointercancel={drop} onkeydown={(e) => shift(e, i)}><Icon name="drag" /></button>
        <div class="text">
          <b>{d.name}</b>
          <small class={{ bad: d.state === 'error' }}><em>{d.format}</em> {status(d)}</small>
          {#if d.id === working}<div class="bar"></div>{/if}
        </div>
        {#if backend.copies}
          <button class="icon" aria-label={t('remove')} onclick={() => onremove(d)}><Icon name="trash" /></button>
        {/if}
        <input type="checkbox" role="switch" aria-label={d.name} bind:checked={d.enabled} onchange={save} />
      </li>
    {/each}
  </ul>
{/if}

{#if busy}<p class="busy">{busy}</p>{/if}

<div class="actions">
  {#if backend.copies}
    <button class="primary" disabled={!!busy} onclick={() => fileInput?.click()}>{t('addFiles')}</button>
    <button class="plain" disabled={!!busy} onclick={() => folderInput?.click()}>{t('addFolder')}</button>
    <input bind:this={fileInput} type="file" multiple hidden onchange={picked} />
    <input bind:this={folderInput} type="file" webkitdirectory hidden onchange={picked} />
  {:else}
    <button class="primary" disabled={!!busy} onclick={() => onadd()}>{t('addFolder')}</button>
  {/if}
</div>

<style>
  .welcome {
    text-align: center;
    padding: 12vh 32px 8px;
    max-width: 420px;
    margin: auto;
  }
  .welcome img {
    width: 84px;
  }
  h2 {
    margin: 20px 0 8px;
    font-size: 22px;
  }
  .welcome p {
    margin: 8px 0;
    line-height: 1.5;
  }
  .dim {
    color: var(--dim);
    font-size: 14px;
  }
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
    min-height: 64px;
    padding-right: 16px;
    background: var(--card);
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  li.dragged {
    background: var(--soft);
  }
  .off .text {
    opacity: 0.5;
  }
  .grip {
    width: 48px;
    align-self: stretch;
    display: grid;
    place-items: center;
    color: var(--dim);
    touch-action: none;
    cursor: grab;
  }
  .text {
    flex: 1;
    min-width: 0;
    padding: 10px 8px 10px 0;
  }
  b {
    display: block;
    font-weight: 550;
    line-height: 1.3;
    overflow-wrap: anywhere;
  }
  small {
    color: var(--dim);
    font-size: 13px;
  }
  em {
    font-style: normal;
    font-weight: 600;
    margin-right: 4px;
  }
  .bad {
    color: var(--bad);
  }
  .bar {
    height: 3px;
    border-radius: 2px;
    margin-top: 6px;
    background: linear-gradient(90deg, transparent, var(--accent), transparent) 0 / 40% 100% no-repeat var(--soft);
    animation: run 1.1s linear infinite;
  }
  @keyframes run {
    from {
      background-position-x: -60%;
    }
    to {
      background-position-x: 160%;
    }
  }
  input[role='switch'] {
    appearance: none;
    width: 46px;
    height: 28px;
    margin: 0 0 0 8px;
    border-radius: 14px;
    background: var(--off);
    position: relative;
    transition: background 0.15s;
    flex: none;
    cursor: pointer;
  }
  input[role='switch']::after {
    content: '';
    position: absolute;
    inset: 4px auto 4px 4px;
    width: 20px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s;
  }
  input[role='switch']:checked {
    background: var(--accent);
  }
  input[role='switch']:checked::after {
    transform: translateX(18px);
  }
  .busy {
    text-align: center;
    color: var(--dim);
    margin: 16px 24px 0;
    overflow-wrap: anywhere;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    padding: 20px 16px;
  }
</style>
