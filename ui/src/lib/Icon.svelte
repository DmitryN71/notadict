<script lang="ts" module>
  const paths = {
    search: 'M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM15.3 15.3 20 20',
    close: 'M6 6l12 12M18 6 6 18',
    back: 'M15 5l-7 7 7 7',
    forward: 'M9 5l7 7-7 7',
    down: 'M6 9l6 6 6-6',
    speak: 'M4 9.5v5h3.5L12 18.5v-13L7.5 9.500ZM15.500 9a4 4 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11',
    theme: 'M20 14.500A8.500 8.500 0 0 1 9.500 4a8.500 8.500 0 1 0 10.500 10.500Z',
    books: 'M5 4h4v16H5ZM9 4h4v16H9ZM14.200 5l3.800-1 3 15-3.800 1Z',
    drag: 'M5 9h14M5 15h14',
    plus: 'M12 5v14M5 12h14',
    trash: 'M5 7h14M10 7V4.500h4V7M7 7l1 13h8l1-13',
  };
  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true"><path d={paths[name]} /></svg>

<style>
  svg {
    width: 24px;
    height: 24px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
    display: block;
    flex: none;
  }
</style>
