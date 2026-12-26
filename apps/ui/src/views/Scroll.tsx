// A place that scrolls when its content doesn't fit, and never slices a line: where the edge would
// cut through one, a strip saying there is more covers it, and the last thing seen is whole.
import { useEffect, useRef, type ReactNode } from 'react';

/** The least room a strip takes, as a multiple of its text's size. */
const STRIP_EM = 2.15;

export function Scroll(props: {
  as?: 'div' | 'nav' | 'main' | 'aside';
  className: string;
  /** The id of the heading that names it. */
  label?: string;
  children: ReactNode;
}) {
  const { as: Tag = 'div', className, label, children } = props;
  const inside = useRef<HTMLDivElement>(null);
  const above = useRef<HTMLButtonElement>(null);
  const below = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const box = inside.current!;
    let asked = 0;
    const measure = () => {
      asked = 0;
      const least = STRIP_EM * (parseFloat(getComputedStyle(below.current!).fontSize) || 13);
      const { top, bottom } = box.getBoundingClientRect();
      const before = box.scrollTop > 1;
      const after = box.scrollHeight - box.scrollTop - box.clientHeight > 1;
      const lines = before || after ? wholes(box) : [];
      let [high, low] = [before ? top + least : top, after ? bottom - least : bottom];
      // A line moved out of one cut may stand in another's way, so again until none is cut.
      for (let moved = true; moved; ) {
        moved = false;
        for (const line of lines) {
          if (before && line.top < high - 0.5 && line.bottom > high + 0.5) [high, moved] = [line.bottom, true];
          if (after && line.top < low - 0.5 && line.bottom > low + 0.5) [low, moved] = [line.top, true];
        }
      }
      show(above.current!, before, high - top, box.clientWidth);
      show(below.current!, after, bottom - low, box.clientWidth);
    };
    const ask = () => (asked ||= requestAnimationFrame(measure));
    const resized = new ResizeObserver(ask);
    resized.observe(box);
    const changed = new MutationObserver(ask);
    changed.observe(box, { subtree: true, childList: true, characterData: true, attributes: true });
    box.addEventListener('scroll', ask, { passive: true });
    document.fonts.addEventListener('loadingdone', ask);
    ask();
    return () => {
      cancelAnimationFrame(asked);
      resized.disconnect();
      changed.disconnect();
      box.removeEventListener('scroll', ask);
      document.fonts.removeEventListener('loadingdone', ask);
    };
  }, []);

  const page = (way: 1 | -1) => () => {
    const box = inside.current!;
    const strips = above.current!.offsetHeight + below.current!.offsetHeight;
    box.scrollBy({ top: way * Math.max(box.clientHeight - strips, 40) });
  };
  // Out of the tab order: the keys that scroll a page do this already.
  return (
    <Tag className={`frame ${className}`} aria-labelledby={label}>
      <div className="scroll" ref={inside}>
        {children}
      </div>
      <button type="button" className="more above" ref={above} hidden tabIndex={-1} aria-hidden="true" onClick={page(-1)}>
        More above
      </button>
      <button type="button" className="more below" ref={below} hidden tabIndex={-1} aria-hidden="true" onClick={page(1)}>
        More below
      </button>
    </Tag>
  );
}

function show(strip: HTMLElement, needed: boolean, height: number, width: number) {
  strip.hidden = !needed;
  strip.style.height = `${height}px`;
  strip.style.width = `${width}px`;
}

/** What a closed list holds. It isn't drawn, and still has a place on the page. */
const CLOSED = 'details:not([open]) > :not(summary)';

/** What must be seen whole or not at all: each line of text and each control. */
function wholes(box: Element): { top: number; bottom: number }[] {
  const found: { top: number; bottom: number }[] = [];
  for (const control of box.querySelectorAll('button, select, .icon')) {
    const at = control.getBoundingClientRect();
    if (at.height > 0 && !control.closest(CLOSED)) found.push(at);
  }
  const range = document.createRange();
  const texts = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
  for (let text = texts.nextNode(); text; text = texts.nextNode()) {
    if (!text.textContent?.trim() || text.parentElement!.closest(`option, ${CLOSED}`)) continue;
    range.selectNodeContents(text);
    found.push(...range.getClientRects());
  }
  return found;
}
