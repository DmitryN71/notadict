<script module lang="ts">
  import { backend } from './backend';

  const known = new Map<string, Promise<string>>();
  function find(id: string) {
    let icon = known.get(id);
    if (!icon) {
      icon = backend.call('icon', { id }).then((i) => (i ? `data:${i.mime};base64,${i.data}` : ''));
      // Asked again later: the dictionary may not be ready yet.
      icon.catch(() => known.delete(id));
      known.set(id, icon);
    }
    return icon;
  }
</script>

<script lang="ts">
  // The dictionary's own picture, or the first letter of its name.
  let { id, name, dark, ready = true, size = 32 }: { id: string; name: string; dark: boolean; ready?: boolean; size?: number } = $props();

  let src = $state('');
  $effect(() => {
    if (!ready) return;
    let stale = false;
    find(id).then((s) => !stale && (src = s), () => {});
    return () => (stale = true);
  });
  let hue = $derived(parseInt(id.slice(0, 6), 16) % 360);
  let letter = $derived(([...name].find((c) => /\d/.test(c) || c.toLowerCase() !== c.toUpperCase() || c > '\u05d0') ?? '?').toUpperCase());
</script>

{#if src}
  <img {src} alt="" style:width={`${size}px`} style:height={`${size}px`} onerror={() => (src = '')} />
{:else}
  <span aria-hidden="true" style:width={`${size}px`} style:height={`${size}px`} style:font-size={`${size * 0.5}px`}
    style:background={`hsl(${hue}, ${dark ? '32%, 26%' : '58%, 87%'})`} style:color={`hsl(${hue}, ${dark ? '50%, 80%' : '60%, 27%'})`}>{letter}</span>
{/if}

<style>
  img,
  span {
    flex: none;
    border-radius: 28%;
  }
  img {
    object-fit: contain;
  }
  span {
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: 650;
  }
</style>
