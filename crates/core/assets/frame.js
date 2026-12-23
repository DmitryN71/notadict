// Runs inside every article frame. Talks to the app with postMessage only.
(() => {
  const post = (m) => parent.postMessage(m, '*');
  const root = document.documentElement;
  const dark = root.dataset.theme === 'dark';

  // Links. Capture phase, so that dictionary scripts cannot swallow them.
  addEventListener('click', (e) => {
    const a = e.target.closest?.('a[href], area[href]');
    if (!a) return;
    const href = a.getAttribute('href').trim();
    const scheme = (/^([a-z][a-z0-9+]*):/i.exec(href) || [])[1]?.toLowerCase();
    if (scheme === 'javascript') return;
    const jump = (id) => {
      const t = document.getElementById(id) || document.getElementsByName(id)[0];
      if (t) post({ type: 'scroll', y: t.getBoundingClientRect().top });
    };
    const text = (s) => { try { return decodeURIComponent(s); } catch { return s; } };
    e.preventDefault();
    if (href[0] === '#') {
      if (href.length > 1) jump(text(href.slice(1)));
    } else if (scheme === 'sound') {
      post({ type: 'sound', name: href });
    } else if (scheme === 'http' || scheme === 'https' || scheme === 'mailto') {
      post({ type: 'open', url: href });
    } else {
      const m = /^(?:(?:entry|bword|d):(?:\/\/)?)?([^#]*)(?:#(.*))?$/i.exec(href);
      const word = text(m[1]).replace(/\/$/, '');
      if (word) post({ type: 'lookup', word });
      else if (m[2]) jump(text(m[2]));
    }
  }, true);

  document.addEventListener('selectionchange', () => {
    post({ type: 'select', text: String(getSelection()).trim().slice(0, 200) });
  });

  // Dictionaries are drawn for white paper. In the dark theme keep their hues
  // but move lightness to where it can be read.
  const parse = (c) => {
    const m = c.match(/[\d.]+/g);
    if (!m || !c.startsWith('rgb')) return null;
    const [r, g, b, a = 1] = m.map(Number);
    const max = Math.max(r, g, b) / 255, min = Math.min(r, g, b) / 255, d = max - min;
    const l = (max + min) / 2;
    let h = 0;
    if (d) {
      const [x, y, z] = [r / 255, g / 255, b / 255];
      h = max === x ? ((y - z) / d + 6) % 6 : max === y ? (z - x) / d + 2 : (x - y) / d + 4;
    }
    // Perceived lightness: pure blue is darker than pure yellow.
    const y = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    return { h: h * 60, s: d ? d / (1 - Math.abs(2 * l - 1)) : 0, l, y, a };
  };
  const css = (c, s, l) => `hsla(${c.h.toFixed()},${(s * 100).toFixed()}%,${(l * 100).toFixed()}%,${c.a})`;

  // Raises lightness until the colour is bright to the eye, not just by number:
  // blue needs far more than yellow.
  function readable(c) {
    const s = Math.min(c.s, 0.75);
    const at = (n, l) => {
      const k = (n + c.h / 30) % 12;
      return l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    };
    let l = 0.6 + (1 - s) * 0.27;
    while (l < 0.88 && 0.299 * at(0, l) + 0.587 * at(8, l) + 0.114 * at(4, l) < 0.68) l += 0.02;
    return css(c, s, l);
  }

  function adapt() {
    const jobs = [];
    for (const el of [document.body, ...document.body.querySelectorAll('*')].slice(0, 20000)) {
      if (el.closest('svg') || el.tagName === 'IMG' || el.tagName === 'SCRIPT' || el.tagName === 'STYLE') continue;
      const st = getComputedStyle(el);
      const c = parse(st.color);
      if (c && c.y < 0.6) jobs.push([el, 'color', readable(c)]);
      const bg = parse(st.backgroundColor);
      if (bg && bg.a > 0.05 && bg.y > 0.4) {
        jobs.push([el, 'background-color', bg.l > 0.97 ? 'transparent' : css(bg, Math.min(bg.s, 0.4), 0.2)]);
      }
      for (const side of ['top', 'right', 'bottom', 'left']) {
        if (parseFloat(st[`border-${side}-width`]) > 0) {
          const b = parse(st[`border-${side}-color`]);
          if (b && b.a > 0.05) jobs.push([el, `border-${side}-color`, css(b, Math.min(b.s, 0.5), 0.35)]);
        }
      }
    }
    for (const [el, prop, value] of jobs) el.style.setProperty(prop, value, 'important');
  }

  let last = -1;
  const size = () => {
    const h = Math.ceil(root.getBoundingClientRect().height);
    if (h !== last) post({ type: 'size', height: (last = h) });
  };

  addEventListener('DOMContentLoaded', () => {
    for (const img of document.images) {
      const hide = () => { img.style.display = 'none'; };
      if (img.complete && !img.naturalWidth) hide(); else img.addEventListener('error', hide);
    }
    if (dark) adapt();
    new ResizeObserver(size).observe(root);
    size();
    // The first recording, so that the app can play it without a tap in here.
    const sound = document.querySelector('a[href^="sound:"]');
    post({ type: 'ready', sound: sound && sound.getAttribute('href') });
  });
})();
