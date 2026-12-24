// The rule every screen is held to: nothing is cut by an edge or a corner, of the window, of a pane
// that scrolls, or of its own box.
import { expect, type Page } from '@playwright/test';

/** The window's own rounded corners, px: macOS's, the roundest of the three systems', taken as 26. */
const CORNER = 26;

/** The least room between what is read or pressed and the side of the window or of its pane, px. */
const ROOM = 8;

/** The strips at the edge of what scrolls that take more room than their own words and the tallest
    line or control beside them: as it stands, or with each place that scrolls taken down it `every`
    so many px, where no strip at all is a fault too. */
export async function strips(page: Page, every = 0): Promise<string[]> {
  return page.evaluate(async (every) => {
    const wrong = new Set<string>();
    let seen = 0;
    // The strips are measured in the frame after a scroll, so this waits for that frame's end.
    const frame = () => new Promise((done) => requestAnimationFrame(() => setTimeout(done)));
    const range = document.createRange();
    const look = (box: Element, where: string) => {
      for (const strip of box.parentElement!.querySelectorAll(':scope > .more:not([hidden])')) {
        const { top, bottom, height } = strip.getBoundingClientRect();
        let line = 0;
        const hidden = (at: DOMRect) => {
          if (at.top < bottom && at.bottom > top) line = Math.max(line, at.height);
        };
        const texts = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
        for (let text = texts.nextNode(); text; text = texts.nextNode()) {
          if (!text.textContent!.trim()) continue;
          range.selectNodeContents(text);
          for (const at of range.getClientRects()) hidden(at);
        }
        for (const control of box.querySelectorAll('button, select, .icon')) hidden(control.getBoundingClientRect());
        // Its own words take 2.15 of their size.
        const room = 2.15 * parseFloat(getComputedStyle(strip).fontSize) + line + 1;
        seen += 1;
        if (height > room) wrong.add(`“${strip.textContent}” takes ${Math.round(height)} px, over its ${Math.round(room)}${where}`);
      }
    };
    for (const box of document.querySelectorAll('.scroll')) {
      if (!every) look(box, '');
      const start = box.scrollTop;
      for (let down = 0; every && down <= box.scrollHeight - box.clientHeight; down += every) {
        box.scrollTop = down;
        await frame();
        look(box, `, ${down} px down .${box.parentElement!.className}`);
      }
      box.scrollTop = start;
    }
    if (every && seen === 0) wrong.add('nothing scrolled, or no strip said so');
    return [...wrong];
  }, every);
}

