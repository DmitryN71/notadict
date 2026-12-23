// Runs inside every article frame. Talks to the app with postMessage only.
(() => {
  const post = (m) => parent.postMessage(m, '*');
  const root = document.documentElement;
  const dark = root.dataset.theme === 'dark';

  // ---- Links
  const text = (s) => { try { return decodeURIComponent(s); } catch { return s; } };
  /** The word and the place on its page that a link leads to; null for other links. */
  function target(href) {
    if (/^(?!entry:|bword:|d:)[a-z][a-z0-9+]*:/i.test(href)) return null;
    const m = /^(?:(?:entry|bword|d):(?:\/\/)?)?([^#]*)(?:#(.*))?$/i.exec(href);
    return { word: text(m[1]).replace(/\/$/, ''), place: text(m[2] || '') };
  }
  function follow(e) {
    const a = e.target.closest?.('a[href], area[href]');
    if (!a || (e.type === 'auxclick' && e.button !== 1)) return;
    const href = a.getAttribute('href').trim();
    if (/^javascript:/i.test(href)) return;
    e.preventDefault();
    if (held) return;
    const to = target(href);
    if (to && to.word) post({ type: 'lookup', word: to.word, apart: e.ctrlKey || e.metaKey || e.button === 1 });
    else if (to) {
      const t = to.place && (document.getElementById(to.place) || document.getElementsByName(to.place)[0]);
      if (t) post({ type: 'scroll', y: t.getBoundingClientRect().top });
    } else if (/^sound:/i.test(href)) post({ type: 'sound', name: href });
    else if (/^(https?|mailto):/i.test(href)) post({ type: 'open', url: href });
  }
  // Capture phase, so that dictionary scripts cannot swallow them.
  addEventListener('click', follow, true);
  addEventListener('auxclick', follow, true);

  document.addEventListener('selectionchange', () => {
    post({ type: 'select', text: String(getSelection()).trim().slice(0, 200) });
  });

  // ---- Text as the reader sees it: text nodes with null wherever a line ends.
  const inline = (el) => getComputedStyle(el).display.startsWith('inline');
  function texts(top) {
    const out = [];
    const walk = (el) => {
      for (const n of el.childNodes) {
        if (n.nodeType === 3) out.push(n);
        else if (n.nodeType !== 1 || /^(SCRIPT|STYLE|SVG)$/i.test(n.tagName)) continue;
        else if (n.tagName === 'BR') out.push(null);
        else if (getComputedStyle(n).display !== 'none') {
          const line = !inline(n);
          if (line) out.push(null);
          walk(n);
          if (line) out.push(null);
        }
      }
    };
    walk(top);
    return out;
  }

  // ---- A tap on a word looks it up.
  const letter = /[\p{L}\p{M}\p{N}'’-]/u;
  function wordAt(x, y) {
    const r = document.caretRangeFromPoint?.(x, y);
    const p = r ? null : document.caretPositionFromPoint?.(x, y);
    const node = r ? r.startContainer : p?.offsetNode;
    const at = r ? r.startOffset : p?.offset;
    if (node?.nodeType !== 3) return '';
    let block = node.parentElement;
    while (inline(block) && block.parentElement) block = block.parentElement;
    // The word may be split between elements: a stressed vowel has its own.
    const list = texts(block);
    const me = list.indexOf(node);
    if (me < 0) return '';
    const range = document.createRange();
    const edge = (step) => {
      let i = me, o = at;
      for (;;) {
        const s = list[i].data;
        const next = step < 0 ? o - 1 : o;
        if (next >= 0 && next < s.length) {
          // Halves of a surrogate pair count as letters.
          if (!letter.test(s[next]) && !/[\ud800-\udfff]/.test(s[next])) return [list[i], o];
          o += step;
        } else if (list[i + step]) {
          i += step;
          o = step < 0 ? list[i].length : 0;
        } else return [list[i], o];
      }
    };
    range.setStart(...edge(-1));
    range.setEnd(...edge(1));
    if (![...range.getClientRects()].some((b) => x >= b.left - 3 && x <= b.right + 3 && y >= b.top - 3 && y <= b.bottom + 3)) return '';
    let word = String(range);
    // Languages without spaces need a dictionary of the browser to find words.
    if (window.Intl?.Segmenter && /[\u0e00-\u0eff\u3040-\u30ff\u3400-\u9fff]/.test(word)) {
      const before = document.createRange();
      before.setStart(range.startContainer, range.startOffset);
      before.setEnd(node, at);
      const n = Math.min(String(before).length, word.length - 1);
      word = new Intl.Segmenter(undefined, { granularity: 'word' }).segment(word).containing(n)?.segment ?? word;
    }
    return word.replace(/\u0301/g, '').replace(/^[-'’]+|[-'’]+$/g, '');
  }
  // What an abbreviation means. There is no mouse to hover with on a phone.
  function tip(el) {
    const b = document.createElement('div');
    b.className = 'tip';
    b.textContent = el.title;
    document.body.append(b);
    // Positions inside a zoomed body are in its own units.
    const k = (parseFloat(document.body.style.zoom) || 100) / 100;
    const r = el.getBoundingClientRect();
    const real = document.body.getBoundingClientRect().width / (document.body.offsetWidth || 1);
    const scale = Math.abs(real - k) < 0.02 ? k : 1;
    const left = Math.max(8, Math.min(r.left / scale, root.clientWidth / k - b.offsetWidth - 8));
    b.style.left = `${left}px`;
    const below = r.bottom / scale + 6;
    const fits = below + b.offsetHeight < root.getBoundingClientRect().height / scale;
    b.style.top = `${fits ? below : r.top / scale - b.offsetHeight - 6}px`;
  }
  let selecting = false;
  /** The finger has opened a tab already; lifting it means nothing more. */
  let held = false;
  addEventListener('pointerdown', () => (selecting = !getSelection().isCollapsed), true);
  addEventListener('click', (e) => {
    if (held) return;
    const el = e.target;
    if (el.tagName === 'IMG' && !el.closest('a')) return el.classList.toggle('full-size');
    document.querySelector('.tip')?.remove();
    if (e.defaultPrevented || selecting || !getSelection().isCollapsed) return;
    // Buttons and folding sections of the dictionary keep their own meaning.
    if (el.closest('a,button,input,select,textarea,label,summary,svg,audio,video,[onclick]') || getComputedStyle(el).cursor === 'pointer') return;
    const hint = el.closest('.p[title],abbr[title],span[title],i[title]');
    if (hint?.title) return tip(hint);
    if (!('tap' in root.dataset)) return;
    const word = wordAt(e.clientX, e.clientY);
    if (word) post({ type: 'lookup', word, apart: e.ctrlKey || e.metaKey });
  });

  // ---- Holding a word opens it in a new tab, a moment before the system would select it.
  if ('hold' in root.dataset) {
    let wait, from, act, since;
    const cancel = () => { clearTimeout(wait); act = null; };
    const select = (how) => (root.style.webkitUserSelect = root.style.userSelect = how);
    addEventListener('touchstart', (e) => {
      cancel();
      if (e.touches.length > 1) return;
      from = e.touches[0];
      since = e.timeStamp;
      const el = e.target;
      act = () => {
        cancel();
        const a = el.closest?.('a[href]');
        const to = a && target(a.getAttribute('href').trim());
        const word = a ? to && to.word : wordAt(from.clientX, from.clientY);
        if (!word) return;
        select('none');
        held = true;
        post({ type: 'lookup', word, apart: true });
      };
      wait = setTimeout(act, 400);
    }, { passive: true });
    // On a busy phone the system is first, with the word selected already.
    addEventListener('contextmenu', (e) => {
      act?.();
      if (!held) return;
      e.preventDefault();
      getSelection().removeAllRanges();
    });
    addEventListener('touchmove', (e) => {
      const t = e.touches[0];
      if (from && Math.hypot(t.clientX - from.clientX, t.clientY - from.clientY) > 10) cancel();
    }, { passive: true });
    for (const end of ['touchend', 'touchcancel']) {
      addEventListener(end, (e) => {
        // The finger was there long enough, but the page had no time to notice.
        if (end === 'touchend' && e.timeStamp - since > 450) act?.();
        cancel();
        setTimeout(() => { select(''); held = false; }, 300);
      });
    }
  }

  // ---- Find on page. The app drives it, since a page is made of many frames.
  let marks = [];
  const plain = (c) => c.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  function find(query) {
    for (const m of marks.flat()) {
      const parent = m.parentNode;
      m.replaceWith(...m.childNodes);
      parent.normalize();
    }
    marks = [];
    const want = [...query].map(plain).join('');
    if (!want) return;
    let hay = '';
    const from = []; // where each character of `hay` came from
    for (const node of texts(document.body)) {
      if (!node) { hay += '\n'; from.push(null); continue; }
      for (let i = 0; i < node.length; i++) {
        for (const c of /\s/.test(node.data[i]) ? ' ' : plain(node.data[i])) { hay += c; from.push([node, i]); }
      }
    }
    const hits = [];
    for (let at = hay.indexOf(want); at >= 0 && hits.length < 2000; at = hay.indexOf(want, at + want.length)) hits.push(at);
    // From the end, so that splitting a node does not move what is before.
    for (const at of hits.reverse()) {
      const parts = new Map();
      for (const [node, i] of from.slice(at, at + want.length)) {
        const p = parts.get(node);
        if (p) p[1] = i + 1; else parts.set(node, [i, i + 1]);
      }
      marks.unshift([...parts].map(([node, [a, b]]) => {
        const piece = node.splitText(a);
        piece.splitText(b - a);
        const m = document.createElement('mark');
        piece.replaceWith(m);
        m.append(piece);
        return m;
      }));
    }
  }

  addEventListener('message', (e) => {
    if (e.source !== parent) return;
    const m = e.data;
    if (m.type === 'scale') {
      document.body.style.zoom = `${m.value}%`;
      pinching = m.pinch !== false;
    } else if (m.type === 'find') {
      find(m.text);
      post({ type: 'found', text: m.text, count: marks.length });
    } else if (m.type === 'mark') {
      document.querySelectorAll('mark.on').forEach((x) => x.classList.remove('on'));
      const hit = marks[m.index];
      if (!hit) return;
      hit.forEach((x) => x.classList.add('on'));
      post({ type: 'scroll', y: hit[0].getBoundingClientRect().top, center: true });
    }
  });

  // The app stops scrolling to where it was going.
  for (const e of ['pointerdown', 'wheel']) addEventListener(e, () => post({ type: 'touch' }), { capture: true, passive: true });

  // ---- Two fingers change the font size.
  let pinch = null, pinching = true;
  const gap = (e) => Math.hypot(e.touches[0].clientX - e.touches[1].clientX, e.touches[0].clientY - e.touches[1].clientY);
  addEventListener('touchmove', (e) => {
    if (e.touches.length !== 2 || !pinching) return;
    e.preventDefault();
    const now = gap(e);
    pinch = pinch || { gap: now, from: parseFloat(document.body.style.zoom) || 100 };
    pinch.to = Math.round(Math.min(300, Math.max(50, pinch.from * now / pinch.gap)) / 5) * 5;
    document.body.style.zoom = `${pinch.to}%`;
  }, { passive: false });
  addEventListener('touchend', () => {
    if (pinch) post({ type: 'scale', value: pinch.to });
    pinch = null;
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

  // For pale colours on a light page.
  const darker = (c) => css(c, Math.min(1, c.s * 1.1), c.s < 0.1 ? 0.4 : c.h > 40 && c.h < 200 ? 0.27 : 0.38);

  function adaptLight(els) {
    const jobs = [];
    for (const el of els) {
      const st = getComputedStyle(el);
      const c = parse(st.color);
      if (!c || c.y < 0.5) continue;
      // Pale text on a dark badge is fine as it is.
      let up = el, bg;
      while (up && !(bg = parse(getComputedStyle(up).backgroundColor))?.a) up = up.parentElement;
      if (!up || !bg || bg.y > 0.75) jobs.push([el, 'color', darker(c)]);
    }
    return jobs;
  }

  function adaptDark(els) {
    const jobs = [];
    for (const el of els) {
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
    return jobs;
  }

  /** What the elements had of their own before we changed their colours. */
  const own = new Map();
  function adapt(els) {
    for (const el of els) {
      for (const [prop, value, priority] of own.get(el) ?? []) el.style.setProperty(prop, value, priority);
      own.delete(el);
    }
    for (const [el, prop, value] of (dark ? adaptDark : adaptLight)(els)) {
      if (!own.has(el)) own.set(el, []);
      own.get(el).push([prop, el.style.getPropertyValue(prop), el.style.getPropertyPriority(prop)]);
      el.style.setProperty(prop, value, 'important');
    }
  }

  // Sections that open on a tap get other colours from their style sheet, and
  // scripts add new elements. Both need the same care as the page had at first.
  function keepAdapted() {
    const all = (el) => [el, ...el.querySelectorAll('*')];
    const ours = (el) => el.nodeType !== 1 || el.closest('mark, .tip') || el.tagName === 'IMG';
    const watch = new MutationObserver((records) => {
      const els = new Set();
      const add = (list) => list.slice(0, 20000).forEach((el) => els.add(el));
      const tops = new Set();
      for (const { type, target, attributeName, addedNodes } of records) {
        if (type === 'childList') for (const n of addedNodes) ours(n) || tops.add(n);
        // A script that moves something changes its style many times.
        else if (attributeName === 'style') ours(target) || target === document.body || els.add(target);
        // The class of one element often opens the next one.
        else if (!ours(target)) tops.add(target === document.body ? target : target.parentElement);
      }
      for (const top of tops) if (top && document.body.contains(top)) add(all(top));
      adapt([...els]);
      watch.takeRecords();
    });
    watch.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class', 'style', 'open'] });
    // Until a transition is over, the browser reports the colours before it.
    const still = document.createElement('style');
    still.textContent = '*,*::before,*::after{transition:none!important}';
    document.head.append(still);
  }

  // Icons drawn in dark ink only, such as a navy loudspeaker. One that has a
  // light part too brings its own contrast.
  const probe = document.createElement('i');
  const ink = (name) => {
    probe.style.color = '';
    probe.style.color = name;
    return probe.style.color ? parse(getComputedStyle(probe).color) : null;
  };
  const repainted = new Map();
  function repaint(url) {
    const m = url.match(/^data:image\/svg\+xml;base64,([\w+/=]+)$/);
    if (!m) return url;
    if (repainted.has(url)) return repainted.get(url);
    let svg = atob(m[1]), any = false, light = false;
    const inks = /\b(fill|stroke|stop-color)(\s*[:=]\s*["']?\s*)(#\w+|rgb\([^)]*\)|[a-z]+)/gi;
    const now = svg.replace(inks, (all, key, gap, name) => {
      const c = /^(none|inherit|currentcolor|transparent|url)$/i.test(name) ? null : ink(name);
      if (!c) return all;
      any = true;
      light = light || c.y > 0.55;
      return key + gap + readable(c);
    });
    // Without any colour it is black.
    if (!any) svg = svg.replace(/<svg\b/i, `<svg fill="${readable({ h: 0, s: 0, a: 1 })}"`);
    else if (!light) svg = now;
    const out = `data:image/svg+xml;base64,${btoa(svg)}`;
    repainted.set(url, out);
    return out;
  }

  function adaptIcons() {
    root.append(probe);
    const walk = (rules) => {
      for (const rule of rules) {
        if (rule.cssRules) walk(rule.cssRules);
        if (!rule.style) continue;
        for (const prop of ['background-image', 'list-style-image', 'content']) {
          const value = rule.style.getPropertyValue(prop);
          if (!value.includes('data:image/svg')) continue;
          const next = value.replace(/data:image\/svg[^"')]*/g, repaint);
          rule.style.setProperty(prop, next, rule.style.getPropertyPriority(prop));
        }
      }
    };
    for (const sheet of document.styleSheets) walk(sheet.cssRules);
    for (const img of document.images) if (img.src.startsWith('data:image/svg')) img.src = repaint(img.src);
    probe.remove();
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
    if ('stress' in root.dataset) for (const el of document.querySelectorAll('.acc')) {
      const last = el.lastChild;
      if (last?.nodeType === 3) last.data = last.data.replace(/\u0301$/, '');
    }
    // Optional parts hide behind a button of their article.
    if (!('extra' in root.dataset)) for (const a of document.querySelectorAll('article')) {
      if (!a.querySelector('.opt')) continue;
      const b = document.createElement('button');
      b.className = 'more';
      b.setAttribute('aria-label', '+');
      b.onclick = () => a.classList.toggle('all');
      (a.querySelector('.heads h3:last-child') ?? a).append(b);
    }
    const colors = root.dataset.colors;
    if (dark ? colors !== '0' : colors === '2') {
      adapt([document.body, ...document.body.querySelectorAll('*')].slice(0, 20000));
      if (dark) adaptIcons();
      keepAdapted();
    }
    new ResizeObserver(size).observe(root);
    size();
    // The first recording, so that the app can play it without a tap in here.
    const sound = document.querySelector('a[href^="sound:"]');
    post({ type: 'ready', sound: sound && sound.getAttribute('href') });
  });
})();
