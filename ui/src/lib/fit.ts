/**
 * Captions of a bar get smaller until they fit. When that is not enough, as with
 * large letters of the system, long ones take room from short ones. They never go
 * away by themselves: that would look as if their switch did not work.
 * Those marked with `data-cap="any"` may be cut: they are words of any length.
 */
export function fit(bar: HTMLElement) {
  // scrollWidth is rounded, and half a pixel is enough for an ellipsis.
  const text = document.createRange();
  const cut = () => [].some.call(bar.querySelectorAll('[data-cap=""]'), (x: HTMLElement) => {
    text.selectNodeContents(x);
    return text.getBoundingClientRect().width > x.getBoundingClientRect().width + 0.1;
  });
  for (const [size, snug] of [[11, false], [10, false], [11, true], [10, true], [9, true], [8, true]] as const) {
    bar.classList.toggle('snug', snug);
    bar.style.fontSize = `${size}px`;
    if (!cut()) return;
  }
}
