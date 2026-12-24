/**
 * Captions of a bar get smaller until they fit. When even the smallest do not,
 * all of them go: a bar where only some buttons have names looks broken.
 * Those marked with `data-cap="any"` may be cut: they are words of any length.
 */
export function fit(bar: HTMLElement) {
  // scrollWidth is rounded, and half a pixel is enough for an ellipsis.
  const text = document.createRange();
  const cut = () => [].some.call(bar.querySelectorAll('[data-cap=""]'), (x: HTMLElement) => {
    text.selectNodeContents(x);
    return text.getBoundingClientRect().width > x.getBoundingClientRect().width + 0.1;
  });
  bar.classList.remove('terse');
  for (const size of [11, 10, 9]) {
    bar.style.fontSize = `${size}px`;
    if (!cut()) return;
  }
  bar.classList.add('terse');
}