/** What is cut on the page now, in words: none for a screen that fits. */
export async function cut(page: Page, corner = CORNER): Promise<string[]> {
  // The strips at a scrolling edge follow a change by a frame.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const found = await page.evaluate(([radius, room]) => {
    const wrong: string[] = [];
    let looked = 0;
    const { clientWidth: wide, clientHeight: tall } = document.documentElement;
    const tell = (what: Element, why: string) => {
      const words = (what.textContent ?? '').trim().slice(0, 40);
      wrong.push(`${what.tagName.toLowerCase()}.${what.getAttribute('class') ?? ''} “${words}” ${why}`);
    };
    if (document.documentElement.scrollWidth > wide) wrong.push('the page scrolls sideways');
    const shown = (item: Element) => item.checkVisibility({ visibilityProperty: true, opacityProperty: true });
    // The part of a place that scrolls where things are seen: between its strips.
    const seen = (box: Element): [number, number] => {
      const { top, bottom } = box.getBoundingClientRect();
      const strip = (which: string) => {
        const found = box.parentElement!.querySelector(`:scope > .more.${which}`);
        return found && shown(found) ? found.getBoundingClientRect() : null;
      };
      return [strip('above')?.bottom ?? top, strip('below')?.top ?? bottom];
    };
    // A rounded corner of the window, over the part of a box that is seen.
    const cornered = (item: Element, { left, right, top, bottom }: DOMRect) => {
      let [high, low] = [top, bottom];
      for (let box = item.closest('.scroll'); box; box = box.parentElement!.closest('.scroll')) {
        const [from, to] = seen(box);
        [high, low] = [Math.max(high, from), Math.min(low, to)];
      }
      if (radius === 0 || high >= low) return;
      for (const [x, y, cx, cy] of [
        [left, high, radius, radius],
        [right, high, wide - radius, radius],
        [left, low, radius, tall - radius],
        [right, low, wide - radius, tall - radius],
      ] as const) {
        const outward = (x - cx) * (cx - wide / 2) > 0 && (y - cy) * (cy - tall / 2) > 0;
        if (outward && Math.hypot(x - cx, y - cy) > radius) tell(item, 'is under a rounded corner');
      }
    };
    for (const item of document.querySelectorAll('body *')) {
      if (!shown(item) || item.closest('option, [aria-hidden=true]:not(svg)')) continue;
      const style = getComputedStyle(item);
      // Text or a border wider than the box that hides or scrolls it sideways.
      if (!(item instanceof SVGElement) && item.scrollWidth > item.clientWidth + 1 && style.overflowX !== 'visible') {
        tell(item, `is ${item.scrollWidth - item.clientWidth} px wider than its box`);
      }
      const own = [...item.childNodes].some((n) => n.nodeType === Node.TEXT_NODE && n.textContent!.trim());
      const drawn = item.matches('button, select, svg, canvas, input, .mark, .outline, .dimension');
      if (!own && !drawn) continue;
      const box = item.getBoundingClientRect();
      if (box.width === 0 && box.height === 0) continue;
      looked += 1;
      // Sideways, nothing may pass the window or a box that clips it. Up and down, a page or a pane
      // may scroll, but nothing may pass the end of what scrolls.
      if (box.left < -0.5 || box.right > wide + 0.5) tell(item, 'passes the window’s side');
      // Whole, and still not against the side: text by its lines, a control or a picture by its box.
      const ink = document.createRange();
      const inks = [...item.childNodes].flatMap((node) => {
        if (node.nodeType !== Node.TEXT_NODE || !node.textContent!.trim()) return [];
        ink.selectNodeContents(node);
        return [...ink.getClientRects()].filter(({ width }) => width > 0);
      });
      if (drawn && !item.matches('.more')) inks.push(box);
      const pane = item.closest('.pane')?.getBoundingClientRect();
      for (const { left, right } of inks) {
        if (left < room || right > wide - room) tell(item, 'touches the window’s side');
        if (pane && (left < pane.left + room || right > pane.right - room)) tell(item, 'touches its pane’s side');
      }
      for (let around = item.parentElement; around; around = around.parentElement) {
        const about = getComputedStyle(around);
        if (about.overflowX === 'visible' && about.overflowY === 'visible') continue;
        const edge = around.getBoundingClientRect();
        if (box.left < edge.left - 0.5 || box.right > edge.right + 0.5) tell(item, `passes the side of .${around.className}`);
        const bottom = edge.top + around.scrollHeight - around.scrollTop;
        if (box.bottom > bottom + 1) tell(item, `passes the end of .${around.className}`);
        break;
      }
      // Text drawn in a picture has no box to wrap in: it must be whole inside the picture.
      if (item instanceof SVGTextElement) {
        const picture = item.ownerSVGElement!.getBoundingClientRect();
        if (box.left < picture.left || box.right > picture.right || box.top < picture.top || box.bottom > picture.bottom) {
          tell(item, 'passes the drawing’s edge');
        }
      }
      cornered(item, box);
    }
    // A line of text or a control at the edge of what scrolls is whole or it isn't seen: under the
    // strip that says there is more, or past the end.
    for (const item of document.querySelectorAll('.scroll *')) {
      if (!shown(item) || item.closest('option, .more')) continue;
      const range = document.createRange();
      const lines = [...item.childNodes].flatMap((node) => {
        if (node.nodeType !== Node.TEXT_NODE || !node.textContent!.trim()) return [];
        range.selectNodeContents(node);
        return [...range.getClientRects()];
      });
      if (item.matches('button, select')) lines.push(item.getBoundingClientRect());
      for (const line of lines) {
        // From the innermost place that scrolls outward, until one hides it whole.
        for (let box = item.closest('.scroll'); box; box = box.parentElement!.closest('.scroll')) {
          const [high, low] = seen(box);
          if (line.bottom <= high + 1 || line.top >= low - 1) break;
          if (line.top < high - 1 || line.bottom > low + 1) tell(item, `is sliced by the edge of .${box.parentElement!.className}`);
        }
      }
    }
    for (const strip of document.querySelectorAll('.more')) {
      if (!shown(strip)) continue;
      const words = document.createRange();
      words.selectNodeContents(strip);
      cornered(strip.parentElement!, words.getBoundingClientRect());
    }
    // The line of status closes the window: nothing is left hanging under it.
    const [status, whole] = [document.querySelector('.status'), document.querySelector('.window > .scroll')];
    if (status && whole) {
      const end = whole.getBoundingClientRect().top + whole.scrollHeight - whole.scrollTop;
      if (Math.abs(status.getBoundingClientRect().bottom - end) > 1) tell(status, 'isn’t at the window’s foot');
    }
    // A page with nothing on it yet has nothing cut, and proves nothing.
    if (looked < 5) wrong.push(`only ${looked} things to look at`);
    return [...new Set(wrong)];
  }, [corner, ROOM] as const);
  return [...found, ...(await strips(page))];
}

export async function whole(page: Page, corner = CORNER) {
  expect(await cut(page, corner)).toEqual([]);
}

/** Labels in the drawing that lie on each other, or that a leader runs through. */
export async function crossed(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const labels = [...document.querySelectorAll('[data-side-view] text')];
    const boxes = labels.map((label) => label.getBoundingClientRect());
    const leaders = [...document.querySelectorAll('[data-side-view] .leader')].map((leader) => leader.getBoundingClientRect());
    const struck = labels.filter((_, i) =>
      leaders.some((at) => at.left > boxes[i]!.left && at.left < boxes[i]!.right && at.bottom > boxes[i]!.top),
    );
    return struck.map((label) => `a leader through ${label.textContent}`).concat(labels.flatMap((label, i) =>
      labels.slice(i + 1).flatMap((other, k) => {
        const [a, b] = [boxes[i]!, boxes[i + 1 + k]!];
        const apart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
        return apart ? [] : [`${label.textContent} on ${other.textContent}`];
      }),
    ));
  });
}
