/**
 * Captions of a bar get smaller until they fit. When even the smallest do not,
 * only that of the open section stays. Those marked with `data-cap="any"` may be cut:
 * they are words of any length.
 */
export function fit(bar: HTMLElement) {
  const cut = () => [].some.call(bar.querySelectorAll('[data-cap=""]'), (x: HTMLElement) => x.scrollWidth > x.clientWidth);
  bar.classList.remove('terse');
  for (const size of [11, 10, 9]) {
    bar.style.fontSize = `${size}px`;
    if (!cut()) return;
  }
  bar.classList.add('terse');
}
