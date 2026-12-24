<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title = '', onclose, children }: { title?: string; onclose: () => void; children: Snippet } = $props();
  let sheet: HTMLElement;
  $effect(() => sheet.focus());
</script>

<div class="shade" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="sheet" bind:this={sheet} role="dialog" aria-modal="true" aria-label={title} tabindex="-1">
    {#if title}<h2 dir="auto">{title}</h2>{/if}
    {@render children()}
  </div>
</div>

<style>
  .shade {
    position: fixed;
    inset: 0;
    z-index: 5;
    background: #0007;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    animation: fade 0.15s;
  }
  .sheet {
    width: 100%;
    max-width: 520px;
    max-height: 82%;
    overflow-y: auto;
    overscroll-behavior: contain;
    background: var(--card);
    border-radius: 24px 24px 0 0;
    padding: 12px 0 12px;
    padding: 12px 0 calc(12px + env(safe-area-inset-bottom));
    animation: rise 0.18s ease-out;
    outline: 0;
  }
  h2 {
    margin: 6px 24px 10px;
    font-size: 18px;
  }
  @media (min-width: 900px) {
    .shade {
      align-items: center;
    }
    .sheet {
      border-radius: 24px;
      max-width: 420px;
    }
  }
  @media (prefers-reduced-motion) {
    .shade,
    .sheet {
      animation: none;
    }
  }
  @keyframes fade {
    from {
      background: #0000;
    }
  }
  @keyframes rise {
    from {
      transform: translateY(40px);
      opacity: 0;
    }
  }
</style>
