// SPDX-License-Identifier: MIT OR Apache-2.0
// The page check's harness (xtask/src/site/pages.rs). The check's server serves it, at
// /__check/pages.js, beside the built site, so the pages it loads in frames are on its own origin
// and it can measure them. Each browser tab takes the pages one at a time from /__check/next,
// loads each fresh at every width, measures it, and posts what it found to /__check/result.

'use strict';

(function () {
  const query = new URLSearchParams(location.search);
  const tab = Number(query.get('tab') || 0);

  // How long one load may take before it counts as a failure, in milliseconds.
  const LOAD_TIMEOUT_MS = 60000;
  // How long the readings of one loaded page may take, in milliseconds. A tab's frames share its
  // main thread, so three frames of print.html, which holds every chapter on paper (about
  // 48,000 elements), share it as they are read there; those readings took more than a minute
  // each in CI.
  const MEASURE_TIMEOUT_MS = 240000;
  // Text rectangles closer than this, sideways, don't collide: touching runs of one line.
  const OVERLAP_MIN_WIDTH_PX = 2;
  // ... and vertically they must share more than this part of the shorter one's height, so two
  // lines of a tight line height don't collide and a label drawn over another does.
  const OVERLAP_MIN_HEIGHT_SHARE = 0.25;
  // How far, in pixels, a box may pass an edge before it counts: sub-pixel rounding.
  const SLACK_PX = 0.5;
  // A box this small or smaller hides its contents on purpose (text for screen readers only).
  const HIDDEN_BOX_PX = 2;
  // How much of a box a clip edge may take before it counts, in pixels, as for text.
  const CUT_PX = 1;
  // How far a letter's ink may pass where its superscript's starts, or its formula's box ends, as
  // a share of the letter's size: a tenth of a pixel or two in the text's size.
  const INK_SLACK_EM = 0.01;
  // The size a letter is drawn at to find its ink's edges, in pixels: a quarter of `INK_SLACK_EM` a pixel.
  const INK_DRAWN_PX = 400;
  // The least alpha, of 255, of a pixel the ink reaches.
  const INK_ALPHA = 64;
  // How many examples of each problem a width reports.
  const EXAMPLES = 3;
  // The product system's rules and the code that measures them (`fusionspace-check.js`, copied
  // unchanged from the design repository at the revision `theme.rs` pins; the check's server
  // serves it before this file): the type scale, the reading scale, the widths.
  const FS = window.FusionSpaceCheck;
  const RULES = FS.RULES;
  // The system's widest content, in pixels (`foundations.md`, *Width*): the column's widest, and
  // so the longest line of prose; a figure needn't be shown wider than this to be shown at its
  // size.
  const CONTENT_MAX_PX = RULES.width.content_px;

  async function post(path, value) {
    await fetch(path, { method: 'POST', body: JSON.stringify(value) });
  }

  function fail(message) {
    post('/__check/error', { tab: tab, message: String(message) }).catch(function () {});
  }
  window.addEventListener('error', function (event) { fail(event.message); });
  window.addEventListener('unhandledrejection', function (event) { fail(event.reason); });

  // One letter as an `mi` draws it, in math italic (MathML Core's *italic mappings*); a longer name
  // is drawn as written.
  function mathItalic(text) {
    if (Array.from(text).length !== 1) return text;
    const odd = {
      h: 0x210E, '\u0131': 0x1D6A4, '\u0237': 0x1D6A5, '\u03F4': 0x1D6F3, '\u2207': 0x1D6FB, '\u2202': 0x1D715,
      '\u03F5': 0x1D716, '\u03D1': 0x1D717, '\u03F0': 0x1D718, '\u03D5': 0x1D719, '\u03F1': 0x1D71A, '\u03D6': 0x1D71B,
    };
    if (odd[text]) return String.fromCodePoint(odd[text]);
    for (const [from, to, italic] of [['A', 'Z', 0x1D434], ['a', 'z', 0x1D44E], ['\u0391', '\u03A9', 0x1D6E2],
      ['\u03B1', '\u03C9', 0x1D6FC]]) {
      if (text >= from && text <= to) return String.fromCodePoint(italic + text.charCodeAt(0) - from.charCodeAt(0));
    }
    return text;
  }

  // How far right of its start a letter's ink starts, and how far past its width it ends, in em.
  // Read off the pixels of the letter drawn large: `measureText` rounds a letter's edges outward on
  // Linux, where at 1,000 px it still put a d, which ends inside its width, over 0.01 em past it.
  // The site has one math face, so a letter read on one page is not drawn again on the next.
  const inks = new Map();
  function letterInk(doc, weight, family, letter) {
    const key = weight + ' ' + family + '|' + letter;
    let ink = inks.get(key);
    if (ink) return ink;
    const size = INK_DRAWN_PX;
    const pen = doc.createElement('canvas').getContext('2d', { willReadFrequently: true });
    const font = weight + ' ' + size + 'px ' + family;
    pen.font = font;
    const width = pen.measureText(letter).width;
    // Half an em on each side of the letter's width, one and a half above its line and one below.
    const wide = Math.ceil(width) + size, tall = 2.5 * size;
    pen.canvas.width = wide;
    pen.canvas.height = tall;
    // Sizing a canvas clears its font.
    pen.font = font;
    pen.fillText(letter, size / 2, 1.5 * size);
    const alpha = pen.getImageData(0, 0, wide, tall).data;
    const inked = function (x) {
      for (let y = 0; y < tall; y++) if (alpha[4 * (y * wide + x) + 3] >= INK_ALPHA) return true;
      return false;
    };
    let from = 0, to = wide;
    while (from < wide && !inked(from)) from++;
    while (to > from && !inked(to - 1)) to--;
    // A letter with no ink, an invisible operator, say, reaches nowhere.
    ink = to > from ? { from: (from - size / 2) / size, past: (to - size / 2 - width) / size } : { from: 0, past: 0 };
    inks.set(key, ink);
    return ink;
  }

  function snippet(text) {
    const words = String(text).replace(/\s+/g, ' ').trim();
    return words.length > 40 ? words.slice(0, 39) + '…' : words;
  }

  // A short CSS-like path to an element: up to four steps, stopping at an id.
  function selector(el) {
    const steps = [];
    for (let e = el; e && e.nodeType === 1 && steps.length < 4; e = e.parentElement) {
      let step = e.tagName.toLowerCase();
      if (e.id) {
        steps.unshift(step + '#' + e.id);
        break;
      }
      const classes = Array.from(e.classList).slice(0, 2);
      if (classes.length) step += '.' + classes.join('.');
      steps.unshift(step);
      if (e.tagName === 'BODY') break;
    }
    return steps.join('>');
  }

  function nextFrames(win) {
    // Two animation frames, so the page has laid out and painted what its scripts set at load.
    // A frame that never comes (a throttled frame) gives way to a timer.
    return new Promise(function (resolve) {
      let done = false;
      const finish = function () { if (!done) { done = true; resolve(); } };
      win.requestAnimationFrame(function () { win.requestAnimationFrame(finish); });
      setTimeout(finish, 500);
    });
  }

  // How long one animation frame of the landing probe may take, in milliseconds.
  const FRAME_TIMEOUT_MS = 30000;

  function twoFrames(win) {
    // Two animation frames, with no timer standing in for one that doesn't come: the landing
    // probe reads what those frames draw, and one skipped would read a jump before the page
    // moves. A frame that never comes fails the probe.
    return new Promise(function (resolve, reject) {
      const timer = setTimeout(function () {
        reject(new Error('a frame did not come in ' + FRAME_TIMEOUT_MS / 1000 + ' s'));
      }, FRAME_TIMEOUT_MS);
      win.requestAnimationFrame(function () {
        win.requestAnimationFrame(function () {
          clearTimeout(timer);
          resolve();
        });
      });
    });
  }

  const INFINITE = { x0: -Infinity, x1: Infinity, y0: -Infinity, y1: Infinity };

  function intersect(a, b) {
    return {
      x0: Math.max(a.x0, b.x0), x1: Math.min(a.x1, b.x1),
      y0: Math.max(a.y0, b.y0), y1: Math.min(a.y1, b.y1),
    };
  }

  function measure(win, doc) {
    const root = doc.documentElement;
    const body = doc.body;
    const view = root.clientWidth;
    // The boxes that hold the page's main content, as mdBook's `.content` does, stand for the
    // window: a box that scrolls sideways around the whole page is the page scrolling sideways.
    const main = doc.querySelector('main') || body;
    const holdsPage = function (el) { return el === root || el === body || el.contains(main); };
    const styles = new Map();
    const style = function (el) {
      let s = styles.get(el);
      if (!s) { s = win.getComputedStyle(el); styles.set(el, s); }
      return s;
    };

    // Whether an element and all its ancestors are drawn (opacity above zero).
    const opaque = new Map();
    function drawn(el) {
      if (!el || el.nodeType !== 1) return true;
      let value = opaque.get(el);
      if (value === undefined) {
        value = style(el).opacity !== '0' && drawn(el.parentElement);
        opaque.set(el, value);
      }
      return value;
    }

    // Whether an element is in a drawer put away: its nearest fixed box lies wholly off the
    // window's left edge, as mdBook's sidebar (`nav#mdbook-sidebar`) does on a narrow window.
    const stowed = new Map();
    function putAway(el) {
      if (!el || el.nodeType !== 1) return false;
      let value = stowed.get(el);
      if (value === undefined) {
        value = style(el).position === 'fixed'
          ? el.getBoundingClientRect().right <= 0
          : putAway(el.parentElement);
        stowed.set(el, value);
      }
      return value;
    }

    // Whether a box holds what is placed inside it, fixed boxes too, as a transform and layout or
    // paint containment do.
    function holdsPlaced(s) {
      return s.transform !== 'none' || /\btransform\b/.test(s.willChange)
        || /\b(layout|paint|strict|content)\b/.test(s.contain) || s.contentVisibility === 'auto';
    }

    // The nearest ancestor an absolutely positioned element is placed in, or a fixed one (null:
    // the window).
    function containingBlock(el, fixed) {
      for (let e = el.parentElement; e; e = e.parentElement) {
        const s = style(e);
        if ((!fixed && s.position !== 'static') || holdsPlaced(s)) return e;
      }
      return null;
    }

    // Whether an element paints something of its own besides text.
    function paintsItself(el) {
      if (/^(img|svg|canvas|video|input|button|select|textarea|hr)$/.test(el.localName)) return true;
      const s = style(el);
      return s.backgroundImage !== 'none' || !/^(transparent|rgba\(.*,\s*0\))$/.test(s.backgroundColor)
        || ['Top', 'Right', 'Bottom', 'Left'].some(function (side) {
          return parseFloat(s['border' + side + 'Width']) > 0
            && !/^(none|hidden)$/.test(s['border' + side + 'Style']);
        });
    }

    // What clips an element itself: what clips the contents of the box it is placed in.
    function clipAround(el) {
      const position = style(el).position;
      // The overflow of a box that holds the page is the window's, not a box's.
      if (holdsPage(el)) return NONE;
      if (position === 'fixed' || position === 'absolute') {
        return clipOf(containingBlock(el, position === 'fixed'));
      }
      return clipOf(el.parentElement);
    }

    // What clips the contents of an element: `all`, every box with overflow other than visible
    // (what a reader sees without scrolling a box), `paint`, only the boxes with paint
    // containment, `scroll`, only the boxes that scroll (what a reader can reach), and whether any
    // box that scrolls sideways is among them.
    const clips = new Map();
    const NONE = { all: INFINITE, paint: INFINITE, scroll: INFINITE, sideways: false };
    function clipOf(el) {
      if (!el || el.nodeType !== 1) return NONE;
      let value = clips.get(el);
      if (value) return value;
      const s = style(el);
      const base = clipAround(el);
      value = base;
      if (!holdsPage(el)) {
        const x = s.overflowX, y = s.overflowY;
        // Paint containment clips a box's contents as `overflow: clip` would, out to its clip margin.
        const paints = /\b(paint|strict|content)\b/.test(s.contain) || s.contentVisibility === 'auto';
        const clipsX = x !== 'visible' || paints, clipsY = y !== 'visible' || paints;
        const margin = paints && x === 'visible' && y === 'visible'
          ? parseFloat(s.overflowClipMargin) || 0 : 0;
        const cut = s.clip && s.clip !== 'auto';
        if (clipsX || clipsY || cut) {
          const r = el.getBoundingClientRect();
          const left = r.left + el.clientLeft, top = r.top + el.clientTop;
          const box = {
            x0: clipsX || cut ? left - margin : -Infinity,
            x1: clipsX || cut ? left + (cut ? r.width : el.clientWidth) + margin : Infinity,
            y0: clipsY || cut ? top - margin : -Infinity,
            y1: clipsY || cut ? top + (cut ? r.height : el.clientHeight) + margin : Infinity,
          };
          const tiny = (clipsX || cut) && box.x1 - box.x0 <= HIDDEN_BOX_PX
            || (clipsY || cut) && box.y1 - box.y0 <= HIDDEN_BOX_PX;
          const scrollsX = !cut && (x === 'auto' || x === 'scroll');
          const scrollsY = !cut && (y === 'auto' || y === 'scroll');
          const reach = {
            x0: scrollsX ? box.x0 : -Infinity, x1: scrollsX ? box.x1 : Infinity,
            y0: scrollsY ? box.y0 : -Infinity, y1: scrollsY ? box.y1 : Infinity,
          };
          value = {
            all: tiny ? { x0: 0, x1: 0, y0: 0, y1: 0 } : intersect(base.all, box),
            paint: paints ? intersect(base.paint, box) : base.paint,
            scroll: intersect(base.scroll, reach),
            sideways: base.sideways || scrollsX,
          };
        }
      }
      clips.set(el, value);
      return value;
    }

    const skip = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE']);
    const past = [];
    const cut = [];
    const rects = [];
    const walker = doc.createTreeWalker(body, NodeFilter.SHOW_TEXT);
    const range = doc.createRange();
    let index = 0;
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!/\S/.test(node.data)) continue;
      const parent = node.parentElement;
      if (!parent || skip.has(parent.tagName)) continue;
      if (style(parent).visibility !== 'visible' || !drawn(parent)) continue;
      const clip = clipOf(parent);
      // Inside a box too small to show anything: hidden on purpose (for screen readers only).
      if (clip.all.x1 - clip.all.x0 <= HIDDEN_BOX_PX || clip.all.y1 - clip.all.y0 <= HIDDEN_BOX_PX) continue;
      range.selectNodeContents(node);
      const list = range.getClientRects();
      index += 1;
      for (let i = 0; i < list.length; i++) {
        const r = list[i];
        if (r.width <= 0 || r.height <= 0) continue;
        // What a reader can reach by scrolling the boxes that scroll.
        const reach = intersect({ x0: r.left, x1: r.right, y0: r.top, y1: r.bottom }, clip.scroll);
        if (reach.x1 - reach.x0 <= SLACK_PX || reach.y1 - reach.y0 <= SLACK_PX) continue;
        // Wholly off to the left in a drawer put away: the sidebar on a narrow window.
        if (reach.x1 <= 0 && putAway(parent)) continue;
        if (reach.x1 > view + SLACK_PX) {
          past.push({ selector: selector(parent), text: snippet(node.data), right: Math.round(reach.x1) });
        } else if (reach.x0 < -SLACK_PX) {
          past.push({ selector: selector(parent), text: snippet(node.data), right: Math.round(reach.x0) });
        }
        // Cut by a box that doesn't scroll: text the reader can never see.
        const seen = intersect(reach, clip.all);
        const lost = Math.max(seen.x0 - reach.x0, reach.x1 - seen.x1, seen.y0 - reach.y0, reach.y1 - seen.y1);
        if (lost > 1) {
          cut.push({ selector: selector(parent), text: snippet(node.data), lost: Math.round(lost) });
        }
        let shown = intersect(seen, { x0: 0, x1: view, y0: -Infinity, y1: Infinity });
        // Math: a text's box is its font's ascent and descent, which a script's reaches past the
        // box MathML lays the formula out in from the font's math table, and inside one formula
        // a script sits over its base by design. So a formula's text is measured inside the
        // formula's own box, and against other text only.
        const math = parent.closest('math');
        if (math) {
          const m = math.getBoundingClientRect();
          shown = intersect(shown, { x0: m.left, x1: m.right, y0: m.top, y1: m.bottom });
        }
        if (shown.x1 - shown.x0 <= SLACK_PX || shown.y1 - shown.y0 <= SLACK_PX) continue;
        rects.push({ box: shown, top: r.top, height: r.height, node: index, text: node.data, math: math });
      }
    }

    // Boxes past the right or the left edge, outside any box that scrolls sideways and any
    // drawer put away: the first of each chain (whose parent is inside), farthest out first.
    // And boxes cut, with or without text (#544): any box by the edge of one with paint
    // containment, out to its clip margin, as a sheet that skips its drawing off screen cuts a
    // figure or a table's rule that reaches past it; and one that paints something, a border, a
    // fill or a picture, by any box around it that clips and doesn't scroll. The first of each
    // chain here too.
    const boxes = [];
    const beyond = new Set();
    const lopped = new Set();
    for (const el of body.querySelectorAll('*')) {
      if (skip.has(el.tagName)) continue;
      const r = el.getBoundingClientRect();
      if (r.width <= 0 && r.height <= 0) continue;
      const clip = r.width > 0 && r.height > 0 ? clipAround(el) : NONE;
      if (clip.all !== INFINITE && clip.all.x1 - clip.all.x0 > HIDDEN_BOX_PX
        && clip.all.y1 - clip.all.y0 > HIDDEN_BOX_PX) {
        const reach = intersect({ x0: r.left, x1: r.right, y0: r.top, y1: r.bottom }, clip.scroll);
        const seen = intersect(reach, paintsItself(el) ? clip.all : clip.paint);
        const lost = Math.max(seen.x0 - reach.x0, reach.x1 - seen.x1, seen.y0 - reach.y0, reach.y1 - seen.y1);
        if (reach.x1 - reach.x0 > SLACK_PX && reach.y1 - reach.y0 > SLACK_PX && lost > CUT_PX
          && style(el).visibility === 'visible' && drawn(el)) {
          lopped.add(el);
          if (!lopped.has(el.parentElement)) {
            cut.push({ selector: selector(el), text: snippet(el.textContent || 'no text'), lost: Math.round(lost) });
          }
        }
      }
      const right = r.right > view + SLACK_PX;
      if (!right && r.left >= -SLACK_PX) continue;
      if (style(el).visibility !== 'visible' || !drawn(el)) continue;
      if (clipOf(el.parentElement).sideways) continue;
      if (r.right <= 0 && putAway(el)) continue;
      beyond.add(el);
      if (!beyond.has(el.parentElement)) {
        const reach = right ? r.right : r.left;
        boxes.push({ selector: selector(el), text: snippet(el.textContent || ''), right: Math.round(reach) });
      }
    }
    // A box holding the page that is wider inside than out: the page scrolls, or is cut,
    // sideways, wherever that box's edge is. A box whose overflow is visible neither scrolls nor
    // cuts: what reaches past it (a figure wider than the prose column) is measured by the box
    // around it.
    for (let el = main; el && el !== body && el !== root; el = el.parentElement) {
      if (style(el).overflowX !== 'visible' && el.scrollWidth > el.clientWidth + SLACK_PX) {
        const r = el.getBoundingClientRect();
        boxes.push({
          selector: selector(el),
          text: 'holds the page, ' + (el.scrollWidth - el.clientWidth) + ' px wider inside',
          right: Math.round(r.left + el.clientLeft + el.scrollWidth),
        });
      }
    }
    // Farthest past either edge first.
    const out = function (a) { return a.right > 0 ? a.right - view : -a.right; };
    boxes.sort(function (a, b) { return out(b) - out(a); });
    past.sort(function (a, b) { return out(b) - out(a); });
    cut.sort(function (a, b) { return b.lost - a.lost; });

    // Text over text: a sweep down the page, each rectangle against those still open above it.
    rects.sort(function (a, b) { return a.box.y0 - b.box.y0; });
    const overlaps = [];
    let open = [];
    let count = 0;
    for (const r of rects) {
      open = open.filter(function (o) { return o.box.y1 > r.box.y0; });
      for (const o of open) {
        // Pieces of one text on one line (an ellipsis is a piece of its own) are one run.
        if (o.node === r.node && Math.abs(o.top - r.top) < 1) continue;
        if (o.math && o.math === r.math) continue;
        const wide = Math.min(o.box.x1, r.box.x1) - Math.max(o.box.x0, r.box.x0);
        const tall = Math.min(o.box.y1, r.box.y1) - Math.max(o.box.y0, r.box.y0);
        if (wide > OVERLAP_MIN_WIDTH_PX && tall > OVERLAP_MIN_HEIGHT_SHARE * Math.min(o.height, r.height)) {
          count += 1;
          if (overlaps.length < EXAMPLES) {
            overlaps.push({ a: snippet(o.text), b: snippet(r.text), width: Math.round(wide), height: Math.round(tall) });
          }
        }
      }
      open.push(r);
    }

    // A formula's letters against its scripts and the words after it (#892). A slanted letter's ink
    // runs past the width the font gives it, which is what its box and every rectangle above
    // measure: so the ink is read from the letter drawn on a canvas. A superscript's ink must start
    // past the ink of the letter it stands on, and no letter's ink may pass the end of an inline
    // formula's box, which keeps the space before the next word whole. Read on a page that
    // declares the math face, as each of the site's does.
    const mathFace = Array.from(doc.fonts).some(function (f) {
      return f.family.replace(/["']/g, '') === MATH_FACE && f.status === 'loaded';
    });
    if (mathFace) {
      // Where the ink of a token's text starts and ends, from the window's left edge: its first
      // letter's from the box's left, and its last one's from the box's right, as Linux rounds a
      // letter's width to whole pixels.
      const inkOf = function (el) {
        const s = style(el);
        const written = el.textContent.trim();
        const text = Array.from(el.localName === 'mi' && el.getAttribute('mathvariant') !== 'normal'
          ? mathItalic(written) : written);
        const size = parseFloat(s.fontSize), at = el.getBoundingClientRect();
        if (!text.length) return { from: at.left, to: at.right, past: 0, slack: INK_SLACK_EM * size };
        const from = letterInk(doc, s.fontWeight, s.fontFamily, text[0]).from * size;
        const past = letterInk(doc, s.fontWeight, s.fontFamily, text[text.length - 1]).past * size;
        return { from: at.left + from, to: at.right + past, past: past, slack: INK_SLACK_EM * size };
      };
      // The letter a superscript's base ends in, the one under an accent or over a line too, or
      // null: a base that ends in something upright, a bracket say, leans over nothing.
      const lastLetter = function (base) {
        if (base.matches('mi')) return base;
        if (base.matches('mover, munder, munderover')) return lastLetter(base.firstElementChild);
        const parts = Array.from(base.children).filter(function (el) { return el.localName !== 'mspace'; });
        if (base.matches('mrow, mstyle') && parts.length) return lastLetter(parts[parts.length - 1]);
        const letters = base.querySelectorAll('mi');
        const letter = letters[letters.length - 1];
        return letter && base.textContent.trim().endsWith(letter.textContent.trim()) ? letter : null;
      };
      const runs = function (a, b, wide, tall) {
        count += 1;
        const found = { a: snippet(a), b: snippet(b), width: Math.round(wide * 10) / 10, height: Math.round(tall) };
        // First among the examples, as the rest are of another kind.
        overlaps.unshift(found);
        if (overlaps.length > EXAMPLES) overlaps.pop();
      };
      for (const math of main.querySelectorAll('math')) {
        const box = math.getBoundingClientRect();
        // A formula with no box is in something not drawn now, as a table's heads copied for a
        // phone are on a wide window.
        if (box.width <= 0 || style(math).visibility !== 'visible' || !drawn(math)) continue;
        for (const pair of math.querySelectorAll('msup, msubsup')) {
          const letter = lastLetter(pair.firstElementChild);
          const over = pair.lastElementChild;
          const script = over.matches('mi, mn, mo, mtext') ? over : over.querySelector('mi, mn, mo, mtext');
          if (!letter || !script) continue;
          // A script whose own ink starts left of its box, a slanted p, say, is read from its box:
          // the font places it there, whatever stands before it.
          const a = inkOf(letter), from = Math.max(inkOf(script).from, script.getBoundingClientRect().left);
          if (a.to - from > a.slack) runs(letter.textContent, script.textContent, a.to - from, letter.getBoundingClientRect().height);
        }
        if (math.getAttribute('display') === 'block') continue;
        const end = box.right;
        for (const letter of math.querySelectorAll('mi')) {
          const ink = inkOf(letter);
          if (ink.past <= ink.slack || ink.to - end <= ink.slack) continue;
          const after = math.nextSibling && math.nextSibling.textContent.trim();
          runs(letter.textContent, after || 'the end of its formula', ink.to - end, letter.getBoundingClientRect().height);
        }
      }
    }

    // What is wrong with an open zoom once the sidebar opens too, or null. Under 620 px mdBook
    // moves the page aside by a `transform` for an open sidebar, which would make the page, not
    // the window, what the zoom is placed in. The page's own slide is held off while the check
    // looks, so it reads where the slide ends; sidebar and page are left as they were found.
    function sidebarFault(holder, copy) {
      const anchor = doc.getElementById('mdbook-sidebar-toggle-anchor');
      const page = doc.querySelector('.page-wrapper');
      if (!anchor || anchor.checked) return null;
      const slide = page ? page.style.transition : '';
      if (page) page.style.transition = 'none';
      anchor.checked = true;
      const h = holder.getBoundingClientRect();
      const c = copy.getBoundingClientRect();
      let why = null;
      if (h.left < -1 || h.top < -1 || h.right > win.innerWidth + 1
        || h.bottom > win.innerHeight + 1) {
        why = 'a zoom that an open sidebar moves past the window';
      } else if (doc.elementFromPoint(Math.max(c.left, h.left) + 0.5, Math.max(c.top, h.top) + 0.5)
        !== copy) {
        why = 'a zoom whose top left corner an open sidebar covers';
      }
      anchor.checked = false;
      if (page) { page.getBoundingClientRect(); page.style.transition = slide; }
      return why;
    }

    // What is wrong with a figure's zoom, or null (#1698). The figure is scrolled to the middle of
    // the window first, as a reader who taps it has it (#541): a zoom placed in the page, not the
    // window, then opens away from it. Ticked, the zoom must cover the window, all four corners
    // and the middle, by itself or by the bar on the figure's label. And of a figure shown smaller
    // than drawn, `shrunk`, the rest is read too:
    // the zoom must show its copy as drawn, mdBook's own holds it to the window, where a figure
    // wider than a phone's window reads barely larger than on the page; it must lie inside the
    // window; a
    // copy larger than it must start at its top left corner in a box that scrolls, so every edge
    // can be reached; nothing may lie over that corner, as a bar that names the zoom would if
    // the zoom didn't start under it; the right arrow must move a copy wider than the box and
    // go no further; the figure's label must have an `::after` with content, the words the theme
    // turns on to say it opens larger, since a shrunk figure looks like any other; and the zoom
    // must stay over the window with the sidebar open too. The box is left as it was found.
    function zoomFault(label, box, img, natural, shrunk) {
      const scrolled = [];
      for (let el = label; el; el = el.parentElement) scrolled.push([el, el.scrollLeft, el.scrollTop]);
      img.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' });
      const copy = Array.from(label.querySelectorAll('img')).find(function (other) {
        return other !== img && other.getAttribute('src') === img.getAttribute('src');
      });
      const words = win.getComputedStyle(label, '::after').content;
      const was = box.checked;
      // The check draws a box that `content-visibility: auto` would skip with the containment
      // `auto` keeps on screen, which holds a fixed box inside it. A page may give that up
      // while a figure in the box is open, as the theme's parts do: the mark comes off around
      // the open figure, and goes back on each box the page still leaves at `auto`.
      const marked = [];
      for (let el = label.parentElement; el; el = el.parentElement) {
        if (el.hasAttribute(SHOWN)) { marked.push(el); el.removeAttribute(SHOWN); }
      }
      box.checked = true;
      const freed = marked.filter(function (el) {
        return win.getComputedStyle(el).contentVisibility !== 'auto';
      });
      for (const el of marked) if (!freed.includes(el)) el.setAttribute(SHOWN, '');
      const cs = style(copy);
      const c = copy.getBoundingClientRect();
      const shown = c.width - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight)
        - parseFloat(cs.borderLeftWidth) - parseFloat(cs.borderRightWidth);
      const holder = copy.parentElement;
      const h = holder.getBoundingClientRect();
      const hs = style(holder);
      const scrolls = function (value) { return value === 'auto' || value === 'scroll'; };
      holder.scrollLeft = 0;
      holder.scrollTop = 0;
      // The right arrow, as a reader at the keyboard presses it on the open figure: it must move
      // a figure wider than its box and go no further. mdBook's script reads the arrows on the
      // document and turns the page on Left and Right; a listener on the body, which the key
      // reaches first on its way up, sees one that got through and stops it there.
      let through = false;
      const seen = function (event) { through = true; event.stopPropagation(); };
      doc.body.addEventListener('keydown', seen);
      box.dispatchEvent(new win.KeyboardEvent('keydown',
        { key: 'ArrowRight', bubbles: true, cancelable: true }));
      doc.body.removeEventListener('keydown', seen);
      const moved = holder.scrollLeft > 0;
      holder.scrollLeft = 0;
      const wide = root.clientWidth - 2, high = win.innerHeight - 2;
      const bare = [[2, 2], [wide, 2], [2, high], [wide, high], [wide / 2, high / 2]].filter(function (at) {
        const top = doc.elementFromPoint(at[0], at[1]);
        return !top || !label.contains(top);
      });
      let why = null;
      if (!shrunk) {
        if (bare.length) why = 'a zoom that doesn\'t cover the window';
      } else if (!(shown >= natural - 1)) {
        why = 'a zoom that shows it ' + Math.round(shown) + ' px wide';
      } else if (h.left < -1 || h.top < -1 || h.right > win.innerWidth + 1
        || h.bottom > win.innerHeight + 1) {
        why = 'a zoom that reaches past the window';
      } else if (bare.length) {
        why = 'a zoom that doesn\'t cover the window';
      } else if (c.left < h.left - 1 || c.top < h.top - 1
        || (c.right > h.left + holder.clientWidth + 1 && !scrolls(hs.overflowX))
        || (c.bottom > h.top + holder.clientHeight + 1 && !scrolls(hs.overflowY))) {
        why = 'a zoom that can\'t be scrolled to all of it';
      } else if (doc.elementFromPoint(Math.max(c.left, h.left) + 0.5, Math.max(c.top, h.top) + 0.5)
        !== copy) {
        why = 'a zoom whose top left corner something covers';
      } else if (through) {
        why = 'a zoom that lets an arrow key through to the page';
      } else if (c.right > h.left + holder.clientWidth + 1 && !moved) {
        why = 'a zoom wider than its box that the right arrow doesn\'t move';
      } else if (!words || words === 'none' || words === 'normal' || words === '""') {
        why = 'no words under it that say it opens at its size';
      } else {
        why = sidebarFault(holder, copy);
      }
      box.checked = was;
      for (const el of freed) el.setAttribute(SHOWN, '');
      for (const place of scrolled) { place[0].scrollLeft = place[1]; place[0].scrollTop = place[2]; }
      return why;
    }

    // Figures shown smaller than drawn. A figure's text is drawn at its size, so shown smaller
    // it reads smaller (12 px text in a 960 px figure shown 750 px wide reads at 9.4 px). Where
    // the box holding the page has room for a figure, up to the system's widest content, it must
    // be shown at its size; where it hasn't, the reader must be able to open it at its size:
    // mdBook's zoom, a checkbox in the figure's label that shows it over the page. A figure shown
    // as drawn opens at a tap too, so its zoom must cover the window as well.
    const shrunk = [];
    const holder = main.parentElement && main.parentElement !== root ? main.parentElement : body;
    const hs = style(holder);
    const room = Math.min(CONTENT_MAX_PX,
      holder.clientWidth - parseFloat(hs.paddingLeft) - parseFloat(hs.paddingRight));
    for (const img of main.querySelectorAll('img')) {
      const r = img.getBoundingClientRect();
      if (r.width <= 0 || r.height <= 0) continue;
      if (style(img).visibility !== 'visible' || !drawn(img)) continue;
      const natural = img.naturalWidth;
      const src = img.getAttribute('src') || '';
      // A figure with no size to read (broken, or an SVG without one) fails: the check can't
      // say how it is shown.
      if (!(natural > 0)) {
        shrunk.push({
          selector: selector(img), text: snippet(src), natural: 0, shown: Math.round(r.width),
          why: 'no size the check can read',
        });
        continue;
      }
      const label = img.closest('label');
      const box = label && label.querySelector('input[type=checkbox]');
      const big = label && Array.from(label.querySelectorAll('img')).some(function (other) {
        return other !== img && other.getAttribute('src') === src;
      });
      let why = null;
      // A pixel's slack: `clientWidth` is a whole number of pixels, and Chrome sizes a scaled
      // image from its height snapped to 1/64 px, which a wide figure's aspect ratio multiplies.
      if (r.width >= natural - SLACK_PX) {
        if (box && big) why = zoomFault(label, box, img, natural, false);
      } else if (r.width < Math.min(natural, room) - 1) {
        why = 'room for ' + Math.round(Math.min(natural, room)) + ' px';
      } else if (!box || !big) {
        why = 'no zoom to see it at its size';
      } else {
        why = zoomFault(label, box, img, natural, true);
      }
      if (why) {
        shrunk.push({
          selector: selector(img),
          text: snippet(src),
          natural: Math.round(natural),
          shown: Math.round(r.width),
          why: why,
        });
      }
    }


    return {
      client_width: view,
      scroll_width: Math.max(root.scrollWidth, body.scrollWidth),
      past: past.slice(0, EXAMPLES).concat(boxes.slice(0, EXAMPLES)),
      past_count: past.length + boxes.length,
      cut: cut.slice(0, EXAMPLES),
      cut_count: cut.length,
      overlaps: overlaps,
      overlap_count: count,
      shrunk: shrunk.slice(0, EXAMPLES),
      shrunk_count: shrunk.length,
    };
  }

  // The product system's color roles, in each theme (`foundations.md`, *Semantic roles*, the
  // light, dark and field columns, and the signal fills under the table), by mdBook's theme that
  // draws it: light, navy and rust, which the site offers as Field (ADR-344). A color the page
  // computes must be one of its theme's, or transparent.
  const ROLES = {
    light: ['#F3F4F7', '#FFFFFF', '#D6DAE4', '#566079', '#0B0F1C', '#98A1B8', '#3350D6',
      '#AC001E', '#B34F0C', '#0A6355', '#A22488', '#F5AF20'],
    navy: ['#0B0F1C', '#141A2B', '#2A3248', '#6D7790', '#F3F4F7', '#98A1B8', '#566079',
      '#768DF5', '#FB8083', '#F5AF20', '#6AD5B6', '#ED89D2', '#AC001E', '#FFFFFF', '#0A6355',
      '#3350D6'],
    rust: ['#FFFFFF', '#98A1B8', '#0B0F1C', '#2A3248', '#566079', '#3350D6', '#AC001E', '#B34F0C',
      '#0A6355', '#A22488', '#F5AF20'],
  };
  // The action role in each theme, a selection's fill.
  const ACTION = { light: '#3350D6', navy: '#768DF5', rust: '#3350D6' };
  // The themes a page that switches is read in after the one it loads in, `first`, in order:
  // Field (mdBook's rust), then the other of light and navy.
  function afterFirst(first) {
    return ['rust', first === 'navy' ? 'light' : 'navy'].filter(function (t) { return t !== first; });
  }
  // How opaque the action role is in a selection of text (`fusionspace.css`, `::selection`).
  const SELECTION_ALPHA = 0.22;
  // A text of marks alone, spaces aside (#383): arrows, technical symbols, shapes, symbols and
  // dingbats, more arrows, guillemets, pictographs and emoji, and the private-use characters
  // icon fonts draw in.
  const MARK = '\\u00AB\\u00BB\\u2039\\u203A\\u2190-\\u21FF\\u2300-\\u23FF\\u25A0-\\u25FF'
    + '\\u2600-\\u27BF\\u27F0-\\u27FF\\u2900-\\u297F\\u2B00-\\u2BFF\\uE000-\\uF8FF'
    + '\\u{1F000}-\\u{1FAFF}\\u{F0000}-\\u{10FFFD}\\uFE0F';
  const MARKS = new RegExp('^\\s*[' + MARK + '][\\s' + MARK + ']*$', 'u');
  // `:target` in a selector, and the attribute that stands for it while every element with an id
  // is read as the one jumped to.
  const TARGET = /:target(?![-\w])/;
  const TARGETS = /:target(?![-\w])/g;
  const TARGET_ATTR = 'data-check-target';
  // On paper (`web.md`, *Print*): what must not be drawn (navigation and controls), what must
  // stay on one sheet, and the title block's fields that must be drawn.
  const PRINT_HIDDEN = 'nav, [role="navigation"], button, input, select, textarea, '
    + '[role="button"], [role="menuitem"], [role="menu"], [role="search"], #mdbook-sidebar, '
    + '#mdbook-menu-bar';
  const PRINT_WHOLE = 'tr, .fs-note, .fs-titleblock, .fs-foot';
  const TITLE_BLOCK_PRINTED = ['Version', 'Date of issue'];
  // The footer line's entries that must be drawn on paper, each a word and its value: print
  // keeps the footer line with its version and date on the page (`web.md`, *Print*).
  const FOOT_PRINTED = ['Version', 'Issued'];
  // The fixed sizes the system draws its icons at (`foundations.md`, *Icons*), square. The system
  // also allows 1, 1.25 or 1.5 times the text; the check holds to the fixed sizes.
  const ICON_SIZES = [16, 20, 24];
  // The page's frame (#384; `web.md`, *Page anatomy*): the lockup's height, the brand's clear
  // space around it as a share of that height, the inks it may be drawn in (Void on light, Paper
  // on dark), the width from which the sidebar is open on a first visit, and the title
  // block's border.
  const LOCKUP_PX = 24;
  const CLEAR_SPACE = 0.25;
  const INKS = ['rgb(11, 15, 28)', 'rgb(243, 244, 247)'];
  const SIDEBAR_OPEN_FROM_PX = 720;
  // How far a focus ring reaches past its element's box: 2 px wide, 2 px out, which the focus
  // probe holds every ring to.
  const RING_OUT_PX = 4;
  // What an open search field leaves between it and the page (`web.md`, *Page anatomy*), so its
  // focus ring, 2 px wide and 2 px out, never touches the page's first line.
  const SEARCH_GAP_PX = 16;
  const TITLE_BLOCK_BORDER_PX = 2;
  // The page arrows' least height (`web.md`, *Page anatomy*), the system's touch target.
  const ARROW_MIN_PX = 44;
  // The parts (#384, ADR-343): the rule on top of each. The theme switch: its choices, in order,
  // the width from which it stands in the header (`switch.rs`, `HEADER_FROM_PX`), and its
  // buttons' least height and type size (`web.md`, *Components*, and `foundations.md`, *Type*,
  // the web's level table: a segmented control 44 px tall in Archivo 15/20).
  const PART_RULE_PX = 2;
  // The footer (ADR-343; `web.md`, *Page anatomy*, a tool's): its rule on top, the mark's height
  // (the brand's least cluster height, `README.md`), and the name beside it.
  const FOOT_RULE_PX = 1;
  const MARK_PX = 24;
  const FOOT_NAME = 'FusionSpace HPR';
  // The status chip in the footer (`fusionspace.css`, `.fs-status`): Archivo 13/16 at 600 in
  // sentence case, at least 24 px tall, its icon 14 px; Released (`ok`) in the ok fill with its
  // text, the same in every theme (`foundations.md`, *Color*), In preparation (`info`) outlined
  // 1 px in the action color on no fill. The lead under the title: `lead` type, Archivo 20/28 at
  // 400, in the muted ink of the page's theme.
  const CHIP_PX = 13;
  const CHIP_LINE_PX = 16;
  const CHIP_WEIGHT = 600;
  const CHIP_MIN_PX = 24;
  const CHIP_ICON_PX = 14;
  const CHIP_FILLS = { ok: ['#0A6355', '#FFFFFF'] };
  const LEAD_PX = 20;
  const LEAD_LINE_PX = 28;
  const INK_MUTED = { light: '#566079', navy: '#98A1B8', rust: '#2A3248' };
  const SWITCH_CHOICES = ['Auto', 'Light', 'Dark', 'Field'];
  // mdBook's themes the switch doesn't offer, which a reader may have saved before it.
  const SWITCH_RETIRED = ['coal', 'ayu'];
  const SWITCH_HEADER_PX = 960;
  const SWITCH_BUTTON_PX = 44;
  const SWITCH_TYPE_PX = 15;
  const SWITCH_LINE_PX = 20;
  // The width a narrow window is widened to, past 720 px, and how long the sidebar's slide
  // (240 ms, the system's slow step) is given to run.
  const SIDEBAR_WIDENED_PX = 800;
  const SIDEBAR_SLIDE_WAIT_MS = 400;
  // The most the check waits, from 720 px, for a sidebar put away when it first reads the page to
  // be shown by the page's scripts (#695), before it holds it put away.
  const SIDEBAR_SETTLE_MS = 2000;
  // The system's motion (`foundations.md`, *Motion*): no motion, quick, base and slow, as
  // computed styles write them, and its two easings.
  const DURATIONS = ['0s', '0.1s', '0.16s', '0.24s'];
  const EASINGS = ['cubic-bezier(0.2, 0, 0, 1)', 'cubic-bezier(0.3, 0, 1, 1)'];

  // `rgb(r, g, b)` or `rgba(r, g, b, a)` as `#RRGGBB` and its opacity, or null for a color that
  // isn't written that way.
  function hex(value) {
    const m = /^rgba?\(([\d.]+),\s*([\d.]+),\s*([\d.]+)(?:,\s*([\d.]+))?\)$/.exec(value);
    if (!m) return null;
    return {
      rgb: '#' + [m[1], m[2], m[3]].map(function (c) {
        return Number(c).toString(16).toUpperCase().padStart(2, '0');
      }).join(''),
      alpha: m[4] === undefined ? 1 : Number(m[4]),
    };
  }

  // The faded edges of a box's mask (`hpr.css`, the sidebar's list), as Chrome computes it: a
  // `linear-gradient` running down the box (no direction, `to bottom` or `180deg`) from
  // transparent to opaque at `top` px, opaque again at `calc(100% - bottom px)` and transparent
  // at the box's bottom edge, with `top` and `bottom` both above 0. Any other mask, or none, is
  // no fade: null.
  function fadeOf(win, box) {
    const s = win.getComputedStyle(box);
    const mask = s.getPropertyValue('mask-image') || s.getPropertyValue('-webkit-mask-image') || '';
    const m = /^linear-gradient\((.*)\)$/.exec(mask.trim());
    if (!m) return null;
    const args = [];
    let depth = 0, from = 0;
    for (let i = 0; i < m[1].length; i++) {
      const c = m[1][i];
      if (c === '(') depth++;
      else if (c === ')') depth--;
      else if (c === ',' && depth === 0) { args.push(m[1].slice(from, i).trim()); from = i + 1; }
    }
    args.push(m[1].slice(from).trim());
    if (/^(to\s|-?[\d.]+(deg|turn|rad|grad)$)/.test(args[0])) {
      if (args[0] !== 'to bottom' && args[0] !== '180deg') return null;
      args.shift();
    }
    if (args.length !== 4) return null;
    const stop = function (arg) {
      const k = /^(rgba?\([^)]*\))\s*(.*)$/.exec(arg);
      const c = k ? channels(k[1]) : null;
      return c ? { a: c.a, at: k[2] } : null;
    };
    const st = args.map(stop);
    if (st.some(function (x) { return x === null; })) return null;
    const top = /^([\d.]+)px$/.exec(st[1].at);
    const bottom = /^calc\(100% - ([\d.]+)px\)$/.exec(st[2].at);
    if (st[0].a !== 0 || !/^(0(px|%)?)?$/.test(st[0].at) || st[1].a !== 1 || !top
      || st[2].a !== 1 || !bottom || st[3].a !== 0 || !/^(100%)?$/.test(st[3].at)) return null;
    const f = { top: Number(top[1]), bottom: Number(bottom[1]) };
    return f.top > 0 && f.bottom > 0 ? f : null;
  }

  // A computed `rgb()` or `rgba()` color as its channels, 0 to 255, and its opacity, 0 to 1, or
  // null for a color that isn't written that way.
  function channels(value) {
    const m = /^rgba?\(([\d.]+),\s*([\d.]+),\s*([\d.]+)(?:,\s*([\d.]+))?\)$/.exec(value);
    if (!m) return null;
    return { r: Number(m[1]), g: Number(m[2]), b: Number(m[3]), a: m[4] === undefined ? 1 : Number(m[4]) };
  }

  // `top` drawn over `under` (opaque) at `top`'s opacity times `alpha`.
  function over(top, under, alpha) {
    const a = top.a * alpha;
    return {
      r: top.r * a + under.r * (1 - a),
      g: top.g * a + under.g * (1 - a),
      b: top.b * a + under.b * (1 - a),
      a: 1,
    };
  }

  // WCAG 2.2's contrast ratio of two opaque colors, from their relative luminance (1.4.3, and
  // its definition of relative luminance in sRGB).
  function contrast(a, b) {
    const lum = function (c) {
      const lin = [c.r, c.g, c.b].map(function (v) {
        const s = v / 255;
        return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
      });
      return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
    };
    const la = lum(a);
    const lb = lum(b);
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
  }

  // WCAG 2.2 AA's floor (1.4.3), which `foundations.md` (*Contrast*) makes the floor everywhere:
  // 4.5 : 1 for text, 3 : 1 for large text, 24 px and over, or 18.66 px (14 pt) and over in bold.
  const CONTRAST_TEXT = 4.5;
  const CONTRAST_LARGE = 3;
  function contrastFloor(s) {
    const size = parseFloat(s.fontSize);
    const bold = Number(s.fontWeight) >= 700;
    return size >= 24 || (bold && size >= 18.66) ? CONTRAST_LARGE : CONTRAST_TEXT;
  }

  // What an element's own box is drawn on, opaque: its background over its ancestors', down to
  // the first opaque one, or the browser's own canvas, white or, for a dark `color-scheme`, the
  // dark one Chrome paints. Also how much of the element's opacity, and its ancestors', comes
  // between its text and that background. `memo` holds the answers for one reading.
  function backdrop(win, doc, el, memo) {
    if (memo.has(el)) return memo.get(el);
    const s = win.getComputedStyle(el);
    const own = channels(s.backgroundColor);
    const opacity = Number(s.opacity);
    let answer;
    if (own && own.a === 1) {
      answer = { color: own, alpha: opacity };
    } else {
      const parent = el.parentElement;
      let under;
      if (parent) {
        under = backdrop(win, doc, parent, memo);
      } else {
        const dark = /dark/.test(s.colorScheme);
        under = { color: dark ? { r: 18, g: 18, b: 18, a: 1 } : { r: 255, g: 255, b: 255, a: 1 }, alpha: 1 };
      }
      answer = {
        color: own && own.a > 0 ? over(own, under.color, 1) : under.color,
        alpha: under.alpha * opacity,
      };
    }
    memo.set(el, answer);
    return answer;
  }

  // mdBook's defaults, by computed style (#383): colors off the system's roles, rounded corners
  // and shadows, and motion off its durations and easings. Every element of the body is read, its
  // `::before` and `::after` too, whether or not it is drawn now: the help popup and the copy
  // tooltip are in every page, hidden until asked for. A search hit (`mark`) and a search result
  // are made only when asked for, so one of each is added for the reading. Hover and focus aren't
  // read. `reduced` reads motion with the stylesheets' reduced-motion rules applied, where
  // everything must snap; `as` names the reading in its examples. `printing` reads a page with
  // its print rules applied, where neither motion nor a selection shows, and text marks aren't
  // read.
  //
  // Text marks (#383; `foundations.md`, *Icons*): a text that is nothing but marks (arrows,
  // dingbats, shapes, symbols, guillemets, an icon font's private characters) is an icon drawn
  // as a character. One fails in the page's chrome, outside its `main`, and as a `::before` or
  // `::after` anywhere: mdBook's `❱` fold toggles, its `✓` beside the chosen theme and its `»`
  // before a heading jumped to. A key's legend (`kbd`, as the help popup's `←`) is a key's name,
  // and prose in `main` may use a mark as a word.
  function styleDefaults(win, doc, theme, reduced, found, as, printing) {
    const allowed = ROLES[theme];
    const note = function (kind, el, pseudo, property, value) {
      found[kind + '_count']++;
      if (found[kind].length < EXAMPLES) {
        found[kind].push({
          selector: selector(el) + (pseudo || ''),
          property: property,
          value: value,
          theme: as || (theme + (reduced ? ', reduced motion' : '')),
        });
      }
    };
    // A role, opaque; transparent; or, for a background only, a role seen through: a dialog's
    // dimmed canvas (`foundations.md`, *Lines and shape*).
    const color = function (el, pseudo, property, value) {
      const h = hex(value);
      const ok = h !== null && (h.alpha === 0 || (allowed.indexOf(h.rgb) >= 0
        && (h.alpha === 1 || property === 'background-color')));
      if (!ok) note('color', el, pseudo, property, value);
    };
    // Text against what it is drawn on (`foundations.md`, *Contrast*): each element's own text,
    // and text a `::before` or `::after` draws, faded by any opacity between it and its
    // background. An opacity on a group fades its text the same way (#432).
    const memo = new Map();
    const legible = function (el, pseudo, s) {
      const ink = channels(s.color);
      if (!ink) return;
      const under = backdrop(win, doc, el, memo);
      let ground = under.color;
      if (pseudo) {
        const fill = channels(s.backgroundColor);
        if (fill && fill.a > 0) ground = over(fill, ground, 1);
      }
      const ratio = contrast(over(ink, ground, under.alpha), ground);
      const floor = contrastFloor(s);
      if (ratio < floor) {
        note('contrast', el, pseudo, 'color', s.color + ' at ' + ratio.toFixed(2) + ' : 1, under '
          + floor + ' : 1');
      }
    };
    const ownText = function (el) {
      return Array.from(el.childNodes).some(function (n) {
        return n.nodeType === 3 && n.textContent.trim() !== '';
      });
    };
    const main = doc.querySelector('main');
    const markText = function (el) {
      if (el.closest('kbd') || (main && main.contains(el))) return null;
      const node = Array.from(el.childNodes).find(function (n) {
        return n.nodeType === 3 && MARKS.test(n.textContent);
      });
      return node ? node.textContent.trim() : null;
    };
    const els = [doc.documentElement].concat(doc.body
      ? [doc.body].concat(Array.from(doc.body.querySelectorAll('*'))) : []);
    for (const el of els) {
      const tag = el.tagName.toLowerCase();
      if (tag === 'script' || tag === 'style' || tag === 'noscript' || tag === 'template') continue;
      const svg = el instanceof win.SVGElement;
      for (const pseudo of [null, '::before', '::after']) {
        const s = win.getComputedStyle(el, pseudo);
        if (pseudo && (s.content === 'none' || s.content === 'normal')) continue;
        if (!reduced && !printing && !svg) {
          const generated = pseudo ? /^"(.*)"$/s.exec(s.content) : null;
          const mark = pseudo ? (generated && MARKS.test(generated[1]) ? generated[1] : null)
            : markText(el);
          if (mark !== null) note('mark', el, pseudo, 'content', mark);
        }
        if (!reduced) {
          if (!svg && (pseudo ? /^["']/.test(s.content) && s.content.length > 2 : ownText(el))) {
            legible(el, pseudo, s);
          }
          color(el, pseudo, 'color', s.color);
          color(el, pseudo, 'background-color', s.backgroundColor);
          for (const side of ['top', 'right', 'bottom', 'left']) {
            const style = s.getPropertyValue('border-' + side + '-style');
            const width = parseFloat(s.getPropertyValue('border-' + side + '-width'));
            if (style !== 'none' && style !== 'hidden' && width > 0) {
              color(el, pseudo, 'border-' + side + '-color',
                s.getPropertyValue('border-' + side + '-color'));
            }
          }
          if (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) {
            color(el, pseudo, 'outline-color', s.outlineColor);
          }
          if (s.textDecorationLine !== 'none') {
            color(el, pseudo, 'text-decoration-color', s.textDecorationColor);
          }
          if (svg) {
            for (const property of ['fill', 'stroke']) {
              const value = s.getPropertyValue(property);
              if (value !== 'none' && !/^url\(/.test(value)) color(el, pseudo, property, value);
            }
          }
          for (const corner of ['top-left', 'top-right', 'bottom-right', 'bottom-left']) {
            const value = s.getPropertyValue('border-' + corner + '-radius');
            if (value !== '0px') note('shape', el, pseudo, 'border-' + corner + '-radius', value);
          }
          if (s.boxShadow !== 'none') note('shape', el, pseudo, 'box-shadow', s.boxShadow);
          // A filter or an image drawn as content paints colors the check can't read: mdBook
          // tints its copy icon with one.
          if (s.filter !== 'none') note('color', el, pseudo, 'filter', s.filter);
          if (s.backdropFilter && s.backdropFilter !== 'none') {
            note('color', el, pseudo, 'backdrop-filter', s.backdropFilter);
          }
          if (pseudo && /url\(/.test(s.content)) note('color', el, pseudo, 'content', 'an image');
          // A search hit is a selection, in the action fill, not a signal fill (#383).
          if (tag === 'mark') {
            const fill = hex(s.backgroundColor);
            if (!fill || fill.rgb !== ACTION[theme]) {
              note('color', el, pseudo, 'background-color', s.backgroundColor);
            }
          }
          if (s.textShadow !== 'none') note('shape', el, pseudo, 'text-shadow', s.textShadow);
          // Text selected is drawn on the action role at 22 % (`principles.md`, *One sweep*),
          // read on each element that shows text of its own; a page without the rule gets the
          // browser's own. Paper shows no selection.
          if (!printing && !pseudo && !svg && ownText(el)) {
            const value = win.getComputedStyle(el, '::selection').backgroundColor;
            const h = hex(value);
            if (!h || h.rgb !== ACTION[theme] || Math.abs(h.alpha - SELECTION_ALPHA) > 0.005) {
              note('selection', el, '::selection', 'background-color', value);
            }
          }
        }
        if (printing) continue;
        if (s.scrollBehavior !== 'auto') {
          note('motion', el, pseudo, 'scroll-behavior', s.scrollBehavior);
        }
        for (const kind of ['transition', 'animation']) {
          if (kind === 'animation' && s.animationName === 'none') continue;
          const durations = s.getPropertyValue(kind + '-duration').split(', ');
          const easings = s.getPropertyValue(kind + '-timing-function').split(/,\s*(?![^()]*\))/);
          durations.forEach(function (duration, i) {
            const easing = easings[i % easings.length];
            const ok = reduced
              ? duration === '0s'
              : DURATIONS.indexOf(duration) >= 0
                && (duration === '0s' || EASINGS.indexOf(easing) >= 0);
            if (!ok) note('motion', el, pseudo, kind, duration + ' ' + easing);
          });
          if (kind === 'animation' && s.animationIterationCount.split(', ').indexOf('infinite') >= 0) {
            note('motion', el, pseudo, 'animation-iteration-count', 'infinite');
          }
        }
      }
    }
  }

  // Each top-level media rule of the page's stylesheets whose condition matches `media`, applied
  // as if the reader's system met it (reduced motion, or a dark scheme): its rules inserted
  // unconditionally where it stands, so the cascade is the one that reader gets. Returns a
  // function that takes them out again.
  function applyMedia(doc, media) {
    const added = [];
    for (const sheet of Array.from(doc.styleSheets)) {
      if (sheet.disabled) continue;
      let rules;
      try { rules = sheet.cssRules; } catch (err) { continue; }
      for (let i = rules.length - 1; i >= 0; i--) {
        const rule = rules[i];
        if (!(rule instanceof doc.defaultView.CSSMediaRule)) continue;
        if (!media.test(rule.media.mediaText)) continue;
        const inner = Array.from(rule.cssRules).map(function (r) { return r.cssText; });
        for (let j = inner.length - 1; j >= 0; j--) {
          sheet.insertRule(inner[j], i + 1);
          added.push(sheet.cssRules[i + 1]);
        }
      }
    }
    return function () {
      for (const rule of added) {
        const sheet = rule.parentStyleSheet;
        const index = Array.from(sheet.cssRules).indexOf(rule);
        if (index >= 0) sheet.deleteRule(index);
      }
    };
  }

  // Every style rule of the page's stylesheets that names `:target`, copied after itself with an
  // attribute in its place, and every element with an id given the attribute: the page as if
  // each of them were the one jumped to, which a stylesheet can draw a mark before (#383). The
  // copy has the same specificity and stands where the rule does, so the cascade is the one a
  // reader who jumps there gets. Returns a function that takes it all out again.
  function applyTarget(win, doc) {
    const added = [];
    const walk = function (holder) {
      let rules;
      try { rules = holder.cssRules; } catch (err) { return; }
      for (let i = rules.length - 1; i >= 0; i--) {
        const rule = rules[i];
        if (rule instanceof win.CSSImportRule) {
          if (rule.styleSheet) walk(rule.styleSheet);
        } else if (rule instanceof win.CSSStyleRule && TARGET.test(rule.selectorText)) {
          const copy = rule.cssText.replace(rule.selectorText,
            rule.selectorText.replace(TARGETS, '[' + TARGET_ATTR + ']'));
          holder.insertRule(copy, i + 1);
          added.push(holder.cssRules[i + 1]);
        } else if (rule.cssRules) {
          // A grouping rule, or a style rule with rules nested in it.
          walk(rule);
        }
      }
    };
    for (const sheet of Array.from(doc.styleSheets)) {
      if (!sheet.disabled) walk(sheet);
    }
    const marked = Array.from(doc.querySelectorAll('[id]'));
    for (const el of marked) el.setAttribute(TARGET_ATTR, '');
    return function () {
      for (const el of marked) el.removeAttribute(TARGET_ATTR);
      for (const rule of added) {
        const holder = rule.parentRule || rule.parentStyleSheet;
        const index = Array.from(holder.cssRules).indexOf(rule);
        if (index >= 0) holder.deleteRule(index);
      }
    };
  }

  // Whether a media query list applies on paper: a query for print or all, or for no type, whose
  // features hold (the frame's width stands in for the paper's); `not` turns it over.
  function onPaper(win, text) {
    return text.split(',').some(function (part) {
      let query = part.trim().toLowerCase().replace(/^only\s+/, '');
      const not = /^not\s+/.test(query);
      if (not) query = query.replace(/^not\s+/, '');
      let type = 'all';
      const typed = /^([a-z-]+)(?:\s+and\s+(.*))?$/.exec(query);
      if (typed) {
        type = typed[1];
        query = typed[2] || '';
      }
      const holds = (type === 'all' || type === 'print')
        && (query === '' || win.matchMedia(query).matches);
      return not ? !holds : holds;
    });
  }

  // The page as it prints (#383): each media list of its stylesheets, their `@media` rules and
  // imports that names `print` or `screen`, and that applies on paper but not on screen or the
  // other way round, set to `all` or `not all`, so the stylesheets' print rules apply (mdBook's
  // `print.css` among them) and their screen rules don't. A headless browser can't be told to
  // print from a page, so the page is read on screen with paper's rules. Returns a function
  // that puts every list back.
  function applyPrint(win, doc) {
    const changed = [];
    const flip = function (list) {
      const text = list.mediaText;
      if (!/\b(print|screen)\b/i.test(text)) return;
      const paper = onPaper(win, text);
      if (win.matchMedia(text).matches === paper) return;
      list.mediaText = paper ? 'all' : 'not all';
      changed.push([list, text]);
    };
    const walk = function (holder) {
      let rules;
      try { rules = holder.cssRules; } catch (err) { return; }
      for (const rule of Array.from(rules)) {
        if (rule.media && rule instanceof win.CSSMediaRule) flip(rule.media);
        if (rule instanceof win.CSSImportRule) {
          flip(rule.media);
          if (rule.styleSheet) walk(rule.styleSheet);
        } else if (rule.cssRules) {
          walk(rule);
        }
      }
    };
    for (const sheet of Array.from(doc.styleSheets)) {
      if (sheet.disabled) continue;
      flip(sheet.media);
      walk(sheet);
    }
    return function () {
      for (let i = changed.length - 1; i >= 0; i--) changed[i][0].mediaText = changed[i][1];
    };
  }

  // The colors an element and its `::before` and `::after` are drawn in, as one string each, for
  // comparing two readings of one page.
  const COLOR_PROPERTIES = ['color', 'background-color', 'border-top-color',
    'border-right-color', 'border-bottom-color', 'border-left-color', 'outline-color',
    'text-decoration-color', 'fill', 'stroke'];
  function colorsOf(win, els) {
    const out = [];
    for (const el of els) {
      for (const pseudo of [null, '::before', '::after']) {
        const s = win.getComputedStyle(el, pseudo);
        if (pseudo && (s.content === 'none' || s.content === 'normal')) {
          out.push(null);
          continue;
        }
        out.push(COLOR_PROPERTIES.map(function (p) { return s.getPropertyValue(p); }));
      }
    }
    return out;
  }

  // How long the print page's chapters may take to load, from the check's own server.
  const BOOK_MOST_MS = 10000;
  // The page on paper (#383; `web.md`, *Print*), read with its print rules applied
  // ([`applyPrint`]) in the theme it is in, and on mdBook's pages that switch, in the other too:
  // - the light theme's values whatever the theme: every color one of the light theme's roles,
  //   with the reading's other checks of color, shape and contrast ([`styleDefaults`]), and on a
  //   page that switches, every element drawn in the same colors in every theme;
  // - navigation and the theme's controls hidden: no `nav`, button, text field, menu or search
  //   drawn, nor anything inside one;
  // - each link drawn out of the page (not to a place on it), in `main` or around it, as the
  //   title block's are, followed by its address, as a `::before` or `::after` that holds its
  //   `href`;
  // - table rows, notes and title blocks each kept on one sheet (`break-inside: avoid`);
  // - each title block drawn, with its version and its date of issue;
  // - nothing fixed to the window, which would be drawn over the top of every sheet.
  // The print page shows a cover (`print.rs`), and the site's script loads its chapters after the
  // page, as `hprBook`, and places them in it when the browser is about to print: they are
  // waited for and placed so here, and must all arrive, and all leave again when printing ends.
  async function probePrint(win, doc, found) {
    const note = function (el, pseudo, property, value, as) {
      found.print_count++;
      if (found.print.length < EXAMPLES) {
        found.print.push({
          selector: selector(el) + (pseudo || ''), property: property, value: value, theme: as,
        });
      }
    };
    const book = doc.getElementById('hpr-print-cover');
    const main = doc.querySelector('main');
    const titles = function () { return main ? main.querySelectorAll('h1').length : 0; };
    const shown = titles();
    if (book) {
      const until = Date.now() + BOOK_MOST_MS;
      while (!win.hprBook && Date.now() < until) {
        await new Promise(function (resolve) { setTimeout(resolve, 50); });
      }
      win.dispatchEvent(new win.Event('beforeprint'));
      const chapters = (String(win.hprBook || '').match(/<h1[ >]/g) || []).length;
      if (!chapters) note(book, null, 'content', 'its chapters never loaded', 'print');
      if (titles() !== shown + chapters) {
        note(book, null, 'content', (titles() - shown) + ' of the ' + chapters
          + ' chapters placed as the page prints', 'print');
      }
    }
    try {
      await probePrinted(win, doc, found, note);
    } finally {
      if (book) {
        win.dispatchEvent(new win.Event('afterprint'));
        await settle(win, doc);
        if (titles() !== shown) {
          note(book, null, 'content', (titles() - shown) + ' chapters left once printing ends',
            'print');
        }
      }
    }
  }

  // The page on paper, as [`probePrint`] reads it, its findings in `found` and taken by `note`.
  async function probePrinted(win, doc, found, note) {
    const root = doc.documentElement;
    const themeClass = function () {
      return root.classList.contains('navy') ? 'navy'
        : root.classList.contains('rust') ? 'rust' : 'light';
    };
    const els = [root].concat(doc.body
      ? [doc.body].concat(Array.from(doc.body.querySelectorAll('*'))) : [])
      .filter(function (el) {
        return ['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE'].indexOf(el.tagName) < 0;
      });
    const read = function (as) {
      const sub = {};
      for (const kind of ['color', 'shape', 'contrast', 'motion', 'selection', 'mark']) {
        sub[kind] = [];
        sub[kind + '_count'] = 0;
      }
      styleDefaults(win, doc, 'light', false, sub, as, true);
      for (const kind of Object.keys(sub).filter(function (k) { return !/_count$/.test(k); })) {
        found.print_count += sub[kind + '_count'];
        for (const ex of sub[kind]) {
          if (found.print.length < EXAMPLES) found.print.push(ex);
        }
      }
      // Navigation is read by what it holds as well: mdBook's page arrows are links fixed to the
      // window's sides inside a `nav` with no height of its own.
      for (const el of doc.querySelectorAll(PRINT_HIDDEN)) {
        if (el.type === 'hidden') continue;
        const shown = drawn(win, el) ? el : Array.from(el.querySelectorAll('*')).find(function (c) {
          return drawn(win, c);
        });
        if (shown) note(shown, null, 'display', 'drawn on paper', as);
      }
      for (const a of doc.querySelectorAll('a[href]')) {
        const href = a.getAttribute('href');
        if (href === '' || href.charAt(0) === '#' || !drawn(win, a)) continue;
        const shows = ['::before', '::after'].some(function (pseudo) {
          const content = win.getComputedStyle(a, pseudo).content;
          return /^"/.test(content) && content.indexOf(href) >= 0;
        });
        if (!shows) note(a, '::after', 'content', 'no address (' + href + ')', as);
      }
      for (const el of doc.querySelectorAll(PRINT_WHOLE)) {
        const value = win.getComputedStyle(el).breakInside;
        if (drawn(win, el) && value !== 'avoid' && value !== 'avoid-page') {
          note(el, null, 'break-inside', value, as);
        }
      }
      // Nothing fixed to the window: a browser draws it on every sheet, over whatever stands
      // there, as the theme's colored rule along the window's top once covered the top of each
      // sheet's first line and box.
      for (const el of els) {
        if (!drawn(win, el)) continue;
        for (const pseudo of [null, '::before', '::after']) {
          const style = win.getComputedStyle(el, pseudo);
          if (style.position !== 'fixed' || style.display === 'none') continue;
          if (pseudo && (style.content === 'none' || style.content === 'normal')) continue;
          note(el, pseudo, 'position', 'fixed, drawn over every sheet', as);
        }
      }
      for (const block of doc.querySelectorAll('.fs-titleblock')) {
        if (!drawn(win, block)) {
          note(block, null, 'display', 'not drawn on paper', as);
          continue;
        }
        for (const name of TITLE_BLOCK_PRINTED) {
          const field = Array.from(block.querySelectorAll('.k')).find(function (k) {
            return k.textContent.trim() === name;
          });
          const entry = field && field.nextElementSibling;
          if (!field || !drawn(win, field) || !entry || !drawn(win, entry)
            || entry.textContent.trim() === '') {
            note(block, null, name, 'not drawn on paper', as);
          }
        }
      }
      for (const foot of doc.querySelectorAll('footer.fs-foot')) {
        if (!drawn(win, foot)) {
          note(foot, null, 'display', 'not drawn on paper', as);
          continue;
        }
        for (const word of FOOT_PRINTED) {
          const entry = Array.from(foot.querySelectorAll('span')).find(function (span) {
            return span.textContent.trim().startsWith(word + ' ');
          });
          if (!entry || !drawn(win, entry)
            || entry.textContent.trim().slice(word.length).trim() === '') {
            note(foot, null, word, 'not drawn on paper', as);
          }
        }
      }
      return colorsOf(win, els);
    };
    const undo = applyPrint(win, doc);
    try {
      await settle(win, doc);
      const first = themeClass();
      const colors = read('print, from ' + first);
      if (doc.getElementById('mdbook-tomorrow-night-css') && root.classList.contains('js')) {
        for (const other of afterFirst(first)) {
          switchTheme(doc, other);
          await settle(win, doc);
          const others = read('print, from ' + other);
          let i = 0;
          for (const el of els) {
            for (const pseudo of [null, '::before', '::after']) {
              const a = colors[i];
              const b = others[i];
              i++;
              if (a === null && b === null) continue;
              if (a === null || b === null) {
                note(el, pseudo, 'content', 'drawn from one theme only', 'print');
                continue;
              }
              COLOR_PROPERTIES.forEach(function (p, k) {
                if (a[k] !== b[k]) {
                  note(el, pseudo, p, a[k] + ' from ' + first + ', ' + b[k] + ' from ' + other,
                    'print');
                }
              });
            }
          }
        }
        switchTheme(doc, first);
        await settle(win, doc);
      }
    } finally {
      undo();
      await settle(win, doc);
    }
  }

  // The theme a page is shown in: mdBook gives the dark ones a dark `color-scheme`. It picks
  // navy for a reader whose system is dark, and a headless browser may say it is. Field is
  // light in scheme and drawn only with scripts on (mdBook's `html:not(.js)` rules give a page
  // without them the light colors whatever its class), so it is told by its class.
  function themeOf(win, doc) {
    const root = doc.documentElement;
    if (/dark/.test(win.getComputedStyle(root).colorScheme)) return 'navy';
    return root.classList.contains('rust') && root.classList.contains('js') ? 'rust' : 'light';
  }

  // mdBook's switch between its light, navy and rust themes, as its `set_theme` makes it,
  // without remembering it: the page's class, and the code colors for that theme (mdBook's
  // `highlight.css` for light and rust, Tomorrow Night for navy).
  function switchTheme(doc, theme) {
    const sheet = function (id, disabled) {
      const link = doc.getElementById(id);
      if (link) link.disabled = disabled;
    };
    sheet('mdbook-highlight-css', theme === 'navy');
    sheet('mdbook-tomorrow-night-css', theme !== 'navy');
    sheet('mdbook-ayu-highlight-css', true);
    doc.documentElement.classList.remove('light', 'navy', 'coal', 'ayu', 'rust');
    doc.documentElement.classList.add(theme);
  }

  // The transitions a change of class starts, run to their end: colors read during one are
  // halfway between two roles. Finishing them, not waiting, needs no frames, which a busy page
  // may not get in time.
  async function settle(win, doc) {
    for (const a of doc.getAnimations()) {
      if (Number.isFinite(a.effect.getComputedTiming().endTime)) a.finish();
    }
    await nextFrames(win);
  }

  // What a reader with a keyboard, a screen in Windows' high-contrast mode, or a sticky bar over
  // the page gets (#383; `web.md`, *Theme* and *Accessibility*), read in the theme the page loads
  // in:
  // - the focus ring: every element a keyboard reaches, focused as by the keyboard, draws a 2 px
  //   solid outline in the action role, 2 px from its edge; a control hidden for its picture (the
  //   zoom's checkbox) draws it on the element after it;
  // - forced colors, which paint every color in the reader's own few and drop backgrounds' tints:
  //   a box set apart from what is behind it only by its fill must have a border or an outline
  //   there, an inline icon must be drawn in its text color, and an icon painted through a mask
  //   (a background shaped by an image) must keep its own colors (`forced-color-adjust: none`);
  // - a bar fixed or stuck to the top of the window must be covered by the page's
  //   `scroll-padding-top`, so what the keyboard focuses never scrolls under it (2.4.11);
  // - mdBook's script scrolls to the top smoothly on a click on the menu bar's title, motion no
  //   stylesheet can turn off: the click must ask for no smooth scroll.
  function probeAccess(win, doc, found) {
    const theme = themeOf(win, doc);
    const note = function (kind, el, pseudo, property, value) {
      found[kind + '_count']++;
      if (found[kind].length < EXAMPLES) {
        found[kind].push({
          selector: selector(el) + (pseudo || ''), property: property, value: value, theme: theme,
        });
      }
    };
    const view = doc.documentElement.clientWidth;
    const tall = win.innerHeight;
    const els = doc.body ? Array.from(doc.body.querySelectorAll('*')) : [];
    const boxOf = function (el) {
      const r = el.getBoundingClientRect();
      return r.width > HIDDEN_BOX_PX && r.height > HIDDEN_BOX_PX ? r : null;
    };

    // The focus ring, once for each kind of element: its tag, classes and type, and its
    // ancestors' tags and classes, four steps up, ids left out. print.html holds every chapter,
    // thousands of links that differ only in where they go, and each focus lays the page out.
    const kindOf = function (el) {
      const steps = [];
      for (let e = el; e && e.nodeType === 1 && steps.length < 4; e = e.parentElement) {
        steps.unshift(e.tagName + '.' + Array.from(e.classList).sort().join('.')
          + (e.getAttribute('type') ? '[' + e.getAttribute('type') + ']' : ''));
        if (e.tagName === 'BODY') break;
      }
      return steps.join('>');
    };
    const kinds = new Set();
    const before = doc.activeElement;
    for (const el of doc.querySelectorAll(
      'a[href], button, input, select, textarea, summary, [tabindex]')) {
      if (el.tabIndex < 0 || el.disabled) continue;
      const key = kindOf(el);
      if (kinds.has(key)) continue;
      el.focus({ preventScroll: true, focusVisible: true });
      if (doc.activeElement !== el) continue;
      kinds.add(key);
      if (!el.matches(':focus-visible')) {
        throw new Error('the browser did not draw ' + selector(el) + ' as focused by the keyboard');
      }
      const ring = el.getClientRects().length && !boxOf(el) ? el.nextElementSibling : el;
      if (!ring) {
        note('focus', el, null, 'outline', 'none: hidden, with nothing after it to draw on');
        continue;
      }
      const s = win.getComputedStyle(ring);
      const h = hex(s.outlineColor);
      const ok = s.outlineStyle === 'solid' && s.outlineWidth === '2px'
        && s.outlineOffset === '2px' && h !== null && h.alpha === 1 && h.rgb === ACTION[theme];
      if (!ok) {
        note('focus', ring, null, 'outline', s.outlineWidth + ' ' + s.outlineStyle + ' '
          + s.outlineColor + ', offset ' + s.outlineOffset);
      }
      // The ring drawn whole by any box that contains its paint (`contain`, or
      // `content-visibility: auto`), which clips what it holds at its padding and clip margin.
      // A box that scrolls on the way decides what of the ring shows, as the reader scrolls it.
      const out = parseFloat(s.outlineOffset) + parseFloat(s.outlineWidth);
      const rr = ring.getBoundingClientRect();
      for (let a = ring.parentElement; a && a !== doc.body; a = a.parentElement) {
        const as = win.getComputedStyle(a);
        if (/^(auto|scroll)$/.test(as.overflowX) || /^(auto|scroll)$/.test(as.overflowY)) break;
        const paints = /\b(paint|strict|content)\b/.test(as.contain)
          || as.contentVisibility === 'auto';
        if (!paints) continue;
        const b = a.getBoundingClientRect();
        const m = parseFloat(as.overflowClipMargin) || 0;
        const x0 = b.left + a.clientLeft - m, y0 = b.top + a.clientTop - m;
        const x1 = b.left + a.clientLeft + a.clientWidth + m;
        const y1 = b.top + a.clientTop + a.clientHeight + m;
        if (rr.left - out < x0 - 0.5 || rr.right + out > x1 + 0.5
          || rr.top - out < y0 - 0.5 || rr.bottom + out > y1 + 0.5) {
          note('focus', ring, null, 'outline', 'cut by the edge of ' + selector(a));
          break;
        }
      }
    }
    if (doc.activeElement && doc.activeElement !== before) doc.activeElement.blur();

    // Every ring whole, where its element is (ADR-345): the ring of each element a keyboard
    // reaches, drawn whole inside the window and inside each box around it that cuts what
    // passes its sides, when the element itself shows whole there. A box that scrolls sideways
    // cuts it too, unless it can still scroll that way: a ring adds nothing to what a box
    // scrolls, so at the end of its scroll a ring past its edge is never seen. At 320 px the
    // content's box, with 1 px of padding, cut every ring at the column's left edge, and the
    // header's title, on a row the bar's width, had its ring past both of the window's sides.
    // Up and down, a page scrolls: there the window's top, or the strip fixed along it, while
    // the page is at its top, and the scroll padding at the page's bottom, are read (below).
    const lead = win.getComputedStyle(doc.body, '::before');
    const strip = lead.content !== 'none' && lead.position === 'fixed'
      && parseFloat(lead.top) === 0 ? parseFloat(lead.height) || 0 : 0;
    const clips = new Map();
    const clipOf = function (a) {
      if (!clips.has(a)) {
        const as = win.getComputedStyle(a);
        const x = as.overflowX;
        let box = null;
        // A box that clips with `clip` is left to the window's rule: on the site only mdBook's
        // page body clips so, and its sides are the window's.
        if (x !== 'visible' && x !== 'clip') {
          const b = a.getBoundingClientRect();
          const left = b.left + a.clientLeft;
          box = { left: left, right: left + a.clientWidth, scrolls: x === 'auto' || x === 'scroll' };
        }
        clips.set(a, box);
      }
      return clips.get(a);
    };
    for (const el of doc.querySelectorAll(
      'a[href], button, input, select, textarea, summary, [tabindex]')) {
      if (el.tabIndex < 0 || el.disabled || !boxOf(el)) continue;
      if (win.getComputedStyle(el).visibility === 'hidden') continue;
      const r = el.getBoundingClientRect();
      if (r.left < -SLACK_PX || r.right > view + SLACK_PX) continue;
      let cut = null;
      if (r.left - RING_OUT_PX < -SLACK_PX || r.right + RING_OUT_PX > view + SLACK_PX) {
        cut = 'the window';
      }
      for (let a = el.parentElement; !cut && a && a !== doc.documentElement; a = a.parentElement) {
        const c = clipOf(a);
        if (!c) continue;
        if (r.left < c.left - SLACK_PX || r.right > c.right + SLACK_PX) break;
        const leftCut = r.left - RING_OUT_PX < c.left - SLACK_PX
          && !(c.scrolls && a.scrollLeft > SLACK_PX);
        const rightCut = r.right + RING_OUT_PX > c.right + SLACK_PX
          && !(c.scrolls && a.scrollLeft + a.clientWidth < a.scrollWidth - SLACK_PX);
        if (leftCut || rightCut) cut = selector(a);
      }
      // At the window's top, below the strip a page fixes there: the header's controls, which
      // stand at the top while the page is at its top.
      if (!cut && r.top >= -SLACK_PX && r.bottom <= tall + SLACK_PX
        && r.top - RING_OUT_PX < strip - SLACK_PX) {
        cut = strip ? 'the strip along the window\'s top' : 'the window\'s top';
      }
      if (cut) note('focus', el, null, 'outline', 'its ring cut by the side of ' + cut);
    }
    // A control the keyboard focuses below the window is scrolled in only as far as the page's
    // scroll padding at the bottom leaves, so under a ring's reach its ring is cut there.
    const padBottom = parseFloat(win.getComputedStyle(doc.documentElement).scrollPaddingBottom)
      || 0;
    if (padBottom < RING_OUT_PX - SLACK_PX) {
      note('focus', doc.documentElement, null, 'scroll-padding-bottom', padBottom + ' px, under '
        + 'a ring\'s ' + RING_OUT_PX + ' px: a control the keyboard scrolls in at the window\'s '
        + 'bottom has its ring cut');
    }

    // One sweep in the page's own colors finds what forced colors and a sticky bar could
    // affect: boxes set apart from what is behind them only by a fill, inline icons, icons
    // painted through a mask, and bars fixed or stuck to the window's top. mdBook's script takes
    // its menu bar's `sticky` class off at load, below 1,080 px, and puts it back when the reader
    // scrolls up: the bar is read as it sticks, on a phone two rows tall.
    const memo = new Map();
    const layers = [];
    const icons = [];
    const masked = [];
    const bars = [];
    const TABLE = ['TABLE', 'THEAD', 'TBODY', 'TFOOT', 'TR', 'TH', 'TD', 'CAPTION'];
    const menuBar = doc.getElementById('mdbook-menu-bar');
    const unstuck = menuBar !== null && !menuBar.classList.contains('sticky');
    if (unstuck) menuBar.classList.add('sticky');
    for (const el of els) {
      if (el instanceof win.SVGElement) {
        if (el.getClientRects().length) icons.push(el);
        continue;
      }
      const s = win.getComputedStyle(el);
      if (s.display === 'none') continue;
      for (const pseudo of [null, '::before', '::after']) {
        const p = pseudo ? win.getComputedStyle(el, pseudo) : s;
        if (pseudo && (p.content === 'none' || p.content === 'normal')) continue;
        // An icon is a mask drawn from an image; a mask of gradients alone (the sidebar list's
        // fade, `hpr.css`) shapes no icon for forced colors to erase.
        const mask = p.getPropertyValue('mask-image') || p.getPropertyValue('-webkit-mask-image');
        if (mask && /url\(/.test(mask)) masked.push([el, pseudo]);
      }
      // Fixed to the window, not to a box: a transform or `will-change` on a box around it (the
      // page's own layer on a phone) would carry it away with the page. CSSOM View gives such an
      // element an `offsetParent`, and one fixed to the window none.
      if (s.position === 'fixed' && s.visibility !== 'hidden' && el.offsetParent !== null
          && boxOf(el)) {
        note('sticky', el, null, 'position', 'fixed inside ' + selector(el.offsetParent)
          + ', which carries it with the page');
      }
      if ((s.position === 'sticky' || s.position === 'fixed') && s.visibility !== 'hidden') {
        const r = boxOf(el);
        if (r && r.width >= view / 2 && r.height < tall / 2) {
          const top = parseFloat(s.top);
          // A sticky bar sticks `top` from the window's top edge; a fixed one is where it is.
          const reach = s.position === 'sticky' ? (Number.isFinite(top) ? top + r.height : null)
            : (r.top <= SLACK_PX ? r.bottom : null);
          if (reach !== null) bars.push([el, reach]);
        }
      }
      if (s.display === 'contents' || /^inline/.test(s.display) || TABLE.indexOf(el.tagName) >= 0) {
        continue;
      }
      const fill = channels(s.backgroundColor);
      if (!fill || fill.a === 0 || !el.parentElement || !boxOf(el)) continue;
      const behind = backdrop(win, doc, el.parentElement, memo).color;
      const own = over(fill, behind, 1);
      const same = Math.abs(own.r - behind.r) < 1 && Math.abs(own.g - behind.g) < 1
        && Math.abs(own.b - behind.b) < 1;
      if (!same) layers.push([el, s.backgroundColor]);
    }
    if (unstuck) menuBar.classList.remove('sticky');

    // The menu bar off its place (ADR-345): mdBook's script sets the `top` of a bar not stuck
    // to where the page was when the reader turned from scrolling up to down, and the bar stayed
    // there, over the page's text, until scrolled out. `hpr.css` holds a bar not stuck at the
    // page's top. Read with mdBook's `top` set, and put back.
    if (menuBar !== null) {
      const stuck = menuBar.classList.contains('sticky');
      const was = menuBar.style.top;
      if (stuck) menuBar.classList.remove('sticky');
      menuBar.style.top = '400px';
      const lifted = parseFloat(win.getComputedStyle(menuBar).top) || 0;
      menuBar.style.top = was;
      if (stuck) menuBar.classList.add('sticky');
      if (Math.abs(lifted) > SLACK_PX) {
        note('sticky', menuBar, null, 'top', lifted + 'px when not stuck, a band over the page');
      }
    }

    const scroller = doc.scrollingElement || doc.documentElement;
    // The menu bar after one scroll step, however long (#1416). On a step up mdBook's script parks
    // a bar that is out of the window its own height and 50 px above where the page just was, so
    // that slow scrolling meets it; after one long step that place is inside the window. Four
    // steps down the page and up it, each a scroll event the script reads as the reader's: down,
    // up by the length that would park the bar in the window's middle, up again, and down by half
    // the bar. After each the bar is stuck to the window's top or out of the window.
    if (menuBar !== null) {
      const barTall = menuBar.offsetHeight;
      const step = Math.round(barTall + 50 + tall / 2);
      const from = 3 * step;
      const started = scroller.scrollTop;
      if (barTall > 0 && scroller.scrollHeight - scroller.clientHeight >= from) {
        const goTo = function (y) {
          scroller.scrollTop = y;
          doc.dispatchEvent(new win.Event('scroll'));
        };
        goTo(0);
        for (const [words, y] of [['one step down of ' + from + ' px', from], ['one step up of ' + step + ' px', from - step],
          ['a second step up of ' + step + ' px', from - 2 * step], ['a step down again', from - 2 * step + Math.round(barTall / 2)]]) {
          goTo(y);
          const r = menuBar.getBoundingClientRect();
          if (r.bottom > SLACK_PX && r.top < tall - SLACK_PX && Math.abs(r.top) > SLACK_PX) {
            note('sticky', menuBar, null, 'place', Math.round(r.top) + ' px down the window after ' + words);
          }
        }
        // As a page just loaded has it: at the top, turned from down to up there, so not stuck.
        for (const y of [0, 10, 0, started]) goTo(y);
      }
    }

    // The bars, against the padding that keeps what is scrolled to out from under them.
    const padding = parseFloat(win.getComputedStyle(scroller).scrollPaddingTop) || 0;
    for (const [el, reach] of bars) {
      if (padding + SLACK_PX < reach) {
        note('sticky', el, null, 'scroll-padding-top', padding + 'px, under a bar reaching '
          + Math.round(reach * 10) / 10 + ' px');
      }
    }

    // Forced colors: the stylesheets' rules for them applied, each candidate read again.
    const undo = applyMedia(doc, /forced-colors:\s*active/);
    try {
      for (const [el, fill] of layers) {
        const s = win.getComputedStyle(el);
        if (s.forcedColorAdjust === 'none') continue;
        const bordered = ['top', 'right', 'bottom', 'left'].some(function (side) {
          const style = s.getPropertyValue('border-' + side + '-style');
          return style !== 'none' && style !== 'hidden'
            && parseFloat(s.getPropertyValue('border-' + side + '-width')) > 0;
        }) || (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0);
        if (!bordered) note('forced', el, null, 'background-color', fill + ' with no border');
      }
      for (const el of icons) {
        const s = win.getComputedStyle(el);
        for (const property of ['fill', 'stroke']) {
          const value = s.getPropertyValue(property);
          if (value !== 'none' && !/^url\(/.test(value) && value !== s.color) {
            note('forced', el, null, property, value + ', not its text color ' + s.color);
          }
        }
      }
      for (const [el, pseudo] of masked) {
        if (win.getComputedStyle(el, pseudo).forcedColorAdjust !== 'none') {
          note('forced', el, pseudo, 'mask-image', 'an icon drawn through a mask, its colors forced');
        }
      }
    } finally {
      undo();
    }

    // The title's click, with every way a script scrolls watched for a smooth scroll.
    const title = doc.querySelector('.menu-title');
    if (title) {
      const asked = [];
      const watched = [
        [win.Element.prototype, 'scrollTo'], [win.Element.prototype, 'scroll'],
        [win.Element.prototype, 'scrollBy'], [win.Element.prototype, 'scrollIntoView'],
        [win, 'scrollTo'], [win, 'scroll'], [win, 'scrollBy'],
      ];
      const saved = watched.map(function (w) {
        return [Object.prototype.hasOwnProperty.call(w[0], w[1]), w[0][w[1]]];
      });
      const at = scroller.scrollTop;
      watched.forEach(function (w, i) {
        w[0][w[1]] = function (options) {
          if (options && typeof options === 'object' && options.behavior === 'smooth') {
            asked.push(w[1]);
          }
          return saved[i][1].apply(this, arguments);
        };
      });
      // The title is a link to the landing page: the frame stays on this page.
      const stay = function (event) { event.preventDefault(); };
      win.addEventListener('click', stay, true);
      try {
        title.click();
      } finally {
        win.removeEventListener('click', stay, true);
        watched.forEach(function (w, i) {
          if (saved[i][0]) w[0][w[1]] = saved[i][1]; else delete w[0][w[1]];
        });
        scroller.scrollTop = at;
      }
      for (const how of asked) {
        note('motion', title, null, 'scroll-behavior', 'smooth, asked by a script with ' + how
          + ' on a click');
      }
    }
  }

  async function probeDefaults(win, doc, found) {
    // A search hit and a search result, as mdBook's search makes them.
    const p = doc.querySelector('main p');
    if (p) {
      const hit = doc.createElement('mark');
      hit.setAttribute('data-markjs', 'true');
      hit.textContent = 'hit';
      p.appendChild(hit);
    }
    const results = doc.getElementById('mdbook-searchresults');
    if (results) {
      const li = doc.createElement('li');
      li.className = 'focus';
      li.innerHTML = '<a href="#">A result</a><span class="teaser">a teaser</span>';
      results.appendChild(li);
    }
    const first = themeOf(win, doc);
    // Read as if every element with an id were the one jumped to, for what a stylesheet draws
    // before a heading jumped to; the readings after it are of the page as it loads.
    const untarget = applyTarget(win, doc);
    styleDefaults(win, doc, first, false, found);
    untarget();
    const undo = applyMedia(doc, /prefers-reduced-motion:\s*reduce/);
    styleDefaults(win, doc, first, true, found);
    undo();
    // As a reader with scripts off gets the page: mdBook's script adds `js` to the root before
    // the page draws, and without it mdBook's stylesheets give `html:not(.js)` their own colors
    // and a 0.3 s slide (#383). The class names the stylesheets' rules, so taking it off applies
    // them; the page's theme is the one it was saved with, as for that reader.
    if (doc.documentElement.classList.contains('js')) {
      doc.documentElement.classList.remove('js');
      await settle(win, doc);
      const bare = themeOf(win, doc);
      styleDefaults(win, doc, bare, false, found, bare + ', scripts off');
      // And with a dark system, where mdBook's stylesheets pick their own dark colors.
      if (bare === 'light') {
        const light = applyMedia(doc, /prefers-color-scheme:\s*dark/);
        await settle(win, doc);
        styleDefaults(win, doc, 'navy', false, found, 'navy, scripts off, a dark system');
        light();
        await settle(win, doc);
      }
      doc.documentElement.classList.add('js');
      await settle(win, doc);
    }
    // The other themes, on mdBook's pages that switch: Field, then the other of light and navy. A
    // page without mdBook's code stylesheets, or its sidebar for readers without scripts, is read
    // in the theme it loads in.
    if (doc.getElementById('mdbook-tomorrow-night-css') && doc.documentElement.classList.contains('js')) {
      for (const other of afterFirst(first)) {
        switchTheme(doc, other);
        // The colors change over the theme's transitions: read them once those have run.
        await settle(win, doc);
        if (themeOf(win, doc) !== other) throw new Error('the page did not switch to ' + other);
        styleDefaults(win, doc, other, false, found);
      }
    }
  }

  // The product system's type scale (`foundations.md`, *Type*): each token's size and line
  // height in pixels at the scale's own sizes, and its family. Archivo is the prose family,
  // Cascadia Mono the data one. `hero` is for print covers and splash screens, not these pages.
  // The web's level table (`foundations.md`, *Type*, at the pinned revision; ADR-343) sets every
  // page's words in Archivo at sizes the system's own check, which still carries Rev E's numbers,
  // doesn't list: the title 32/36 and a part's name 24/28 as the system's mdBook theme draws them
  // (`fusionspace-mdbook.css`), the menu bar's title 20/24 (the same theme's `.menu-title`), a
  // button, a control and the navigation 15/20, a label or a column head 13/18, and a status
  // chip, a note's heading or a signal word 13/16. Of these, only a signal word (CAUTION,
  // WARNING) is set in capitals.
  const WEB_LEVELS = [[32, 36, 'Archivo'], [24, 28, 'Archivo'], [20, 24, 'Archivo'],
    [15, 20, 'Archivo'], [13, 18, 'Archivo'], [13, 16, 'Archivo']];
  const WEB_CAPITALS = [[13, 16, 'Archivo']];
  const SCALE = RULES.type.scale.filter(function (t) { return t[0] !== 'hero'; })
    .map(function (t) { return [t[1], t[2], t[3]]; }).concat(WEB_LEVELS);
  // Code in a heading or a column head takes its heading's size (`fusionspace-mdbook.css`: `h1
  // code, h2 code, h3 code, thead th code { font-size: inherit; line-height: inherit; }`), and
  // so does code in a column head a stacked table repeats in each row (`hpr.css`, `.fs-head`).
  // Cascadia Mono there may stand at any of the web's levels, and only as its heading does.
  function codeAtItsHeading(el, family, size, line, reading) {
    if (family !== 'Cascadia Mono' || !el.closest('code')) return false;
    const head = el.closest('h1, h2, h3, thead th, .fs-stacked .fs-head');
    if (!head) return false;
    const hs = head.ownerDocument.defaultView.getComputedStyle(head);
    if (!samePx(parseFloat(hs.fontSize), size) || !samePx(parseFloat(hs.lineHeight), line)) {
      return false;
    }
    const k = factorOf(el, reading);
    return SCALE.some(function (t) {
      return samePx(t[0] * k, size) && samePx(t[1] * k, line) && t[2] === 'Archivo';
    });
  }
  // The tokens set in capitals: `label` and `heading` (a record's title block keeps them) and a
  // signal word.
  const CAPITALS = RULES.type.capitals.map(function (t) { return [t[1], t[2], t[3]]; })
    .concat(WEB_CAPITALS);
  // No text smaller than this on screen, in pixels (`foundations.md`, *Type*).
  const SMALLEST_PX = RULES.type.smallest_px;
  // The math face's family name (the system's `fonts.css`).
  const MATH_FACE = 'NewCM Math Subset';
  // The gutters, in pixels: 16 on a phone, 32 from 720 px (`foundations.md`, *Width*).
  const GUTTER_PX = RULES.width.gutter_px;
  const GUTTER_WIDE_PX = RULES.width.gutter_wide_px;
  const GUTTER_WIDE_FROM_PX = RULES.width.gutter_wide_from_px;

  // The reading scale (`foundations.md`, *Type*): on a page that declares one (`--fs-text`, which
  // the system's mdBook theme sets on `.content`), every size inside `.content` is the type
  // scale's size times the factor the window's width gives; the rest of the page, and a page
  // that declares none, keep the scale's own sizes. The factor comes from the width, not from
  // the page, so a page whose scale is off is read against the rule.
  function readingFactor(win, doc) {
    const content = doc.querySelector('.content');
    if (!content || !win.getComputedStyle(content).getPropertyValue('--fs-text').trim()) return 1;
    return FS.scaleAt(win.innerWidth);
  }
  // The factor for one element: the reading factor inside `.content`, 1 outside it.
  function factorOf(el, reading) {
    return el.closest('.content') ? reading : 1;
  }
  // Each kind of note's signal word, as its head says it (`fusionspace.css`, `.fs-note`; the
  // strip sets it in capitals), and the fill of the kinds whose strip is filled.
  const NOTE_WORDS = {
    trust: 'How far to trust it', note: 'Note', caution: 'Caution', warning: 'Warning',
  };
  const NOTE_FILLS = { caution: '#F5AF20', warning: '#AC001E' };
  // The kinds whose head is a signal word, which keeps its capitals in Archivo's wide cut: its
  // weight and width (`fonts.css`, `Archivo-WideSemiBold.woff2`).
  const SIGNAL_KINDS = ['caution', 'warning'];
  const SIGNAL_WEIGHT = 640;
  const SIGNAL_STRETCH = '118%';

  // Whether two lengths in pixels are the same, to sub-pixel rounding.
  function samePx(a, b) { return Math.abs(a - b) < 0.05; }

  // The page's frame (#384): its type, its prose, its column and its gutters, read once at each width in
  // the theme the page loads in.
  function probeFrame(win, doc) {
    const reading = readingFactor(win, doc);
    const found = {
      type: [], type_count: 0, narrow: [], narrow_count: 0, math: [], math_count: 0,
      column: [], column_count: 0,
      gutter: [], gutter_count: 0,
      squeezed: [], squeezed_count: 0, scrolls: [], scrolls_count: 0, note: [], note_count: 0,
      icon: [], icon_count: 0,
      header: [], header_count: 0, title_block: [], title_block_count: 0,
      arrows: [], arrows_count: 0,
      part: [], part_count: 0, theme_switch: [], theme_switch_count: 0,
    };
    const width = win.innerWidth;
    const note = function (kind, sel, property, value) {
      found[kind + '_count']++;
      if (found[kind].length < EXAMPLES) {
        found[kind].push({ selector: sel, property: property, value: value, theme: width + ' px' });
      }
    };

    // Type: every element that shows text, drawn now or hidden until asked for, with its
    // `::before` and `::after` when they show text, and every field.
    const els = doc.body ? [doc.body].concat(Array.from(doc.body.querySelectorAll('*'))) : [];
    for (const el of els) {
      const tag = el.tagName.toLowerCase();
      if (tag === 'script' || tag === 'style' || tag === 'noscript' || tag === 'template') continue;
      if (el instanceof win.SVGElement) continue;
      // A field that shows text: a text box, a list to choose from. A checkbox shows none.
      const field = tag === 'textarea' || tag === 'select' || (tag === 'input'
        && ['text', 'search', 'email', 'url', 'tel', 'number', 'password'].indexOf(el.type) >= 0);
      const ownText = Array.from(el.childNodes).some(function (n) {
        return n.nodeType === 3 && /\S/.test(n.data);
      });
      for (const pseudo of [null, '::before', '::after']) {
        const s = win.getComputedStyle(el, pseudo);
        if (pseudo) {
          const m = /^"([\s\S]*)"$/.exec(s.content);
          if (!m || !/\S/.test(m[1])) continue;
        } else if (!ownText && !field) {
          continue;
        }
        // Text for screen readers only, in a box of 2 px or less.
        if (parseFloat(s.width) <= HIDDEN_BOX_PX && parseFloat(s.height) <= HIDDEN_BOX_PX) continue;
        const sel = selector(el) + (pseudo || '');
        const family = s.fontFamily.split(',')[0].trim().replace(/^["']|["']$/g, '');
        const size = parseFloat(s.fontSize);
        const line = s.lineHeight === 'normal' ? NaN : parseFloat(s.lineHeight);
        const shown = size + 'px/' + s.lineHeight + ' ' + family;
        // Math is in the math face (`foundations.md`, *Type*), sized as TeX sizes it: 1.1 em of
        // the text around it, its scripts smaller, never under 12 px.
        const inMath = el.closest('math');
        if (inMath) {
          if (family !== MATH_FACE) note('type', sel, 'font-family', s.fontFamily);
        } else if (family !== 'Archivo' && family !== 'Cascadia Mono') {
          note('type', sel, 'font-family', s.fontFamily);
        } else {
          // The family's metric-matched fallback second (the system's `fonts.css`), so text
          // drawn before the face arrives takes the same room (#383).
          const second = (s.fontFamily.split(',')[1] || '').trim().replace(/^["']|["']$/g, '');
          if (second !== family + ' Fallback') note('type', sel, 'font-family', s.fontFamily);
        }
        // A superscript or subscript sits outside the line's scale, but never below 12 px.
        if (inMath || el.closest('sup, sub')) {
          if (size < SMALLEST_PX - 0.05) note('type', sel, 'font-size', shown);
        } else if (!SCALE.some(function (t) {
          const k = factorOf(el, reading);
          return samePx(t[0] * k, size) && samePx(t[1] * k, line) && t[2] === family;
        }) && !codeAtItsHeading(el, family, size, line, reading)) {
          note('type', sel, 'font', shown);
        }
        const weight = Number(s.fontWeight);
        if (weight < 400) note('type', sel, 'font-weight', s.fontWeight);
        if (s.textTransform === 'uppercase' && !CAPITALS.some(function (t) {
          const k = factorOf(el, reading);
          return samePx(t[0] * k, size) && samePx(t[1] * k, line) && t[2] === family;
        })) {
          note('type', sel, 'text-transform', 'uppercase at ' + shown);
        }
        if (family === 'Archivo' && s.fontVariantNumeric.split(' ').indexOf('tabular-nums') < 0) {
          note('type', sel, 'font-variant-numeric', s.fontVariantNumeric);
        }
        // Navigation in Archivo 15/20 (`web.md`, *Page anatomy*, and `foundations.md`, *Type*,
        // the web's level table; ADR-343), code in it in Cascadia Mono 14/20, the current page
        // underlined 2 px.
        if (el.closest('.sidebar, ol.chapter')) {
          const code = !!el.closest('code');
          if (code ? family !== 'Cascadia Mono' || !samePx(size, 14) || !samePx(line, 20)
            : family !== 'Archivo' || !samePx(size, 15) || !samePx(line, 20)) {
            note('type', sel, 'navigation font', shown);
          }
          if (!pseudo && tag === 'a' && el.classList.contains('active')
            && (s.textDecorationLine.indexOf('underline') < 0
              || s.textDecorationThickness !== '2px')) {
            note('type', sel, 'current page', s.textDecorationLine + ' '
              + s.textDecorationThickness);
          }
        }
      }
    }

    // Prose (`foundations.md`, *Type*): it takes its column's whole width. The system's own
    // check (`fusionspace-check.js`) finds each paragraph, list item, quote or caption in `main`,
    // or a box around one, held narrower than the box that holds it, by a max-width, a width or
    // margins set to auto; one laid out by its parent (a grid's or a flex box's item, a table's
    // part), a float or a box out of the flow is sized on purpose and skipped.
    const main = doc.querySelector('main');
    if (main) {
      // An apostrophe drawn as an opening quote straight after inline code, emphasis, a link,
      // a footnote's mark or a formula (#932): smart punctuation curls `'` by the characters
      // around it in the source, and a span's closing delimiter let it pair with a later `'`, so
      // "`hpr`'s" showed as "hpr ‘s". Before a letter or digit there it is an apostrophe.
      for (const el of main.querySelectorAll('code, em, strong, del, a, sup, sub, kbd, math')) {
        if (el.closest('pre')) continue;
        let next = el.nextSibling;
        while (next && next.nodeType === 8) next = next.nextSibling;
        if (next && next.nodeType === 3 && /^‘[\p{L}\p{N}]/u.test(next.data)) {
          note('type', selector(el), 'an opening quote after it',
            snippet(el.textContent.slice(-20) + next.data.slice(0, 10)));
        }
      }
      const round = function (v) { return Math.round(v * 10) / 10; };
      for (const n of FS.narrow(win, main)) {
        note('narrow', selector(n.block), 'prose held to ' + round(n.width) + ' px',
          'in a box of ' + round(n.room) + ' px');
      }
      // A formula wider than its box (the system's `equations`): MathML doesn't break a line.
      for (const m of FS.equations(win, main)) {
        note('math', selector(m.math), 'a formula ' + round(m.width) + ' px wide',
          'in a box of ' + round(m.room) + ' px');
      }
      // What the system's counter reads of the prose, for the run's summary, not a rule: the
      // median line (null under 20 lines) and the longest, in characters.
      const stats = FS.lineStats(win, main);
      found.prose = { median: stats.median, longest: stats.longest };

      // A code block or table that scrolls sideways inside a box held narrower: it keeps the
      // column's width (ADR-223), so nothing around it in `main` may cap it.
      for (const box of main.querySelectorAll('pre, .table-wrapper, table')) {
        if (box.scrollWidth <= box.clientWidth + SLACK_PX) continue;
        for (let e = box.parentElement; e && e !== main; e = e.parentElement) {
          const cap = win.getComputedStyle(e).maxWidth;
          if (cap !== 'none') {
            note('squeezed', selector(box), 'a cap of ' + cap + ' from', selector(e));
            break;
          }
        }
      }
      // A table wider than its box (#498): the nearest box around it in `main` that scrolls
      // sideways, whatever its class, is wider inside than out, and the table's last columns are
      // out of sight on a phone. `hpr.js` stacks such a table's rows; one still wider fails. A
      // table's own box always grows to hold its cells, so it is the box around it that tells.
      const scrollers = new Set();
      for (const table of main.querySelectorAll('table')) {
        for (let e = table.parentElement; e && e !== main; e = e.parentElement) {
          const x = win.getComputedStyle(e).overflowX;
          if (x === 'auto' || x === 'scroll') { scrollers.add(e); break; }
        }
      }
      for (const box of scrollers) {
        if (box.scrollWidth <= box.clientWidth + SLACK_PX) continue;
        note('scrolls', selector(box), (box.scrollWidth - box.clientWidth) + ' px wider inside',
          'than its ' + box.clientWidth + ' px');
      }
      // A code block that scrolls sideways (ADR-345): `hpr.css` wraps its lines at every width,
      // as the product system lets only data tables and charts scroll sideways at 320 px
      // (`web.md`, *Accessibility*), and a line's end out of the box's sight is cut off. The
      // block or the `code` in it, whichever scrolls.
      for (const pre of main.querySelectorAll('pre')) {
        const boxes = [pre].concat(Array.from(pre.children).filter(function (c) {
          return c.tagName === 'CODE';
        }));
        for (const box of boxes) {
          if (box.scrollWidth <= box.clientWidth + SLACK_PX) continue;
          note('scrolls', selector(box), (box.scrollWidth - box.clientWidth)
            + ' px wider inside', 'than its ' + box.clientWidth + ' px, a code block');
          break;
        }
      }

      // Notes (#384; `web.md`, *Components*): no quote block in `main`, and each note the
      // system's: a head, then a body, nothing else; its kind's signal word in the head, a note's
      // heading at the tool level (ADR-343; `foundations.md`, *Type*, the web's level table:
      // Archivo 13/16, semibold), in sentence case but for a caution's and a warning's, which
      // keep the safety label's capitals in the wide cut (640, 118% wide), drawn as a strip across the
      // top of the note, set apart from the message by a rule or a fill, inside the note's
      // border on every side. A caution's strip is filled in the caution fill and a warning's
      // in the danger fill, the warning bordered 2 px (`fusionspace.css`, `.fs-note`).
      for (const quote of main.querySelectorAll('blockquote')) {
        note('note', selector(quote), 'a quote block, not a note', snippet(quote.textContent));
      }
      for (const box of main.querySelectorAll('.fs-note')) {
        const sel = selector(box);
        const head = box.firstElementChild;
        const body = head && head.nextElementSibling;
        if (!head || !head.classList.contains('fs-note-head') || !body
          || !body.classList.contains('fs-note-body') || body.nextElementSibling) {
          note('note', sel, 'parts', 'not a head, then a body');
          continue;
        }
        const kind = box.getAttribute('data-kind');
        const word = head.textContent.replace(/\s+/g, ' ').trim();
        if (!Object.prototype.hasOwnProperty.call(NOTE_WORDS, kind) || NOTE_WORDS[kind] !== word) {
          note('note', sel, 'signal word', (kind || 'no kind') + ': ' + snippet(word));
        }
        const hs = win.getComputedStyle(head);
        const bs = win.getComputedStyle(box);
        const family = hs.fontFamily.split(',')[0].trim().replace(/^["']|["']$/g, '');
        const k = factorOf(head, reading);
        const signal = SIGNAL_KINDS.indexOf(kind) >= 0;
        if (family !== 'Archivo' || !samePx(parseFloat(hs.fontSize), 13 * k)
          || !samePx(parseFloat(hs.lineHeight), 16 * k)
          || Number(hs.fontWeight) !== (signal ? SIGNAL_WEIGHT : 600)
          || hs.textTransform !== (signal ? 'uppercase' : 'none')
          || hs.fontStretch !== (signal ? SIGNAL_STRETCH : '100%')) {
          note('note', sel + '>.fs-note-head', 'signal word type', hs.fontWeight + ' '
            + hs.fontStretch + ' ' + hs.fontSize + '/' + hs.lineHeight + ' ' + family + ', '
            + hs.textTransform);
        }
        const fill = hex(hs.backgroundColor);
        const filled = fill !== null && fill.alpha > 0;
        const ruled = parseFloat(hs.borderBottomWidth) >= 1 && hs.borderBottomStyle !== 'none'
          && hs.borderBottomStyle !== 'hidden';
        if (!filled && !ruled) note('note', sel + '>.fs-note-head', 'strip', 'no rule or fill');
        const want = NOTE_FILLS[kind];
        if (want && (!filled || fill.rgb !== want)) {
          note('note', sel + '>.fs-note-head', 'fill', (fill ? fill.rgb : 'none') + ' for '
            + kind);
        }
        const least = kind === 'warning' ? 2 : 1;
        for (const side of ['Top', 'Right', 'Bottom', 'Left']) {
          if (parseFloat(bs['border' + side + 'Width']) < least - 0.05
            || bs['border' + side + 'Style'] !== 'solid') {
            note('note', sel, 'border-' + side.toLowerCase(), bs['border' + side + 'Width']
              + ' ' + bs['border' + side + 'Style']);
          }
        }
        // The strip spans the note's top, inside its border, above the message.
        const b = box.getBoundingClientRect();
        const h = head.getBoundingClientRect();
        const m = body.getBoundingClientRect();
        const inner = {
          left: b.left + parseFloat(bs.borderLeftWidth),
          right: b.right - parseFloat(bs.borderRightWidth),
          top: b.top + parseFloat(bs.borderTopWidth),
        };
        if (h.height <= HIDDEN_BOX_PX || Math.abs(h.top - inner.top) > SLACK_PX
          || Math.abs(h.left - inner.left) > SLACK_PX
          || Math.abs(h.right - inner.right) > SLACK_PX || m.top < h.bottom - SLACK_PX) {
          note('note', sel + '>.fs-note-head', 'strip', 'not across the top, above the message');
        }
      }

      // The column (`foundations.md`, *Width*): `main` runs up to the system's widest content
      // and no further, at every width; wider, the lines run past the longest the system sets,
      // narrower, the prose is a strip in a wide window.
      const mainStyle = win.getComputedStyle(main);
      const most = parseFloat(mainStyle.maxWidth);
      if (!(Math.abs(most - CONTENT_MAX_PX) < 0.5)) {
        note('column', 'main', 'max-width', mainStyle.maxWidth + ', not ' + CONTENT_MAX_PX + 'px');
      }

      // Gutters: the space between the column and the edges of the pane that holds it, the
      // page's wrapper beside the sidebar. The column is centered in the pane: the gutter on each
      // side until the column reaches its widest, then the same on both sides, and the gutter
      // or more.
      const paneEl = doc.querySelector('.page-wrapper') || doc.body;
      const pane = paneEl.getBoundingClientRect();
      const paneRight = Math.min(pane.right, doc.documentElement.clientWidth);
      const col = main.getBoundingClientRect();
      const left = col.left - pane.left;
      const right = paneRight - col.right;
      const gutter = width >= GUTTER_WIDE_FROM_PX ? GUTTER_WIDE_PX : GUTTER_PX;
      const full = Number.isFinite(most) && col.width >= most - SLACK_PX;
      const off = function (side) {
        return side < gutter - SLACK_PX || (!full && side > gutter + SLACK_PX);
      };
      if (off(left) || off(right) || Math.abs(left - right) > SLACK_PX) {
        note('gutter', 'main', 'gutters', round(left) + ' px left and ' + round(right)
          + ' px right, against ' + gutter + ' px, or the same on both sides and more');
      }
    }

    // Icons (#383; `foundations.md`, *Icons*): each one in the page's chrome, the spans mdBook
    // draws its buttons, arrows and spinner in, is drawn square at one of the system's sizes.
    // One not drawn at this width, or until asked for (`display: none` on it or around it), has
    // no box and isn't read; one drawn at 0 px is read, and fails. An icon turning (a fold
    // toggle's chevron, as its heading opens when the page loads) is read where its turn ends,
    // as a reader sees it a moment later: a square turned partway has a wider box.
    for (const a of doc.getAnimations()) {
      if (Number.isFinite(a.effect.getComputedTiming().endTime)) a.finish();
    }
    for (const svg of Array.from(doc.querySelectorAll('.fa-svg svg'))) {
      if (svg.getClientRects().length === 0) continue;
      const r = svg.getBoundingClientRect();
      const ok = samePx(r.width, r.height)
        && ICON_SIZES.some(function (px) { return samePx(r.width, px); });
      if (!ok) {
        note('icon', selector(svg), 'size', Math.round(r.width * 10) / 10 + ' by '
          + Math.round(r.height * 10) / 10 + ' px');
      }
    }
    probeHeader(win, doc, note);
    probeTop(win, doc, note);
    probeNoScript(win, doc, note);
    probeFallbacks(win, doc, note);
    probeTitleBlock(win, doc, note);
    probeArrows(win, doc, note);
    probeParts(win, doc, note);
    probeSwitch(win, doc, note);
    return found;
  }

  // The menu button by keyboard (ADR-345): mdBook's is a label for its sidebar box, which no
  // key reaches, so on a phone the sidebar, its chapters and the theme switch were out of a
  // keyboard's reach. The button must be in the tab order, and Enter and Space on it must press
  // it once each, as a click does; what a press does to the sidebar the put-away probe reads.
  // The press is taken before it acts, so nothing changes. Read once a run, at the width that
  // follows links to headings. Returns what is wrong, as the header's examples.
  function probeMenuKey(win, doc) {
    const found = [];
    const toggle = doc.getElementById('mdbook-sidebar-toggle');
    if (!toggle || !drawn(win, toggle) || !doc.documentElement.classList.contains('js')) {
      return found;
    }
    const add = function (value) {
      found.push({ selector: selector(toggle), property: 'keyboard',
        theme: win.innerWidth + ' px', value: value });
    };
    if (toggle.tabIndex < 0) add('the menu button is not in the tab order');
    const before = doc.activeElement;
    for (const key of ['Enter', ' ']) {
      let pressed = 0;
      const take = function (event) {
        pressed++;
        event.preventDefault();
        event.stopImmediatePropagation();
      };
      toggle.addEventListener('click', take, true);
      try {
        // Not bubbling: mdBook's handlers on the document act on Enter too (a search result
        // marked as focused is followed), and the press is read where it lands.
        toggle.dispatchEvent(new win.KeyboardEvent('keydown',
          { key: key, bubbles: false, cancelable: true }));
      } finally {
        toggle.removeEventListener('click', take, true);
      }
      if (pressed !== 1) {
        add((key === ' ' ? 'Space' : key) + ' on the menu button pressed it ' + pressed
          + ' times, not once');
      }
    }
    if (doc.activeElement !== before) {
      if (before && before.focus) before.focus({ preventScroll: true });
      else if (doc.activeElement) doc.activeElement.blur();
    }
    return found;
  }

  // Whether `el` is drawn: it has a box, more than a screen reader's 2 px, not hidden.
  function drawn(win, el) {
    if (el.getClientRects().length === 0) return false;
    const r = el.getBoundingClientRect();
    return r.width > HIDDEN_BOX_PX && r.height > HIDDEN_BOX_PX
      && win.getComputedStyle(el).visibility !== 'hidden';
  }

  // The window's top as the page loads (`web.md`, *Page anatomy*, which puts the header under
  // the strip). Where the page fixes a strip along the window's top (the body's `::before`, as
  // the system's theme draws its 4 px gradient), no box may have its top rule under it while the
  // box shows below it, and no text may show cut by it. And in a box that scrolls up and down and
  // that the page left scrolled as it loaded, as mdBook leaves its sidebar's list with the
  // current chapter in its middle, no text may show cut by the box's top edge, where the reader
  // didn't put it. Text wholly out of sight, under the strip or above the edge, is not cut.
  // Wherever the sidebar is drawn, the current page's entry in it shows whole.
  function probeTop(win, doc, note) {
    const round = function (v) { return Math.round(v * 10) / 10; };
    const view = { x0: 0, x1: win.innerWidth, y0: 0, y1: win.innerHeight };
    const rect = function (r) { return { x0: r.left, x1: r.right, y0: r.top, y1: r.bottom }; };
    const empty = function (b) { return b.x1 - b.x0 <= SLACK_PX || b.y1 - b.y0 <= SLACK_PX; };
    // The part of `r` inside every box from `from` up that clips it, up to a fixed box, which
    // nothing outside it clips; and inside the window, unless `below` (a box below the window
    // shows as it loaded once the page is scrolled to it).
    const seen = function (from, r, below) {
      let box = below ? rect(r) : intersect(rect(r), view);
      for (let a = from; a && a !== doc.body && a !== doc.documentElement; a = a.parentElement) {
        const s = win.getComputedStyle(a);
        if (s.overflowX !== 'visible' || s.overflowY !== 'visible') {
          const b = a.getBoundingClientRect();
          const left = b.left + a.clientLeft, top = b.top + a.clientTop;
          box = intersect(box, { x0: left, x1: left + a.clientWidth, y0: top,
            y1: top + a.clientHeight });
        }
        if (s.position === 'fixed') break;
      }
      return box;
    };
    const visible = function (el) {
      const s = win.getComputedStyle(el);
      return s.visibility !== 'hidden' && s.opacity !== '0';
    };
    const before = win.getComputedStyle(doc.body, '::before');
    const strip = before.content !== 'none' && before.position === 'fixed'
      && parseFloat(before.top) === 0 ? parseFloat(before.height) || 0 : 0;
    // Each line of an element's own text whose top is out of sight while the rest shows: `scrolled`
    // names the edge of the scrolled box that hides it, for a line inside one.
    const cutLines = function (el, scrolled) {
      for (const n of Array.from(el.childNodes)) {
        if (n.nodeType !== 3 || !/\S/.test(n.data)) continue;
        const range = doc.createRange();
        range.selectNodeContents(n);
        for (const r of Array.from(range.getClientRects())) {
          if (r.width === 0 || r.height === 0) continue;
          const shown = seen(el, r, scrolled !== null);
          const under = shown.y0 < strip;
          if (under) shown.y0 = strip;
          if (empty(shown) || shown.y0 <= r.top + SLACK_PX) continue;
          const by = under ? 'the ' + strip + ' px strip along the window\'s top'
            : scrolled === null ? null : 'the top of the box it scrolls in, at '
              + round(scrolled) + ' px, as the page loads';
          if (by) note('header', selector(el), 'text', '"' + snippet(n.data) + '" cut by ' + by);
        }
      }
    };
    const all = Array.from(doc.body.querySelectorAll('*'));
    if (strip > 0) {
      for (const el of all) {
        const r = el.getBoundingClientRect();
        if (r.top >= strip || r.bottom <= 0 || r.width === 0 || !visible(el)) continue;
        const s = win.getComputedStyle(el);
        const rule = parseFloat(s.borderTopWidth);
        const box = seen(el.parentElement, r);
        if (rule > 0 && s.borderTopStyle !== 'none' && s.borderTopStyle !== 'hidden'
          && !/^(transparent|rgba\(.*,\s*0\))$/.test(s.borderTopColor)
          && box.y0 < strip && box.y1 > strip + rule && !empty(box)) {
          note('header', selector(el), 'top rule', 'at ' + round(r.top) + ' px, under the '
            + strip + ' px strip along the window\'s top');
        }
        cutLines(el, null);
      }
    }
    for (const box of all) {
      if (box.scrollTop <= 0) continue;
      const y = win.getComputedStyle(box).overflowY;
      if (y !== 'auto' && y !== 'scroll') continue;
      const edge = box.getBoundingClientRect().top + box.clientTop;
      for (const el of [box].concat(Array.from(box.querySelectorAll('*')))) {
        // A line the strip cuts was noted with the strip's.
        if (!visible(el) || (strip > 0 && el.getBoundingClientRect().top < strip)) continue;
        cutLines(el, edge);
      }
    }
    // The current page's entry in the sidebar (#894): wherever the sidebar is drawn, the entry
    // mdBook's `toc.js` marks (`a.active`) shows whole as the page loads, inside every box that
    // clips it, clear of its list's faded edges (`fadeOf`) and below the strip, from its top to
    // its bottom; and inside the window, where the sidebar is fixed to it, as mdBook's is.
    const nav = doc.getElementById('mdbook-sidebar');
    const active = nav && drawn(win, nav) && nav.getBoundingClientRect().right > 0
      ? nav.querySelector('a.active') : null;
    if (active && active.getClientRects().length > 0) {
      let fixed = false;
      for (let a = active; a && a !== doc.body && !fixed; a = a.parentElement) {
        fixed = win.getComputedStyle(a).position === 'fixed';
      }
      const r = active.getBoundingClientRect();
      const shown = seen(active.parentElement, r, !fixed);
      shown.y0 = Math.max(shown.y0, strip);
      // Under a faded edge of the list's box (`hpr.css`) the entry is drawn only partly.
      const list = active.closest('.sidebar-scrollbox');
      const fade = list ? fadeOf(win, list) : null;
      if (fade) {
        const b = list.getBoundingClientRect();
        shown.y0 = Math.max(shown.y0, b.top + fade.top);
        shown.y1 = Math.min(shown.y1, b.bottom - fade.bottom);
      }
      if (shown.y1 - shown.y0 <= SLACK_PX || shown.y0 > r.top + SLACK_PX
        || shown.y1 < r.bottom - SLACK_PX) {
        note('header', selector(active), 'current entry', '"' + snippet(active.textContent)
          + '" at ' + round(r.top) + ' to ' + round(r.bottom) + ' px, '
          + (shown.y1 - shown.y0 <= SLACK_PX ? 'out of sight'
            : 'shown only from ' + round(shown.y0) + ' to ' + round(shown.y1) + ' px')
          + ' in the sidebar as the page loads');
      }
    }
  }

  // The header (#384; `web.md`, *Page anatomy*). Each lockup (`.fs-lockup`, which `xtask site`
  // draws in the menu bar; the file check makes sure it is there) must be 24 px tall, every path
  // filled in the ink role of the page's theme (the body's text color, Void or Paper), wholly
  // drawn inside every box around it that clips and inside the window, and kept a quarter of
  // its height from the window's sides and from every icon and text drawn in its header. The menu
  // button (`#mdbook-sidebar-toggle`) is drawn at every width, as it puts the sidebar away and
  // brings it back (`web.md`, *Site patterns*, Docs; `probePutAway` presses it). The sidebar
  // (`#mdbook-sidebar`) is drawn from 720 px on a first visit, and wherever it is drawn a screen
  // reader and the keyboard reach it (not `aria-hidden`, each link in the tab order); wherever it
  // is put away (no box, hidden, or wholly off the left edge) neither does.
  function probeHeader(win, doc, note) {
    const width = win.innerWidth;
    const right = doc.documentElement.clientWidth;
    const ink = win.getComputedStyle(doc.body).color;
    const round = function (v) { return Math.round(v * 10) / 10; };
    for (const svg of Array.from(doc.querySelectorAll('.fs-lockup'))) {
      const sel = selector(svg);
      if (!drawn(win, svg)) {
        note('header', sel, 'display', 'not drawn');
        continue;
      }
      const r = svg.getBoundingClientRect();
      if (!samePx(r.height, LOCKUP_PX)) note('header', sel, 'height', round(r.height) + ' px');
      for (const path of Array.from(svg.querySelectorAll('path'))) {
        const fill = win.getComputedStyle(path).fill;
        if (fill !== ink || INKS.indexOf(fill) < 0) {
          note('header', sel, 'fill', fill + ', where the ink is ' + ink);
          break;
        }
      }
      let clip = { left: 0, top: -Infinity, right: right, bottom: Infinity };
      for (let a = svg.parentElement; a && a !== doc.documentElement; a = a.parentElement) {
        const s = win.getComputedStyle(a);
        if (s.overflowX === 'visible' && s.overflowY === 'visible') continue;
        const b = a.getBoundingClientRect();
        clip = {
          left: Math.max(clip.left, s.overflowX === 'visible' ? -Infinity : b.left),
          right: Math.min(clip.right, s.overflowX === 'visible' ? Infinity : b.right),
          top: Math.max(clip.top, s.overflowY === 'visible' ? -Infinity : b.top),
          bottom: Math.min(clip.bottom, s.overflowY === 'visible' ? Infinity : b.bottom),
        };
      }
      if (r.left < clip.left - SLACK_PX || r.right > clip.right + SLACK_PX
        || r.top < clip.top - SLACK_PX || r.bottom > clip.bottom + SLACK_PX) {
        note('header', sel, 'cut', 'drawn ' + round(r.left) + ' to ' + round(r.right)
          + ' px, shown ' + round(clip.left) + ' to ' + round(clip.right) + ' px');
      }
      const space = r.height * CLEAR_SPACE;
      if (r.left - space < -SLACK_PX || r.right + space > right + SLACK_PX) {
        note('header', sel, 'clear space', round(r.left) + ' px from the left and '
          + round(right - r.right) + ' px from the right, against ' + round(space) + ' px');
      }
      const header = svg.closest('header') || doc.body;
      for (const el of Array.from(header.querySelectorAll('*'))) {
        if (el === svg || svg.contains(el) || el.contains(svg)) continue;
        const own = el instanceof win.SVGSVGElement || Array.from(el.childNodes).some(function (n) {
          return n.nodeType === 3 && /\S/.test(n.data);
        });
        if (!own || !drawn(win, el)) continue;
        const b = el.getBoundingClientRect();
        if (b.left < r.right + space - SLACK_PX && b.right > r.left - space + SLACK_PX
          && b.top < r.bottom + space - SLACK_PX && b.bottom > r.top - space + SLACK_PX) {
          note('header', sel, 'clear space', selector(el) + ' within ' + round(space) + ' px');
        }
      }
    }
    const toggle = doc.getElementById('mdbook-sidebar-toggle');
    const sidebarEl = doc.getElementById('mdbook-sidebar');
    // A page with the site's header has the sidebar and its menu button too: neither rule
    // below may pass for want of them.
    if (doc.querySelector('header#mdbook-menu-bar') && (!toggle || !sidebarEl)) {
      note('header', 'header#mdbook-menu-bar', 'sidebar', (toggle ? '' : 'no menu button ')
        + (sidebarEl ? '' : 'no sidebar'));
    }
    if (toggle && !drawn(win, toggle)) {
      note('header', selector(toggle), 'display', 'no menu button');
    }
    const sidebar = doc.getElementById('mdbook-sidebar');
    if (sidebar) {
      const sel = selector(sidebar);
      const shown = drawn(win, sidebar) && sidebar.getBoundingClientRect().right > SLACK_PX;
      if (width >= SIDEBAR_OPEN_FROM_PX && !shown) {
        note('header', sel, 'display', 'put away from ' + SIDEBAR_OPEN_FROM_PX + ' px ('
          + sidebarWhy(win, doc) + ')');
      }
      const hidden = sidebar.getAttribute('aria-hidden') === 'true';
      const links = Array.from(sidebar.querySelectorAll('a[href]'));
      const reached = links.filter(function (a) { return a.tabIndex >= 0; }).length;
      if (shown && (hidden || reached < links.length)) {
        note('header', sel, 'aria-hidden', (hidden ? 'hidden from screen readers' : 'read')
          + ' and ' + reached + ' of ' + links.length + ' links in the tab order, drawn');
      } else if (!shown && (!hidden || reached > 0)) {
        note('header', sel, 'aria-hidden', (hidden ? 'hidden from screen readers' : 'read')
          + ' and ' + reached + ' of ' + links.length + ' links in the tab order, put away');
      }
      // A sidebar put away with a box the keyboard still focuses (`keyedBox`), as it loads.
      if (!shown) {
        const box = keyedBox(win, sidebar);
        if (box) note('header', selector(box), 'tabindex', KEYED_BOX);
      }
      // A list that scrolls in its own box is cut by the box's edge: the box must fade its
      // edges (`fadeOf`), and wherever it fades it must leave room after its last entry, at
      // least the bottom fade, for that entry to end whole above it, and scroll padding, at
      // least each fade, so an entry the keyboard focuses scrolls clear of it (`hpr.css`, the
      // sidebar's list).
      const box = sidebar.querySelector('.sidebar-scrollbox');
      if (shown && box) {
        const s = win.getComputedStyle(box);
        const fade = fadeOf(win, box);
        const scrolls = box.scrollHeight > box.clientHeight + SLACK_PX;
        if (scrolls && !fade) {
          note('header', selector(box), 'mask-image', 'no fade at its edges ('
            + snippet(s.getPropertyValue('mask-image') || 'none') + '), a list that scrolls');
        }
        const room = parseFloat(s.paddingBottom) || 0;
        if (fade && room < fade.bottom) {
          note('header', selector(box), 'padding-bottom', round(room)
            + ' px after its last entry, under a ' + fade.bottom + ' px fade');
        }
        const padTop = parseFloat(s.scrollPaddingTop) || 0;
        const padBottom = parseFloat(s.scrollPaddingBottom) || 0;
        if (fade && (padTop < fade.top || padBottom < fade.bottom)) {
          note('header', selector(box), 'scroll-padding', s.scrollPaddingTop + ' and '
            + s.scrollPaddingBottom + ', under fades of ' + fade.top + ' and ' + fade.bottom
            + ' px: an entry the keyboard focuses can stay under the fade');
        }
      }
    }
  }

  // Whether the sidebar `el` is drawn on the page: a box, not hidden, not wholly off the left.
  function sidebarShown(win, el) {
    return drawn(win, el) && el.getBoundingClientRect().right > SLACK_PX;
  }

  // Waits, from 720 px, for a sidebar put away when the page is first read to be shown, as the
  // page's scripts may still show it after its load (#695): its slides run to their end first,
  // as one may still be bringing it in, then it is read again each time they have run, for at
  // most `SIDEBAR_SETTLE_MS`. A sidebar still put away then is held put away by `probeHeader`,
  // which says what the page stored and chose. Returns at once below 720 px, with no sidebar,
  // or with scripts off.
  async function sidebarSettled(win, doc) {
    const sidebar = doc.getElementById('mdbook-sidebar');
    if (!sidebar || win.innerWidth < SIDEBAR_OPEN_FROM_PX
      || !doc.documentElement.classList.contains('js')) return;
    await settle(win, doc);
    const started = performance.now();
    while (!sidebarShown(win, sidebar) && performance.now() - started < SIDEBAR_SETTLE_MS) {
      await new Promise(function (resolve) { setTimeout(resolve, 50); });
      await settle(win, doc);
    }
  }

  // What the page held when its sidebar was read put away from 720 px (#695), for the note: its
  // box ticked or not, what mdBook's `mdbook-sidebar` key stored, what mdBook's first script
  // chose (its top-level `sidebar`), and what the width query answers now.
  function sidebarWhy(win, doc) {
    const box = doc.getElementById('mdbook-sidebar-toggle-anchor');
    let stored = 'unread';
    try {
      const value = win.localStorage.getItem('mdbook-sidebar');
      stored = value === null ? 'nothing' : '`' + value + '`';
    } catch (err) { /* storage blocked: unread */ }
    let chose = 'nothing';
    try {
      const value = new win.Function(
        'return typeof sidebar === "string" ? sidebar : null')();
      if (value !== null) chose = '`' + value + '`';
    } catch (err) { /* no such script: nothing */ }
    const waited = doc.documentElement.classList.contains('js')
      ? ', waited for up to ' + SIDEBAR_SETTLE_MS + ' ms' : ', scripts off, so not waited for';
    return 'its box ' + (box ? (box.checked ? 'ticked' : 'unticked') : 'missing')
      + ', stored ' + stored + ', mdBook chose ' + chose + ' as it loaded, the width query '
      + (win.matchMedia('(min-width: ' + SIDEBAR_OPEN_FROM_PX + 'px)').matches ? 'true' : 'false')
      + ' now' + waited;
  }

  // The sidebar with scripts off (#384): read as the page's markup leaves it before any script
  // runs (the root without its `js` class, mdBook's sidebar box unticked, the sidebar without
  // the `display` mdBook's script gives it), with transitions held, then put back. From 720 px
  // the sidebar is drawn and no menu button is; under 720 px the menu button is, as only it can
  // open the sidebar without a script. Read only on a page whose script marks the root `js`.
  function probeNoScript(win, doc, note) {
    const root = doc.documentElement;
    const box = doc.getElementById('mdbook-sidebar-toggle-anchor');
    const sidebar = doc.getElementById('mdbook-sidebar');
    const toggle = doc.getElementById('mdbook-sidebar-toggle');
    if (!box || !sidebar || !toggle || !root.classList.contains('js')) return;
    const width = win.innerWidth;
    const held = doc.createElement('style');
    held.textContent = '*, *::before, *::after { transition: none !important; }';
    const was = { checked: box.checked, display: sidebar.style.display };
    doc.head.appendChild(held);
    try {
      root.classList.remove('js');
      box.checked = false;
      sidebar.style.display = '';
      const shown = sidebarShown(win, sidebar);
      const button = drawn(win, toggle);
      if (width >= SIDEBAR_OPEN_FROM_PX && (!shown || button)) {
        note('header', selector(sidebar), 'scripts off', (shown ? 'drawn' : 'put away')
          + (button ? ', with a menu button' : '') + ' from ' + SIDEBAR_OPEN_FROM_PX + ' px');
      } else if (width < SIDEBAR_OPEN_FROM_PX && !button) {
        note('header', selector(toggle), 'scripts off', 'no menu button under '
          + SIDEBAR_OPEN_FROM_PX + ' px');
      }
    } finally {
      root.classList.add('js');
      box.checked = was.checked;
      sidebar.style.display = was.display;
      // Styles taken with transitions still held, so putting the page back starts no slide or
      // delayed hide on the sidebar for the readings after this one.
      void root.getBoundingClientRect();
      held.remove();
    }
  }

  // The search field, opened as its button opens it (`web.md`, *Page anatomy*): drawn in the
  // column, its edges on `main`'s, and ending `SEARCH_GAP_PX` or more above the first thing drawn
  // in `main`, at every width. mdBook's own draws it across the page's padding with nothing under
  // it, its focus ring over the page's intro. Returns what is wrong, as the header's examples.
  async function probeSearch(win, doc) {
    const found = [];
    const wrap = doc.getElementById('mdbook-search-wrapper');
    const bar = doc.getElementById('mdbook-searchbar');
    const main = doc.querySelector('main');
    const toggle = doc.getElementById('mdbook-search-toggle');
    const add = function (value) {
      found.push({ selector: selector(bar || toggle), property: 'search',
        theme: win.innerWidth + ' px', value: value });
    };
    if (!wrap || !bar || !main) {
      // A search button with no field to open: mdBook renamed its ids, or the page lost them.
      if (toggle && drawn(win, toggle)) add('the search button has no search field to open');
      return found;
    }
    const closed = wrap.classList.contains('hidden');
    wrap.classList.remove('hidden');
    try {
      await nextFrames(win);
      if (!drawn(win, bar)) {
        add('the search field is not drawn when opened');
        return found;
      }
      const b = bar.getBoundingClientRect();
      const m = main.getBoundingClientRect();
      const top = Array.from(main.children).filter(function (el) { return drawn(win, el); })
        .reduce(function (least, el) { return Math.min(least, el.getBoundingClientRect().top); },
          m.top);
      const gap = top - b.bottom;
      if (gap < SEARCH_GAP_PX - SLACK_PX) {
        add('the page starts ' + Math.round(gap) + ' px under the open search field, not '
          + SEARCH_GAP_PX);
      }
      if (Math.abs(b.left - m.left) > SLACK_PX || Math.abs(b.right - m.right) > SLACK_PX) {
        add('the open search field spans ' + Math.round(b.left) + ' to ' + Math.round(b.right)
          + ' px, the column ' + Math.round(m.left) + ' to ' + Math.round(m.right));
      }
    } finally {
      if (closed) wrap.classList.add('hidden');
      await nextFrames(win);
    }
    return found;
  }

  // A sidebar put away with a box the keyboard still focuses (ADR-345): Chrome makes a box that
  // scrolls and holds nothing focusable a tab stop of its own, so with the links out of the tab
  // order Tab stopped on the list's box, out of sight. mdBook hid a sidebar put away once its
  // slide ended, and with no slide (reduced motion set) it stayed drawn off the window's side;
  // the site's theme now hides it by `visibility` once its slide has run, and `probePutAway`
  // still reads it drawn off the side, with transitions held. A box with a `tabindex` of 0 or
  // more is one too. Returns the first such box, or null.
  const KEYED_BOX = 'a box the keyboard focuses in a sidebar put away';
  function keyedBox(win, sidebar) {
    const all = [sidebar].concat(Array.from(sidebar.querySelectorAll('*')));
    for (const el of all) {
      const s = win.getComputedStyle(el);
      const scrolls = (/^(auto|scroll)$/.test(s.overflowY)
          && el.scrollHeight > el.clientHeight + SLACK_PX)
        || (/^(auto|scroll)$/.test(s.overflowX) && el.scrollWidth > el.clientWidth + SLACK_PX);
      const set = el.hasAttribute('tabindex');
      const inside = Array.from(el.querySelectorAll(
        'a[href], button, input, select, textarea, [tabindex]')).some(function (c) {
        return c.tabIndex >= 0;
      });
      if ((set && el.tabIndex >= 0) || (scrolls && !set && !inside)) return el;
    }
    return null;
  }

  // The sidebar after a window under 720 px widens past it (#384): the frame is widened to
  // `SIDEBAR_WIDENED_PX` and, once the sidebar's slide has run, the sidebar must be drawn and
  // reached, and no menu button drawn. Returns what is wrong, as the header's examples.
  async function probeWidened(frame, win, doc) {
    const found = [];
    const sidebar = doc.getElementById('mdbook-sidebar');
    const toggle = doc.getElementById('mdbook-sidebar-toggle');
    if (!sidebar || !toggle || win.innerWidth >= SIDEBAR_OPEN_FROM_PX) return found;
    const from = win.innerWidth;
    frame.style.width = SIDEBAR_WIDENED_PX + 'px';
    await new Promise(function (resolve) { setTimeout(resolve, SIDEBAR_SLIDE_WAIT_MS); });
    // Read where the slide ends: a sidebar put away stays laid out, so widening slides it in,
    // and a busy frame may not yet have told the page its new width or drawn the slide's end.
    await sidebarSettled(win, doc);
    const what = 'widened from ' + from + ' to ' + SIDEBAR_WIDENED_PX + ' px';
    const hidden = sidebar.getAttribute('aria-hidden') === 'true';
    const links = Array.from(sidebar.querySelectorAll('a[href]'));
    const reached = links.filter(function (a) { return a.tabIndex >= 0; }).length;
    if (!sidebarShown(win, sidebar) || hidden || reached < links.length) {
      found.push({ selector: selector(sidebar), property: 'widened', theme: from + ' px',
        value: (sidebarShown(win, sidebar) ? 'drawn' : 'put away') + (hidden ? ', hidden' : '')
          + ', ' + reached + ' of ' + links.length + ' links in the tab order, ' + what });
    }
    if (!drawn(win, toggle)) {
      found.push({ selector: selector(toggle), property: 'widened', theme: from + ' px',
        value: 'no menu button, ' + what });
    }
    return found;
  }

  // The sidebar put away and brought back (`web.md`, *Site patterns*, Docs), read once a run, at
  // the width that reads print (widened past 720 px when it is narrower, by `probeWidened`), on a
  // page with mdBook's sidebar and its drag handle
  // (`#mdbook-sidebar-resize-handle`). The menu button must put the sidebar away (no box, hidden
  // or wholly off the left; hidden from screen readers; no link in the tab order) and leave
  // itself drawn to bring it back, and the pane beside it must then start at the window's left,
  // so the column re-centers in the whole window; pressed again, it must bring the sidebar back,
  // drawn and reached. Dragging the handle to the window's side must put the sidebar away too.
  // mdBook stores the reader's choice; nothing is stored here, so pages loaded beside this one
  // still read a first visit. Transitions are held while it runs: it reads where the sidebar and
  // the page end up, which a slide still running on a long page would hide. Returns what is
  // wrong, as the header's examples.
  async function probePutAway(win, doc) {
    const found = [];
    const sidebar = doc.getElementById('mdbook-sidebar');
    const toggle = doc.getElementById('mdbook-sidebar-toggle');
    const handle = doc.getElementById('mdbook-sidebar-resize-handle');
    if (!sidebar || !toggle || !handle || win.innerWidth < SIDEBAR_OPEN_FROM_PX
      || !doc.documentElement.classList.contains('js')) return found;
    const add = function (sel, value) {
      found.push({ selector: sel, property: 'put away', theme: win.innerWidth + ' px',
        value: value });
    };
    const settle = async function () {
      await new Promise(function (resolve) { setTimeout(resolve, SIDEBAR_SLIDE_WAIT_MS); });
      await nextFrames(win);
    };
    const state = function () {
      const links = Array.from(sidebar.querySelectorAll('a[href]'));
      const shown = sidebarShown(win, sidebar);
      const hidden = sidebar.getAttribute('aria-hidden') === 'true';
      const reached = links.filter(function (a) { return a.tabIndex >= 0; }).length;
      return {
        away: !shown && hidden && reached === 0,
        back: shown && !hidden && reached === links.length,
        said: (shown ? 'drawn' : 'put away') + (hidden ? ', hidden' : ', read') + ', '
          + reached + ' of ' + links.length + ' links in the tab order',
      };
    };
    const storage = win.Storage && win.Storage.prototype;
    const store = storage && storage.setItem;
    if (storage) storage.setItem = function () {};
    const held = doc.createElement('style');
    held.textContent = '*, *::before, *::after { transition: none !important; }';
    doc.head.appendChild(held);
    try {
      toggle.click();
      await settle();
      let now = state();
      if (!now.away) add(selector(sidebar), 'the menu button left it ' + now.said);
      const box = keyedBox(win, sidebar);
      if (box) add(selector(box), KEYED_BOX + ', by the menu button with no slide');
      if (!drawn(win, toggle)) add(selector(toggle), 'no menu button to bring the sidebar back');
      const paneEl = doc.querySelector('.page-wrapper');
      const left = paneEl ? paneEl.getBoundingClientRect().left : 0;
      if (left > SLACK_PX) {
        add(selector(paneEl), 'the page starts ' + Math.round(left) + ' px from the window\'s '
          + 'left with the sidebar put away');
      }
      toggle.click();
      await settle();
      now = state();
      if (!now.back) add(selector(sidebar), 'the menu button, pressed again, left it ' + now.said);
      const at = sidebar.getBoundingClientRect().right;
      const mouse = function (type, x, target) {
        target.dispatchEvent(new win.MouseEvent(type, { bubbles: true, clientX: x, clientY: 200 }));
      };
      mouse('mousedown', at, handle);
      mouse('mousemove', Math.round(at / 2), win);
      mouse('mousemove', 2, win);
      mouse('mouseup', 2, win);
      await settle();
      now = state();
      if (!now.away) add(selector(handle), 'dragged to the window\'s side, it left the sidebar ' + now.said);
      if (!now.back) {
        toggle.click();
        await settle();
      }
    } finally {
      if (storage) storage.setItem = store;
      held.remove();
    }
    return found;
  }

  // The page arrows (`web.md`, *Page anatomy*): each link in the arrows under the page
  // (`.nav-wrapper a`) drawn under the text and inside the column, the previous at `main`'s left
  // edge and the next at its right, at least `ARROW_MIN_PX` tall, its page named in text drawn
  // inside it (`frame.rs` writes the names), not an arrow alone.
  function probeArrows(win, doc, note) {
    const main = doc.querySelector('main');
    if (!main || !drawn(win, main)) return;
    const m = main.getBoundingClientRect();
    for (const link of Array.from(doc.querySelectorAll('.nav-wrapper a'))) {
      if (!drawn(win, link)) continue;
      const sel = selector(link);
      const r = link.getBoundingClientRect();
      const round = function (v) { return Math.round(v); };
      const next = /\bnext\b/.test(link.getAttribute('rel') || '');
      const edge = next ? Math.abs(r.right - m.right) : Math.abs(r.left - m.left);
      if (r.left < m.left - SLACK_PX || r.right > m.right + SLACK_PX || edge > SLACK_PX
        || r.top < m.bottom - SLACK_PX) {
        note('arrows', sel, 'position', round(r.left) + ' to ' + round(r.right) + ' px at '
          + round(r.top) + ' px, the column ' + round(m.left) + ' to ' + round(m.right)
          + ' px ending at ' + round(m.bottom) + ' px');
      }
      if (r.height < ARROW_MIN_PX - SLACK_PX) {
        note('arrows', sel, 'height', round(r.height) + ' px');
      }
      const words = Array.from(link.querySelectorAll('*')).concat([link]).some(function (el) {
        return drawn(win, el) && Array.from(el.childNodes).some(function (n) {
          return n.nodeType === 3 && /\S/.test(n.data);
        });
      });
      if (!words) note('arrows', sel, 'name', 'an arrow alone, no page named');
    }
  }

  // Cascadia Mono's fallback face draws at the face's own widths, at both weights the pages set it
  // in (#468; `theme/hpr.css`). A page is drawn in the fallback until the face arrives; a
  // fallback this system can't find, or one at other widths, can rewrap the titles, the status
  // chip and inline code when it does, which moved a long page's top by 32 px on a slow load.
  // A monospace face's letters share one advance, so a matched fallback's line is as long as the
  // face's to well within FALLBACK_SHARE. Unscaled, the seven fonts theme/hpr.css scales are 2.4% to
  // 2.75% wider; Menlo at Courier New's scale is 0.3% wider, still caught (0.016% between Courier
  // New's and Noto Sans Mono's scales is not, under a pixel on a 3,000 px line). The line is set at
  // 1000 px, so a browser that rounds each letter's advance to a whole pixel, as Chrome may on
  // Linux, moves it by at most 0.09%, and the 0.3% is caught there too.
  // A page that declares no Cascadia Mono face, as most of the check's own canary pages, draws in
  // the system's fonts and has no fallback to hold.
  const FALLBACK_SHARE = 0.001;
  function probeFallbacks(win, doc, note) {
    const declared = Array.from(doc.fonts).some(function (f) {
      return f.family.replace(/^["']|["']$/g, '') === 'Cascadia Mono';
    });
    if (!declared) return;
    const sample = 'FS-ACHERNAR SW TOOL 001 0123456789 MWil.,:;()';
    for (const weight of [400, 600]) {
      const widths = ['Cascadia Mono', 'Cascadia Mono Fallback'].map(function (family) {
        const span = doc.createElement('span');
        span.textContent = sample;
        span.style.cssText = 'position: absolute; left: 0; top: 0; visibility: hidden; '
          + 'white-space: pre; letter-spacing: 0; font: ' + weight + " 1000px '" + family
          + "', serif";
        doc.body.appendChild(span);
        const width = span.getBoundingClientRect().width;
        span.remove();
        return width;
      });
      if (Math.abs(widths[1] - widths[0]) > widths[0] * FALLBACK_SHARE) {
        note('type', "'Cascadia Mono Fallback' " + weight, 'width', Math.round(widths[1] * 10) / 10
          + ' px against Cascadia Mono ' + Math.round(widths[0] * 10) / 10 + ' px');
      }
    }
  }

  // What stands below `block`'s top on the page: the first element with text, a picture or a
  // field of its own drawn there, outside `block` and outside any box fixed to the window (the
  // sidebar, the wide page arrows); or null.
  function belowTop(win, doc, block) {
    const top = block.getBoundingClientRect().top;
    for (const el of Array.from(doc.body.querySelectorAll('*'))) {
      // The box first: on a long page nearly everything ends above the block.
      const b = el.getBoundingClientRect();
      if (b.bottom <= top + SLACK_PX || block.contains(el) || el.contains(block)) continue;
      const tag = el.tagName.toLowerCase();
      if (tag === 'script' || tag === 'style' || tag === 'template' || tag === 'noscript') continue;
      const own = el instanceof win.SVGSVGElement || tag === 'img' || tag === 'input'
        || Array.from(el.childNodes).some(function (n) {
          return n.nodeType === 3 && /\S/.test(n.data);
        });
      if (!own || !drawn(win, el)) continue;
      let fixed = false;
      for (let a = el; a && a !== doc.body; a = a.parentElement) {
        if (win.getComputedStyle(a).position === 'fixed') { fixed = true; break; }
      }
      if (fixed) continue;
      return { el: el, bottom: b.bottom, top: top };
    }
    return null;
  }

  // Whether `block`'s left and right edges are off the column's (`main`'s), noted as `kind`.
  function offColumn(win, doc, block, note, kind) {
    const main = doc.querySelector('main');
    if (!main || !drawn(win, main)) return;
    const b = block.getBoundingClientRect();
    const m = main.getBoundingClientRect();
    if (Math.abs(b.left - m.left) > SLACK_PX || Math.abs(b.right - m.right) > SLACK_PX) {
      note(kind, selector(block), 'edges', Math.round(b.left) + ' to ' + Math.round(b.right)
        + ' px, the column ' + Math.round(m.left) + ' to ' + Math.round(m.right) + ' px');
    }
  }

  // The footer and the title block (#384, ADR-343; `web.md`, *Page anatomy*; `fusionspace.css`,
  // `.fs-foot` and `.fs-titleblock`). The file check makes sure every page ends with one: the
  // print page, a record, with the title block, and every other page, a tool's, with the
  // one-line footer. A title block (`footer.fs-titleblock`) must be drawn inside a 2 px solid
  // border in the ink role on every side, its fields' names and entries in Cascadia Mono. A
  // footer (`footer.fs-foot`) must be drawn under a 1 px solid rule, the mark at the brand's
  // least, [`MARK_PX`] tall, beside "FusionSpace HPR" in the ink role, and its status chip as
  // [`probeChip`] reads it. Either one's left and right edges are on the column's (`main`'s), so
  // it is centered as the column is, and nothing may be drawn below its top: no text, picture or
  // field outside it, other than in a box fixed to the window (the sidebar, the wide page
  // arrows).
  function probeTitleBlock(win, doc, note) {
    const ink = win.getComputedStyle(doc.body).color;
    const blocks = Array.from(doc.querySelectorAll('footer.fs-titleblock, footer.fs-foot'));
    for (const block of blocks) {
      const sel = selector(block);
      if (!drawn(win, block)) {
        note('title_block', sel, 'display', 'not drawn');
        continue;
      }
      const s = win.getComputedStyle(block);
      if (block.classList.contains('fs-titleblock')) {
        for (const side of ['Top', 'Right', 'Bottom', 'Left']) {
          const w = parseFloat(s['border' + side + 'Width']);
          const style = s['border' + side + 'Style'];
          const color = s['border' + side + 'Color'];
          if (!samePx(w, TITLE_BLOCK_BORDER_PX) || style !== 'solid' || color !== ink) {
            note('title_block', sel, 'border-' + side.toLowerCase(), w + 'px ' + style + ' '
              + color + ', where the ink is ' + ink);
          }
        }
        for (const cell of Array.from(block.querySelectorAll('.k, .v'))) {
          const family = familyOf(win, cell);
          if (family !== 'Cascadia Mono') {
            note('title_block', selector(cell), 'font-family', family);
            break;
          }
        }
      } else {
        const w = parseFloat(s.borderTopWidth);
        if (!samePx(w, FOOT_RULE_PX) || s.borderTopStyle !== 'solid') {
          note('title_block', sel, 'border-top', w + 'px ' + s.borderTopStyle
            + ', not a 1 px rule');
        }
        const name = block.querySelector(':scope > .fs-foot-name');
        const mark = name && name.querySelector(':scope > svg');
        const mr = mark && mark.getBoundingClientRect();
        if (!name || !drawn(win, name) || !mr || !samePx(mr.height, MARK_PX)) {
          note('title_block', sel + '>.fs-foot-name', 'mark', mr
            ? Math.round(mr.height * 10) / 10 + ' px tall, not ' + MARK_PX : 'no mark drawn');
        } else if (win.getComputedStyle(name).color !== ink
          || name.textContent.trim() !== FOOT_NAME) {
          note('title_block', sel + '>.fs-foot-name', 'name', '"' + name.textContent.trim()
            + '" in ' + win.getComputedStyle(name).color + ', where the ink is ' + ink);
        }
        const chips = block.querySelectorAll(':scope > .fs-status');
        if (chips.length !== 1) {
          note('title_block', sel, 'status chip', chips.length + ' chips, not one');
        }
      }
      offColumn(win, doc, block, note, 'title_block');
      const below = belowTop(win, doc, block);
      if (below) {
        note('title_block', selector(below.el), 'position', 'drawn to '
          + Math.round(below.bottom) + ' px, below the footer\'s top at '
          + Math.round(below.top) + ' px');
      }
    }
    for (const chip of Array.from(doc.querySelectorAll('footer.fs-foot > .fs-status'))) {
      probeChip(win, doc, chip, note);
    }
  }

  // A status chip (`fusionspace.css`, `.fs-status`; ADR-343): a status chip at the tool level,
  // Archivo [`CHIP_PX`]/[`CHIP_LINE_PX`] at [`CHIP_WEIGHT`] in sentence case (`foundations.md`,
  // *Type*, the web's level table), at least [`CHIP_MIN_PX`] tall, its icon drawn
  // [`CHIP_ICON_PX`] square, in its state's colors: Released (`ok`) in the ok fill with its text,
  // the same in every theme (`foundations.md`, *Color*), In preparation (`info`) outlined 1 px in
  // the action color on no fill.
  function probeChip(win, doc, chip, note) {
    const theme = themeOf(win, doc);
    const reading = readingFactor(win, doc);
    const sel = selector(chip);
    if (!drawn(win, chip)) {
      note('title_block', sel, 'display', 'a status chip not drawn');
      return;
    }
    const s = win.getComputedStyle(chip);
    const k = factorOf(chip, reading);
    if (familyOf(win, chip) !== 'Archivo' || !samePx(parseFloat(s.fontSize), CHIP_PX * k)
      || !samePx(parseFloat(s.lineHeight), CHIP_LINE_PX * k)
      || Number(s.fontWeight) !== CHIP_WEIGHT || s.textTransform !== 'none') {
      note('title_block', sel, 'font', s.fontSize + '/' + s.lineHeight + ' '
        + familyOf(win, chip) + ' ' + s.fontWeight + ' ' + s.textTransform);
    }
    const r = chip.getBoundingClientRect();
    if (r.height < CHIP_MIN_PX - SLACK_PX) {
      note('title_block', sel, 'height', Math.round(r.height * 10) / 10 + ' px');
    }
    const icon = chip.querySelector(':scope > svg');
    const ir = icon && icon.getBoundingClientRect();
    if (!ir || !samePx(ir.width, CHIP_ICON_PX) || !samePx(ir.height, CHIP_ICON_PX)) {
      note('title_block', sel + '>svg', 'size', ir ? Math.round(ir.width * 10) / 10 + ' by '
        + Math.round(ir.height * 10) / 10 + ' px' : 'no icon');
    }
    const state = chip.getAttribute('data-state');
    const fill = hex(s.backgroundColor);
    const text = hex(s.color);
    if (CHIP_FILLS[state]) {
      const want = CHIP_FILLS[state];
      if (!fill || fill.alpha !== 1 || fill.rgb !== want[0] || !text || text.rgb !== want[1]
        || text.alpha !== 1) {
        note('title_block', sel, 'colors', s.color + ' on ' + s.backgroundColor + ', not '
          + want[1] + ' on ' + want[0]);
      }
    } else if (state === 'info') {
      const outlined = ['Top', 'Right', 'Bottom', 'Left'].every(function (side) {
        return samePx(parseFloat(s['border' + side + 'Width']), 1)
          && s['border' + side + 'Style'] === 'solid'
          && s['border' + side + 'Color'] === s.color;
      });
      if (!text || text.rgb !== ACTION[theme] || text.alpha !== 1 || (fill && fill.alpha !== 0)
        || !outlined) {
        note('title_block', sel, 'colors', s.color + ' on ' + s.backgroundColor + ' in '
          + s.borderTopWidth + ' ' + s.borderTopStyle + ' ' + s.borderTopColor
          + ', not outlined in the action color on no fill');
      }
    } else {
      note('title_block', sel, 'data-state', 'a chip of state ' + state + ', none of ok or info');
    }
  }

  // The intro (see [`probeParts`]): its title first, with nothing over it, and its lead.
  function probeIntro(win, doc, note) {
    const theme = themeOf(win, doc);
    const reading = readingFactor(win, doc);
    for (const intro of Array.from(doc.querySelectorAll('.fs-intro'))) {
      const first = intro.firstElementChild;
      if (!first || first.tagName !== 'H1') {
        note('part', selector(intro), 'first', (first ? selector(first) : 'nothing')
          + ' over the title');
      }
    }
    for (const lead of Array.from(doc.querySelectorAll('.fs-intro > .fs-lead'))) {
      const sel = selector(lead);
      if (!drawn(win, lead)) {
        note('part', sel, 'display', 'a lead not drawn');
        continue;
      }
      const s = win.getComputedStyle(lead);
      const k = factorOf(lead, reading);
      if (familyOf(win, lead) !== 'Archivo' || !samePx(parseFloat(s.fontSize), LEAD_PX * k)
        || !samePx(parseFloat(s.lineHeight), LEAD_LINE_PX * k) || Number(s.fontWeight) !== 400) {
        note('part', sel, 'font', s.fontSize + '/' + s.lineHeight + ' ' + familyOf(win, lead)
          + ' ' + s.fontWeight);
      }
      const color = hex(s.color);
      if (!color || color.rgb !== INK_MUTED[theme] || color.alpha !== 1) {
        note('part', sel, 'color', s.color + ', not the muted ink ' + INK_MUTED[theme]);
      }
      const title = lead.previousElementSibling;
      if (!title || title.tagName !== 'H1' || lead.getBoundingClientRect().top
        < title.getBoundingClientRect().bottom - SLACK_PX) {
        note('part', sel, 'position', 'a lead not right under its title');
      }
    }
  }

  // The first family of `el`'s font, unquoted.
  function familyOf(win, el) {
    return win.getComputedStyle(el).fontFamily.split(',')[0].trim().replace(/^["']|["']$/g, '');
  }

  // The intro and the parts (#384, ADR-343; `web.md`, *Page anatomy*, a tool's; `fusionspace.css`,
  // `.fs-intro`, `.fs-lead` and `.fs-part`). Each intro (`.fs-intro`) opens with its title, with
  // nothing over it, and its lead (`.fs-intro > .fs-lead`) stands under the title in `lead` type
  // and the muted ink. Each `h2` in `main` must open a part (`section.fs-part > h2`, its first
  // child); each part must be drawn under a 2 px solid rule in the ink role, its name in Archivo,
  // the title's family, and no designation tag or sheet number may be drawn (a record's frame).
  function probeParts(win, doc, note) {
    const ink = win.getComputedStyle(doc.body).color;
    probeIntro(win, doc, note);
    // Any box of a record's frame that shows, however thin: a sheet's rail is a 2 px line, which
    // `drawn` would take for text kept for screen readers.
    for (const el of Array.from(doc.querySelectorAll('.fs-tag, .fs-sheet-no, .fs-sheet-rail'))) {
      const r = el.getBoundingClientRect();
      if (el.getClientRects().length > 0 && r.width > 0 && r.height > 0
          && win.getComputedStyle(el).visibility !== 'hidden') {
        note('part', selector(el), 'display', 'a record\'s frame drawn');
      }
    }
    const main = doc.querySelector('main');
    if (!main) return;
    for (const h2 of Array.from(main.querySelectorAll('h2'))) {
      const part = h2.parentElement;
      if (!part || !part.matches('section.fs-part') || part.firstElementChild !== h2) {
        note('part', selector(h2), 'parent', 'a section\'s name not opening a part');
        continue;
      }
      if (familyOf(win, h2) !== 'Archivo') {
        note('part', selector(h2), 'font-family', familyOf(win, h2));
      }
      const s = win.getComputedStyle(part);
      const w = parseFloat(s.borderTopWidth);
      if (!samePx(w, PART_RULE_PX) || s.borderTopStyle !== 'solid' || s.borderTopColor !== ink) {
        note('part', selector(part), 'border-top', w + 'px ' + s.borderTopStyle + ' '
          + s.borderTopColor + ', where the ink is ' + ink);
      }
      if (h2.getBoundingClientRect().top < part.getBoundingClientRect().top + w - SLACK_PX) {
        note('part', selector(h2), 'position', 'a part\'s name not under its rule');
      }
    }
  }

  // The theme switch (#384, #429; `web.md`, *Page anatomy*, *Components* and *Theme*;
  // `fusionspace.css`, `.fs-seg`). Where a page has one (`#mdbook-theme-list.fs-seg`; the file
  // check makes sure every page does) and scripts run, it must stand in the `header` from
  // SWITCH_HEADER_PX and in the sidebar under it; hold one button for each of Auto, Light and
  // Dark, in that order, at least 44 px tall in Archivo 15/20 where drawn; have exactly
  // one pressed (`aria-pressed`), Auto, as a first-time reader remembers no theme, filled in the
  // ink role with the others unfilled; and mdBook's theme button must not be drawn. With scripts
  // off it must not be drawn: nothing would work it.
  function probeSwitch(win, doc, note) {
    const group = doc.getElementById('mdbook-theme-list');
    if (!group || !group.classList.contains('fs-seg')) return;
    const sel = selector(group);
    const root = doc.documentElement;
    if (!root.classList.contains('js')) {
      if (drawn(win, group)) note('theme_switch', sel, 'scripts off', 'drawn, with nothing to work it');
      return;
    }
    // With scripts off, read as `probeNoScript` reads the sidebar: the root without its `js`
    // class, transitions held, then put back.
    const held = doc.createElement('style');
    held.textContent = '*, *::before, *::after { transition: none !important; }';
    doc.head.appendChild(held);
    try {
      root.classList.remove('js');
      if (drawn(win, group)) note('theme_switch', sel, 'scripts off', 'drawn, with nothing to work it');
    } finally {
      root.classList.add('js');
      held.remove();
    }
    const width = win.innerWidth;
    const where = group.closest('header') ? 'the header'
      : group.closest('#mdbook-sidebar') ? 'the sidebar' : 'neither the header nor the sidebar';
    const wanted = width >= SWITCH_HEADER_PX ? 'the header' : 'the sidebar';
    if (where !== wanted) {
      note('theme_switch', sel, 'position', 'in ' + where + ' at ' + width + ' px, not in '
        + wanted);
    }
    const toggle = doc.getElementById('mdbook-theme-toggle');
    if (toggle && drawn(win, toggle)) {
      note('theme_switch', selector(toggle), 'display', 'mdBook\'s theme menu button drawn');
    }
    const buttons = Array.from(group.querySelectorAll('button'));
    const names = buttons.map(function (b) { return b.textContent.trim(); });
    if (names.join('|') !== SWITCH_CHOICES.join('|')) {
      note('theme_switch', sel, 'buttons', names.join(', ') + ', not '
        + SWITCH_CHOICES.join(', '));
    }
    const pressed = buttons.filter(function (b) { return b.getAttribute('aria-pressed') === 'true'; });
    if (pressed.length !== 1 || pressed[0].textContent.trim() !== SWITCH_CHOICES[0]) {
      note('theme_switch', sel, 'aria-pressed', 'pressed: ' + (pressed.map(function (b) {
        return b.textContent.trim();
      }).join(', ') || 'none') + ', not ' + SWITCH_CHOICES[0]);
    }
    const retired = SWITCH_RETIRED.filter(function (t) { return root.classList.contains(t); });
    if (retired.length) {
      note('theme_switch', 'html', 'class', 'in mdBook\'s ' + retired.join(', ')
        + ', which the switch doesn\'t offer');
    }
    // Under 720 px the sidebar is put away until the menu button opens it: read opened, as
    // mdBook's script opens it (its box ticked, the root marked `sidebar-visible`, the sidebar
    // without the `display` that put it away), with transitions held, then put back, the styles
    // worked out again before the transitions are let go so that none runs.
    const box = doc.getElementById('mdbook-sidebar-toggle-anchor');
    const sidebar = doc.getElementById('mdbook-sidebar');
    const open = where === 'the sidebar' && width < SIDEBAR_OPEN_FROM_PX
      && !root.classList.contains('sidebar-visible');
    const was = { checked: box ? box.checked : false, display: sidebar ? sidebar.style.display : '' };
    if (open) {
      doc.head.appendChild(held);
      root.classList.add('sidebar-visible');
      if (box) box.checked = true;
      if (sidebar) sidebar.style.display = '';
    }
    try {
      probeSwitchDrawn(win, doc, group, buttons, note);
    } finally {
      if (open) {
        root.classList.remove('sidebar-visible');
        if (box) box.checked = was.checked;
        if (sidebar) sidebar.style.display = was.display;
        void root.getBoundingClientRect();
        held.remove();
      }
    }
  }

  // The switch's buttons as drawn: 44 px tall in Archivo 15/20 in sentence case (ADR-343), the
  // pressed one, and only
  // it, filled in ink.
  function probeSwitchDrawn(win, doc, group, buttons, note) {
    if (!drawn(win, group)) {
      note('theme_switch', selector(group), 'display', 'not drawn');
      return;
    }
    const ink = win.getComputedStyle(doc.body).color;
    for (const button of buttons) {
      const s = win.getComputedStyle(button);
      const h = button.getBoundingClientRect().height;
      if (h < SWITCH_BUTTON_PX - SLACK_PX) {
        note('theme_switch', selector(button), 'height', Math.round(h * 10) / 10 + ' px');
      }
      if (familyOf(win, button) !== 'Archivo'
        || !samePx(parseFloat(s.fontSize), SWITCH_TYPE_PX)
        || !samePx(parseFloat(s.lineHeight), SWITCH_LINE_PX) || s.textTransform !== 'none') {
        note('theme_switch', selector(button), 'font', s.fontSize + '/' + s.lineHeight + ' '
          + familyOf(win, button) + ' ' + s.textTransform);
      }
      const on = button.getAttribute('aria-pressed') === 'true';
      const filled = s.backgroundColor === ink;
      if (on !== filled) {
        note('theme_switch', selector(button), 'background-color', s.backgroundColor + ' '
          + (on ? 'pressed' : 'not pressed') + ', where the ink is ' + ink);
      }
    }
  }

  // The theme switch pressed: Dark must put the page in mdBook's dark theme (Navy) and press
  // Dark, Field in mdBook's rust theme (ADR-344) and press Field, and Auto must put it back in
  // the theme the reader's system asks for and press Auto.
  // Pressing works the same at any width, and restyling a long page twice is slow, so it is
  // read once a run, at the width that reads print, with transitions held. mdBook remembers a
  // choice in `localStorage`, which the other frames loading in parallel share, and reads it back
  // to mark the chosen button; while the switch is pressed, this frame's storage is a store of
  // its own in memory, so nothing is left for them.
  async function probeSwitchPress(win, doc, result) {
    const group = doc.getElementById('mdbook-theme-list');
    if (!group || !group.classList.contains('fs-seg')
      || !doc.documentElement.classList.contains('js')) return;
    const note = function (value) {
      result.theme_switch_count++;
      if (result.theme_switch.length < EXAMPLES) {
        result.theme_switch.push({ selector: selector(group), property: 'pressed', value: value,
          theme: win.innerWidth + ' px' });
      }
    };
    const button = function (name) {
      return Array.from(group.querySelectorAll('button')).find(function (b) {
        return b.textContent.trim() === name;
      });
    };
    const dark = button('Dark');
    const field = button('Field');
    const auto = button('Auto');
    if (!dark || !field || !auto) return;
    const root = doc.documentElement;
    const held = doc.createElement('style');
    held.textContent = '*, *::before, *::after { transition: none !important; }';
    doc.head.appendChild(held);
    const store = win.Storage.prototype;
    const saved = { get: store.getItem, set: store.setItem, remove: store.removeItem };
    const memory = new Map();
    store.getItem = function (key) {
      return memory.has(String(key)) ? memory.get(String(key)) : null;
    };
    store.setItem = function (key, value) { memory.set(String(key), String(value)); };
    store.removeItem = function (key) { memory.delete(String(key)); };
    try {
      dark.click();
      await nextFrames(win);
      if (!root.classList.contains('navy') || root.classList.contains('light')
        || dark.getAttribute('aria-pressed') !== 'true') {
        note('Dark pressed leaves the page in `' + root.className + '`, Dark pressed: '
          + dark.getAttribute('aria-pressed'));
      }
      field.click();
      await nextFrames(win);
      if (!root.classList.contains('rust') || root.classList.contains('light')
        || root.classList.contains('navy') || field.getAttribute('aria-pressed') !== 'true') {
        note('Field pressed leaves the page in `' + root.className + '`, Field pressed: '
          + field.getAttribute('aria-pressed'));
      }
      auto.click();
      await nextFrames(win);
      const asked = win.matchMedia('(prefers-color-scheme: dark)').matches ? 'navy' : 'light';
      const other = asked === 'navy' ? 'light' : 'navy';
      if (!root.classList.contains(asked) || root.classList.contains(other)
        || root.classList.contains('rust')
        || auto.getAttribute('aria-pressed') !== 'true') {
        note('Auto pressed leaves the page in `' + root.className + '`, not `' + asked
          + '`, Auto pressed: ' + auto.getAttribute('aria-pressed'));
      }
    } finally {
      store.getItem = saved.get;
      store.setItem = saved.set;
      store.removeItem = saved.remove;
      held.remove();
    }
  }

  // A theme saved before the page loads, as the next page a reader opens finds it. Loaded with
  // Coal saved, from mdBook's six-theme menu before the switch, the page must forget it, stand in
  // the theme the reader's system asks for with no Coal class, and press Auto. Loaded with Field
  // saved (mdBook's rust, ADR-344), it must keep it: stand in rust, press Field, and leave it
  // saved. The page is loaded again in a frame of its own at this width, from its text with a
  // `base` keeping its addresses and, before any of its scripts, a store in memory holding the
  // theme, so the frames loading in parallel see nothing. Read with the press, once a run.
  async function probeSwitchRetired(win, doc, result) {
    const group = doc.getElementById('mdbook-theme-list');
    if (!group || !group.classList.contains('fs-seg')
      || !doc.documentElement.classList.contains('js')) return;
    const note = function (value) {
      result.theme_switch_count++;
      if (result.theme_switch.length < EXAMPLES) {
        result.theme_switch.push({ selector: 'html', property: 'saved theme', value: value,
          theme: win.innerWidth + ' px' });
      }
    };
    const address = win.location.href.split('#')[0];
    const text = await (await fetch(address)).text();
    // The page loaded with `theme` saved; `read` is given its window, or null if it didn't load.
    const loadSaved = async function (theme, read) {
      const store = '<base href="' + address + '"><script>(function () { const m = new Map(['
        + '["mdbook-theme", "' + theme + '"]]); const s = Storage.prototype; s.getItem = '
        + 'function (k) { k = String(k); return m.has(k) ? m.get(k) : null; }; s.setItem = '
        + 'function (k, v) { m.set(String(k), String(v)); }; s.removeItem = function (k) { '
        + 'm.delete(String(k)); }; window.hprCheckStore = m; })();</script>';
      const frame = document.createElement('iframe');
      frame.style.cssText = 'position:absolute;left:0;top:0;border:0;margin:0;padding:0;'
        + 'width:' + win.innerWidth + 'px;height:' + win.innerHeight + 'px';
      let timer = null;
      const loaded = new Promise(function (resolve) {
        frame.addEventListener('load', function () { resolve(true); }, { once: true });
        timer = setTimeout(function () { resolve(false); }, LOAD_TIMEOUT_MS);
      });
      frame.srcdoc = text.replace(/^(\s*<!doctype[^>]*>)?/i, function (doctype) {
        return doctype + store;
      });
      document.body.appendChild(frame);
      try {
        if (!(await loaded)) {
          read(null);
          return;
        }
        await nextFrames(frame.contentWindow);
        read(frame.contentWindow);
      } finally {
        clearTimeout(timer);
        frame.remove();
      }
    };
    const choice = function (d, name) {
      const list = d.getElementById('mdbook-theme-list');
      return list && Array.from(list.querySelectorAll('button')).find(function (b) {
        return b.textContent.trim() === name;
      });
    };
    await loadSaved('coal', function (w) {
      if (!w) {
        note('did not load with Coal saved in ' + LOAD_TIMEOUT_MS / 1000 + ' s');
        return;
      }
      const root = w.document.documentElement;
      const asked = w.matchMedia('(prefers-color-scheme: dark)').matches ? 'navy' : 'light';
      const auto = choice(w.document, SWITCH_CHOICES[0]);
      const kept = w.hprCheckStore ? w.hprCheckStore.get('mdbook-theme') : 'unread';
      if (root.classList.contains('coal') || !root.classList.contains(asked) || !auto
        || auto.getAttribute('aria-pressed') !== 'true' || kept !== undefined) {
        note('with Coal saved, the page in `' + root.className + '` where the system asks for `'
          + asked + '`, Auto pressed: ' + (auto ? auto.getAttribute('aria-pressed') : 'no Auto')
          + ', still saved: ' + (kept === undefined ? 'nothing' : kept));
      }
    });
    await loadSaved('rust', function (w) {
      if (!w) {
        note('did not load with Field saved in ' + LOAD_TIMEOUT_MS / 1000 + ' s');
        return;
      }
      const root = w.document.documentElement;
      const field = choice(w.document, 'Field');
      const kept = w.hprCheckStore ? w.hprCheckStore.get('mdbook-theme') : 'unread';
      if (!root.classList.contains('rust') || root.classList.contains('light')
        || root.classList.contains('navy') || !field
        || field.getAttribute('aria-pressed') !== 'true' || kept !== 'rust') {
        note('with Field saved, the page in `' + root.className + '`, Field pressed: '
          + (field ? field.getAttribute('aria-pressed') : 'no Field') + ', still saved: '
          + (kept === undefined ? 'nothing' : kept));
      }
    });
  }

  // The mark on a box the check draws though `content-visibility: auto` would skip it.
  const SHOWN = 'data-hpr-shown';

  // A link to a heading must land on it (`theme/hpr.css`, `theme/hpr.js`). A box with
  // `content-visibility: auto` skips its layout while it is off screen and stands in at its
  // `contain-intrinsic-size` until it is first drawn, so a jump worked out over stand-ins shorter
  // than what they hold stops short once those near the window are drawn. Read once a run, at
  // its narrowest width, on a page where something skips, in a frame of its own, since `check`
  // draws every such box. From the top of the page, each box back at its stand-in as on a fresh
  // load, a link to each `h2` with an id is clicked; two frames later the heading must sit
  // within LANDING_PX of where the same link puts it with nothing skipped.
  const LANDING_PX = 2;
  // The mark on a box the landing probe finds skipping.
  const SKIPS = 'data-hpr-skips';

  async function probeLanding(page, width, height, result) {
    const note = function (sel, value) {
      result.landing_count++;
      if (result.landing.length < EXAMPLES) {
        result.landing.push({ selector: sel, property: 'top after a link to it', value: value,
          theme: width + ' px' });
      }
    };
    const frame = document.createElement('iframe');
    frame.style.cssText = 'position:absolute;left:0;top:0;border:0;margin:0;padding:0;'
      + 'width:' + width + 'px;height:' + height + 'px';
    let timer = null;
    const loaded = new Promise(function (resolve) {
      frame.addEventListener('load', function () { resolve(true); }, { once: true });
      timer = setTimeout(function () { resolve(false); }, LOAD_TIMEOUT_MS);
    });
    frame.src = '/' + page;
    document.body.appendChild(frame);
    try {
      if (!(await loaded)) {
        note('html', 'not read: the page did not load again in ' + LOAD_TIMEOUT_MS / 1000 + ' s');
        return;
      }
      const w = frame.contentWindow;
      const d = frame.contentDocument;
      const faces = Array.from(d.fonts);
      await Promise.all(faces.map(function (f) { return f.load().catch(function () {}); }));
      await d.fonts.ready;
      await twoFrames(w);
      const main = d.querySelector('main') || d.body;
      for (const el of d.querySelectorAll('*')) {
        if (w.getComputedStyle(el).contentVisibility === 'auto') el.setAttribute(SKIPS, '');
      }
      // `hidden` with no `auto` size forgets the size each box was last drawn at, so once it is
      // taken away each stands in again until it nears the window; `visible` with the
      // containment `auto` keeps draws each as it is on screen.
      const forget = d.createElement('style');
      forget.textContent = '[' + SKIPS + '] { content-visibility: hidden !important; '
        + 'contain-intrinsic-size: none !important; }';
      const shown = d.createElement('style');
      shown.textContent = '[' + SKIPS + '] { content-visibility: visible !important; '
        + 'contain: layout style paint !important; }';
      for (const heading of Array.from(main.querySelectorAll('h2[id]'))) {
        w.history.replaceState(null, '', w.location.pathname + w.location.search);
        w.scrollTo(0, 0);
        d.head.appendChild(forget);
        await twoFrames(w);
        forget.remove();
        await twoFrames(w);
        await twoFrames(w);
        const link = d.createElement('a');
        link.href = '#' + encodeURIComponent(heading.id);
        main.insertBefore(link, main.firstChild);
        link.click();
        link.remove();
        await twoFrames(w);
        await twoFrames(w);
        const got = heading.getBoundingClientRect().top;
        d.head.appendChild(shown);
        heading.scrollIntoView({ block: 'start' });
        const want = heading.getBoundingClientRect().top;
        shown.remove();
        if (Math.abs(got - want) > LANDING_PX) {
          note(selector(heading), Math.round(got) + ' px down the window, where it lands at '
            + Math.round(want) + ' px with nothing skipped');
        }
      }
    } finally {
      clearTimeout(timer);
      frame.remove();
    }
  }

  // The notice strip (ADR-275; the system's web.md, Page anatomy), on the landing page: drawn
  // as the site's `FSNotice.show` draws it on a day in each of the twelve months up to the table's
  // stale-after day (the day whose banner is longest), in each theme, it must be a labeled region with a named close button,
  // inside the window with no text cut, and clear of the header and of the text under it; the
  // footer's notice line must fit the window too. What the page showed at load is put back.
  const NOTICE_THEMES = ['light', 'navy', 'rust'];
  function noticeDays(api) {
    // Past the stale-after day nothing shows, so the months start from the year before it: the ones
    // whole before its own month in its year, the rest in the year before.
    const end = api.staleAfter ? api.staleAfter.split('-').map(Number) : null;
    const days = [];
    for (let month = 0; month < 12; month++) {
      const year = !end ? new Date().getFullYear() : month < end[1] - 1 ? end[0] : end[0] - 1;
      let best = null;
      for (let day = 1; day <= 31; day++) {
        const date = new Date(year, month, day, 12);
        if (date.getMonth() !== month) break;
        const banner = api.pick(date).banner;
        const length = banner ? banner.row.banner.length : -1;
        if (!best || length > best.length) best = { date: date, length: length };
      }
      days.push(best.date);
    }
    return days;
  }
  function meets(a, b) {
    return a.left < b.right - 0.5 && b.left < a.right - 0.5
      && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5;
  }
  function noticeProblems(win, doc, chosen) {
    const out = [];
    const strip = doc.getElementById('fs-notice');
    if (!chosen || !chosen.banner) return strip ? ['a strip drawn with no banner chosen'] : [];
    if (!strip) return ['no strip drawn for the day\'s banner'];
    const region = strip.tagName === 'ASIDE' || strip.getAttribute('role') === 'region';
    const label = (strip.getAttribute('aria-label') || '').trim();
    if (!region || !label) out.push('the strip isn\'t a labeled region (an `aside` with a label)');
    for (const button of strip.querySelectorAll('button')) {
      if (!(button.getAttribute('aria-label') || button.textContent).trim()) {
        out.push('its close button has no name');
      }
    }
    const right = doc.documentElement.clientWidth;
    const box = strip.getBoundingClientRect();
    if (box.left < -0.5 || box.right > right + 0.5) out.push('the strip runs past the window');
    for (const el of [strip].concat(Array.from(strip.querySelectorAll('*')))) {
      const style = win.getComputedStyle(el);
      const hides = function (axis) { return !/visible/.test(style['overflow' + axis]); };
      if ((hides('X') && el.scrollWidth > el.clientWidth + 1)
          || (hides('Y') && el.scrollHeight > el.clientHeight + 1)) {
        out.push('its text is cut by ' + selector(el));
      }
      if (el === strip) continue;
      const r = el.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) continue;
      if (r.left < Math.max(box.left, 0) - 0.5 || r.right > Math.min(box.right, right) + 0.5
          || r.top < box.top - 0.5 || r.bottom > box.bottom + 0.5) {
        out.push(selector(el) + ' runs past the strip or the window');
      }
    }
    const header = doc.querySelector('header');
    if (header && header !== strip && meets(box, header.getBoundingClientRect())) {
      out.push('the strip overlaps the header');
    }
    const main = doc.querySelector('main');
    if (main) {
      const text = Array.from(main.querySelectorAll('h1, h2, p, li, pre, table'))
        .find(function (el) { return el.getBoundingClientRect().height > 0; });
      if (text && meets(box, text.getBoundingClientRect())) {
        out.push('the strip overlaps the text under it (' + selector(text) + ')');
      }
    }
    const textBox = strip.querySelector('p, a') || strip;
    const at = textBox.getBoundingClientRect();
    const hit = doc.elementFromPoint(at.left + Math.min(4, at.width / 2), at.top + at.height / 2);
    if (hit && !strip.contains(hit)) out.push(selector(hit) + ' is drawn over the strip\'s text');
    const line = doc.getElementById('fs-foot-notice');
    if (line) {
      const l = line.getBoundingClientRect();
      if (l.left < -0.5 || l.right > right + 0.5 || line.scrollWidth > line.clientWidth + 1) {
        out.push('the footer\'s notice line runs past the window or is cut');
      }
    }
    return out;
  }
  // Days worked out by hand from the table, ADR-275's rule and ADR-454's tie-breaks: the banner's
  // row, and a solemn one's empty footer (null; undefined isn't checked).
  const NOTICE_PICKS = [
    [2027, 1, 28, 'nasa-day-of-remembrance', null],
    [2027, 3, 14, 'international-day-of-mathematics'],
    [2027, 10, 10, 'world-mental-health-day'],
    [2027, 11, 11, 'remembrance-armistice-veterans-day', null],
  ];
  async function probeNotice(win, doc, result, landing) {
    result.notice = [];
    result.notice_count = 0;
    const api = win.FSNotice;
    const say = function (what, why) {
      result.notice_count++;
      if (result.notice.length < EXAMPLES) {
        result.notice.push({
          selector: '#fs-notice', property: what, value: why, theme: win.innerWidth + ' px',
        });
      }
    };
    // The landing page must have the script and a notice in every month; so must a canary that
    // carries the script's mark.
    const due = landing || !!doc.querySelector('script[data-notice]');
    if (!api || typeof api.show !== 'function' || typeof api.pick !== 'function') {
      if (due) say('script', 'the notice script didn\'t run');
      return;
    }
    if (landing) {
      for (const [y, m, d, banner, footer] of NOTICE_PICKS) {
        const got = api.pick(new Date(y, m - 1, d, 12));
        const ids = [got.banner, got.footer].map(function (row) { return row ? row.id : null; });
        if (ids[0] !== banner || (footer === null && ids[1] !== null)) {
          say('pick on ' + [y, m, d].join('-'), 'banner ' + ids[0] + ', footer ' + ids[1]);
        }
      }
    }
    // What a reader sees: the script itself must have drawn today's notice as the page loaded.
    if (due) {
      const today = api.pick(new Date());
      for (const [id, row] of [['fs-notice', today.banner], ['fs-foot-notice', today.footer]]) {
        const drawn = doc.getElementById(id);
        const got = drawn ? drawn.getAttribute('data-row') : null;
        if (got !== (row ? row.id : null)) {
          say(id + ' at load', 'drew ' + got + ' where today\'s row is ' + (row ? row.id : null));
        }
      }
    }
    const had = !!doc.getElementById('fs-notice') || !!doc.getElementById('fs-foot-notice');
    const first = themeOf(win, doc);
    const scrolled = win.scrollY;
    win.scrollTo(0, 0);
    for (const theme of NOTICE_THEMES) {
      switchTheme(doc, theme);
      for (const date of noticeDays(api)) {
        const chosen = api.show(date);
        await nextFrames(win);
        const on = theme + ', ' + date.toDateString();
        if (due && !(chosen && chosen.banner)) say(on, 'no banner on any day of the month');
        for (const why of noticeProblems(win, doc, chosen)) say(on, why);
      }
    }
    switchTheme(doc, first);
    if (had) {
      api.show(new Date());
    } else {
      for (const id of ['fs-notice', 'fs-foot-notice']) {
        const el = doc.getElementById(id);
        if (el) el.remove();
      }
    }
    win.scrollTo(0, scrolled);
    await nextFrames(win);
  }

  // `printed`: whether this width reads the page on paper too; `landed`: whether it follows
  // links to the page's headings.
  function check(page, width, height, printed, landed) {
    return new Promise(function (resolve) {
      const frame = document.createElement('iframe');
      frame.style.cssText = 'position:absolute;left:0;top:0;border:0;margin:0;padding:0;'
        + 'width:' + width + 'px;height:' + height + 'px';
      let done = false;
      const finish = function (result) {
        if (done) return;
        done = true;
        clearTimeout(timer);
        frame.remove();
        resolve(result);
      };
      let timer = setTimeout(function () {
        finish({ width: width, error: 'did not load in ' + LOAD_TIMEOUT_MS / 1000 + ' s' });
      }, LOAD_TIMEOUT_MS);
      frame.addEventListener('load', async function () {
        clearTimeout(timer);
        timer = setTimeout(function () {
          finish({ width: width, error: 'was not read in ' + MEASURE_TIMEOUT_MS / 1000 + ' s' });
        }, MEASURE_TIMEOUT_MS);
        try {
          const win = frame.contentWindow;
          const doc = frame.contentDocument;
          if (!doc || !doc.body) throw new Error('the frame has no document');
          // A box with `content-visibility: auto` skips laying out its contents while it is off
          // screen, which would leave them unmeasured: each is drawn as it is once on screen,
          // shown, with the layout, style and paint containment `auto` keeps. A screen rule, so
          // the page read with paper's rules drops it with the page's own.
          for (const el of doc.querySelectorAll('*')) {
            if (win.getComputedStyle(el).contentVisibility === 'auto') el.setAttribute(SHOWN, '');
          }
          const shownRule = doc.createElement('style');
          shownRule.textContent = '@media screen { [' + SHOWN + '] { content-visibility: visible '
            + '!important; contain: layout style paint !important; } }';
          doc.head.appendChild(shownRule);
          // Every face the page declares, loaded before measuring: `font-display: swap` draws
          // a fallback until a face is asked for and arrives, and `fonts.ready` right after the
          // load can resolve before layout has asked.
          const faces = Array.from(doc.fonts);
          await Promise.all(faces.map(function (f) { return f.load().catch(function () {}); }));
          await doc.fonts.ready;
          await nextFrames(win);
          // A metric-matched fallback face names a font of the reader's own system (`local()`),
          // which a system without that font lacks; the page's own faces must all load.
          const failed = faces.filter(function (f) {
            return f.status === 'error' && !/ Fallback$/.test(f.family);
          });
          if (failed.length) {
            const names = Array.from(new Set(failed.map(function (f) { return f.family; })));
            throw new Error('its fonts ' + names.join(', ') + ' did not load, so it was not '
              + 'measured in its own fonts');
          }
          await sidebarSettled(win, doc);
          const result = measure(win, doc);
          Object.assign(result, probeFrame(win, doc));
          const found = {
            color: [], color_count: 0, shape: [], shape_count: 0, motion: [], motion_count: 0,
            contrast: [], contrast_count: 0, focus: [], focus_count: 0, forced: [],
            forced_count: 0, sticky: [], sticky_count: 0, selection: [], selection_count: 0,
            mark: [], mark_count: 0, print: [], print_count: 0,
          };
          // Before the defaults' readings, which leave the page in its other theme.
          probeAccess(win, doc, found);
          await probeDefaults(win, doc, found);
          if (printed) await probePrint(win, doc, found);
          Object.assign(result, found);
          if (page === 'start-here.html' || page.indexOf('__check/') === 0) {
            await probeNotice(win, doc, result, page === 'start-here.html');
          }
          if (printed) await probeSwitchPress(win, doc, result);
          if (printed) await probeSwitchRetired(win, doc, result);
          result.printed = printed;
          result.landing = [];
          result.landing_count = 0;
          if (landed && doc.querySelector('[' + SHOWN + ']')) {
            await probeLanding(page, width, height, result);
          }
          result.landed = landed;
          for (const off of await probeSearch(win, doc)) {
            result.header_count++;
            if (result.header.length < EXAMPLES) result.header.push(off);
          }
          if (landed) {
            for (const off of probeMenuKey(win, doc)) {
              result.header_count++;
              if (result.header.length < EXAMPLES) result.header.push(off);
            }
          }
          // Last, as it changes the frame's width.
          for (const widened of await probeWidened(frame, win, doc)) {
            result.header_count++;
            if (result.header.length < EXAMPLES) result.header.push(widened);
          }
          // Then, at the width that reads print, the sidebar put away: at that width from 720 px,
          // or at the widened width when that width is narrower.
          if (printed) {
            for (const away of await probePutAway(win, doc)) {
              result.header_count++;
              if (result.header.length < EXAMPLES) result.header.push(away);
            }
          }
          result.width = width;
          result.error = null;
          finish(result);
        } catch (err) {
          finish({ width: width, error: String((err && err.message) || err) });
        }
      }, { once: true });
      // What a first-time reader gets: no sidebar or theme remembered from an earlier load.
      // mdBook writes these when the reader acts; at load only when `hpr.js` opens a sidebar a
      // window grown past 720 px left shut, and then `visible`, the first visit's state. So loads
      // in parallel can't leave anything for each other that changes what they read.
      try { localStorage.clear(); sessionStorage.clear(); } catch (err) { /* none to clear */ }
      frame.src = '/' + page;
      document.body.appendChild(frame);
    });
  }

  async function run() {
    const plan = await (await fetch('/__check/pages.json')).json();
    for (;;) {
      // The next page nobody has taken, so the tabs share the work however long each page takes.
      const taken = await (await fetch('/__check/next', { method: 'POST', body: '{}' })).json();
      const page = taken.page;
      if (page === null) break;
      const results = new Array(plan.widths.length);
      let next = 0;
      const worker = async function () {
        while (next < plan.widths.length) {
          const i = next++;
          results[i] = await check(page, plan.widths[i], plan.height,
            plan.widths[i] === plan.print_width, plan.widths[i] === plan.landing_width);
        }
      };
      const workers = [];
      for (let i = 0; i < plan.parallel; i++) workers.push(worker());
      await Promise.all(workers);
      await post('/__check/result', { page: page, widths: results });
    }
    await post('/__check/done', { tab: tab });
  }

  run().catch(fail);
})();
