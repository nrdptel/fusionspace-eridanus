// SPDX-License-Identifier: MIT OR Apache-2.0
// FusionSpace HPR's additions to mdBook's script (#383, #384).
//
// The menu bar's title is the system's lockup, a link to the landing page (`cargo xtask site`
// draws it). mdBook's `book.js` also scrolls to the top smoothly when the title is clicked, and
// the product system has no smooth scroll (`foundations.md`, *Motion*), so the click is taken
// first, on its way down to the title, and the link is simply followed. `cargo xtask site`'s
// page check clicks the title and fails any smooth scroll a script asks for.
//
// From 720 px the sidebar is open unless the reader put it away, with the menu button or by
// dragging its edge to the window's side (`web.md`, *Site patterns*, Docs): the build has mdBook
// show it there when a page loads unless mdBook stored `hidden`, and a window that widens past
// 720 px opens it here, unless the reader put it away, through mdBook's own box, after undoing
// the `display: none` mdBook gives a sidebar put away (only its menu button undoes it; on screen,
// `hpr.css` keeps it laid out and hides it by `visibility` instead). The box, ticked or not, is
// what draws the sidebar, so the sidebar's `aria-hidden` and its links' focus follow the box here whenever
// either changes: mdBook sets the links' focus once, before its script adds the current page's
// headings, and a swipe or a drag can hide the sidebar from screen readers with the box still
// ticked. The page check reads all of this at every width, after widening a narrow window too.
//
// The theme switch (`web.md`, *Page anatomy* and *Components*): `cargo xtask site` makes mdBook's
// theme menu the system's segmented control, whose buttons mdBook's script still works through.
// It marks the chosen one with a class, which each button's `aria-pressed` follows here. From
// 960 px the switch stands in the header's row, before its buttons; on a narrower window the
// header has no room for it, and it stands at the top of the sidebar, above the chapters'
// scrolling list, which a menu button opens under 720 px. A script the build writes just after
// the header puts it there before the page is first drawn, so a phone's first screen doesn't
// jump (#443); this file moves it when the window's width crosses 960 px. The page check reads
// where it stands and which button is pressed at every width, presses Dark, Field and then Auto
// to see the theme follow, and loads the page with Coal saved to see it forgotten and with Field
// saved to see it kept.
//
// The print page (#443): `cargo xtask site` puts a cover in place of its chapters, every chapter
// of the guide, as a phone drawing them all on one screen page was slow to load and to answer a
// tap, and takes out mdBook's call to print as the page loads. The chapters are in a script of
// their own, `print-book.js`, which this one loads once the page has loaded, so the cover needn't
// share its download with them (#2182). The cover's button prints, waiting for them if it must.
// When the browser is about to print, from the button or its own Print command, the chapters are
// placed here after the cover, which then hides on paper, and their code highlighted as mdBook's
// script highlights a page's as it loads: each `code` but a heading's, then marked `hljs` for its
// colors. They go when printing ends. Before they have loaded, the cover prints, and says to
// print again. The page check places them so before it reads the page on paper.
//
// A jump to a heading: each part off screen skips its layout until it nears the window, and one
// never drawn stands in at 1,200 px (`hpr.css`), far short of a part on a phone, which at
// 320 px is often tens of thousands of pixels tall. Under 520 px a heading jumped to stands
// 190 px down the window, below the bar's two rows, so the window's top falls in the part
// before it: the browser draws that part as it nears, keeps its top where it is, and the
// heading moves down by all the part grew. At 320 px a link to *Accuracy so far* on the landing
// page stopped about 11,000 px short of it. So before a jump, every part from the page's top
// through the target's is drawn, and the jump lands where it would with nothing skipped. That's
// on a click on a link into this page, before the browser follows it; on a page loaded with an
// address that names a heading; and on a change of the address's heading without a click, such
// as one typed in, when the heading is then out of the window. Two frames later the parts skip
// again, each at the height it was drawn at, so the page doesn't move and a tap still redraws
// only what is on screen. The page check follows a link to each part's heading from the top of
// each page at its narrowest width and fails a heading that doesn't land where it would with
// nothing skipped.
//
// The sidebar's list at rest: mdBook scrolls it to put the current chapter in its middle, or to
// keep a link just clicked where it was, and under 960 px the switch then takes the top of the
// sidebar, which shortens the list. Wherever that leaves the list, an entry can sit cut by its
// top edge, or from 960 px under the 4 px strip along the window's top. So as the page loads,
// once its fonts are in and when the switch moves, an entry cut there, or under the list's
// faded top, is brought down to stand whole below the fade (10 px, its scroll padding). The
// reader's own scrolling is left alone. The page check fails text
// cut by the strip, or by the top of a box the page leaves scrolled as it loads.
'use strict';

document.addEventListener('click', function (event) {
    const title = event.target instanceof Element ? event.target.closest('.menu-title') : null;
    if (!title) return;
    event.stopPropagation();
}, true);

(function () {
    const sidebar = document.getElementById('mdbook-sidebar');
    const box = document.getElementById('mdbook-sidebar-toggle-anchor');
    if (!sidebar || !box) return;
    const wide = window.matchMedia('(min-width: 720px)');
    // Run once here too: a window that grew past 720 px after mdBook's first script read it,
    // and before this one listened, would otherwise keep the sidebar put away (#695).
    const widened = function () {
        let kept = null;
        try {
            kept = localStorage.getItem('mdbook-sidebar');
        } catch (e) {
            // Storage blocked: nothing was kept.
        }
        if (wide.matches && !box.checked && kept !== 'hidden') {
            sidebar.style.display = '';
            box.checked = true;
            box.dispatchEvent(new Event('change'));
        }
    };
    wide.addEventListener('change', widened);
    widened();
    // The menu button is mdBook's label for its box, which the keyboard never reaches: on a phone
    // the sidebar, its chapters and the theme switch were out of a keyboard's reach (ADR-345).
    // Here it is a button in the tab order that Enter or Space presses. The sidebar comes before
    // the header in the page, so once a key opens it the focus moves to its first control, the
    // theme switch under 960 px, rather than staying behind it. The page check fails a menu
    // button the keyboard can't reach, or one that Enter or Space doesn't press.
    const toggle = document.getElementById('mdbook-sidebar-toggle');
    if (toggle) {
        toggle.tabIndex = 0;
        toggle.setAttribute('role', 'button');
        toggle.addEventListener('keydown', function (event) {
            if (event.key !== 'Enter' && event.key !== ' ') return;
            if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
            // The key is the button's: mdBook's handlers on the document would act on it too,
            // following a search result marked as focused on Enter.
            event.preventDefault();
            event.stopPropagation();
            toggle.click();
            if (!box.checked) return;
            follow();
            const first = sidebar.querySelector('button:not([hidden]), a[href]');
            if (first) first.focus({ preventScroll: true });
        });
    }
    // Sets only what differs, so the observer, which sees every write, stops. The current page's
    // entry, which mdBook marks only with a class, is named the current page for screen readers.
    const follow = function () {
        const hidden = String(!box.checked);
        if (sidebar.getAttribute('aria-hidden') !== hidden) sidebar.setAttribute('aria-hidden', hidden);
        if (toggle && toggle.getAttribute('aria-expanded') !== String(box.checked)) {
            toggle.setAttribute('aria-expanded', String(box.checked));
        }
        const focus = box.checked ? 0 : -1;
        // Chrome lets the keyboard focus a box that scrolls and holds nothing it can reach. With
        // reduced motion set, a table of contents opened and shut again stayed drawn off the
        // window's side (mdBook hid it when its slide ended, and none ran), so with its links out
        // of the tab order its list's box was a tab stop, out of sight (ADR-345). `hpr.css` now
        // hides it by `visibility` either way; put away, the box leaves the tab order too.
        sidebar.querySelectorAll('.sidebar-scrollbox').forEach(function (list) {
            if (box.checked) {
                if (list.hasAttribute('tabindex')) list.removeAttribute('tabindex');
            } else if (list.getAttribute('tabindex') !== '-1') {
                list.tabIndex = -1;
            }
        });
        sidebar.querySelectorAll('a, button').forEach(function (link) {
            if (link.tabIndex !== focus) link.tabIndex = focus;
            const current = link.matches('a.active');
            if (current && link.getAttribute('aria-current') !== 'page') {
                link.setAttribute('aria-current', 'page');
            } else if (!current && link.hasAttribute('aria-current')) {
                link.removeAttribute('aria-current');
            }
        });
    };
    new MutationObserver(follow).observe(sidebar, {
        attributes: true, attributeFilter: ['aria-hidden'], childList: true, subtree: true,
    });
    box.addEventListener('change', follow);
    follow();
})();

// Dragging the sidebar's edge to the window's side puts it away (`web.md`, *Site patterns*,
// Docs). mdBook's drag handle marks the sidebar hidden once the edge is within 20 px of the side,
// but leaves its box ticked, so the sidebar stays drawn as a strip with its links reachable. When
// such a drag ends, the box is unticked here, as the menu button unticks it, which has mdBook put
// the sidebar away and store the choice; its width goes back to what it was before the drag,
// for when the menu button brings it back.
(function () {
    const handle = document.getElementById('mdbook-sidebar-resize-handle');
    const box = document.getElementById('mdbook-sidebar-toggle-anchor');
    if (!handle || !box) return;
    const root = document.documentElement;
    handle.addEventListener('mousedown', function () {
        const before = root.style.getPropertyValue('--sidebar-target-width');
        window.addEventListener('mouseup', function () {
            if (root.classList.contains('sidebar-visible') || !box.checked) return;
            if (before) {
                root.style.setProperty('--sidebar-target-width', before);
            } else {
                root.style.removeProperty('--sidebar-target-width');
            }
            box.checked = false;
            box.dispatchEvent(new Event('change'));
        }, { once: true });
    });
})();

(function () {
    const themes = document.getElementById('mdbook-theme-list');
    if (!themes) return;
    const buttons = Array.from(themes.querySelectorAll('button.theme'));
    // Sets only what differs, so the observer, which sees every write, stops.
    const pressed = function () {
        buttons.forEach(function (button) {
            const on = String(button.classList.contains('theme-selected'));
            if (button.getAttribute('aria-pressed') !== on) button.setAttribute('aria-pressed', on);
        });
    };
    new MutationObserver(pressed).observe(themes, {
        attributes: true, attributeFilter: ['class'], subtree: true,
    });
    pressed();
    // A theme saved from mdBook's six-theme menu before the switch, Coal or Ayu, leaves its
    // class on the page, drawn in none of the site's looks, and no button for it to press: it is
    // forgotten and Auto pressed, as a first-time reader has it. Rust is Field, and kept.
    let saved = null;
    try {
        saved = localStorage.getItem('mdbook-theme');
    } catch (e) {
        // Storage blocked: mdBook saved nothing either.
    }
    if (saved !== null && saved !== 'light' && saved !== 'navy' && saved !== 'rust') {
        document.documentElement.classList.remove('coal', 'ayu');
        const auto = document.getElementById('mdbook-theme-default_theme');
        if (auto) auto.click();
    }
    const header = document.querySelector('#mdbook-menu-bar .right-buttons');
    const sidebar = document.getElementById('mdbook-sidebar');
    const list = sidebar && sidebar.querySelector('.sidebar-scrollbox');
    if (!header || !list) return;
    const wide = window.matchMedia('(min-width: 960px)');
    const place = function () {
        if (wide.matches) {
            if (themes.parentElement === header) return;
            header.prepend(themes);
            // The sidebar's focus rule above may have taken the buttons out of the tab order.
            buttons.forEach(function (button) { button.removeAttribute('tabindex'); });
        } else if (themes.parentElement !== sidebar) {
            sidebar.insertBefore(themes, list);
        }
    };
    wide.addEventListener('change', place);
    place();
})();

(function () {
    const cover = document.getElementById('hpr-print-cover');
    if (!cover) return;
    const button = document.getElementById('hpr-print');
    const name = button ? button.textContent : '';
    let loading = false;
    let asked = false;
    const load = function () {
        if (loading || window.hprBook) return;
        loading = true;
        const script = document.createElement('script');
        script.src = 'print-book.js';
        const done = function (words) {
            loading = false;
            const print = asked;
            asked = false;
            if (button) button.textContent = print && !window.hprBook ? words : name;
            return print;
        };
        script.addEventListener('load', function () {
            if (done(name) && window.hprBook) window.print();
        });
        script.addEventListener('error', function () {
            script.remove();
            done('Chapters didn’t load. Try again');
        });
        document.body.appendChild(script);
    };
    if (document.readyState === 'complete') load();
    else window.addEventListener('load', load);
    if (button) button.addEventListener('click', function () {
        if (window.hprBook) {
            window.print();
        } else {
            asked = true;
            button.textContent = 'Loading the chapters';
            load();
        }
    });
    let placed = [];
    window.addEventListener('beforeprint', function () {
        if (placed.length) return;
        if (!window.hprBook) {
            // Still loading, or a load that failed, which this tries again.
            load();
            return;
        }
        const book = document.createElement('template');
        book.innerHTML = window.hprBook;
        const code = Array.from(book.content.querySelectorAll('code')).filter(function (block) {
            return !block.parentElement.classList.contains('header');
        });
        code.forEach(function (block) {
            if (window.hljs) window.hljs.highlightBlock(block);
            block.classList.add('hljs');
        });
        placed = Array.from(book.content.childNodes);
        cover.parentNode.insertBefore(book.content, cover.nextSibling);
        document.documentElement.classList.add('hpr-printing');
    });
    window.addEventListener('afterprint', function () {
        placed.forEach(function (node) { node.remove(); });
        placed = [];
        document.documentElement.classList.remove('hpr-printing');
    });
})();

(function () {
    const main = document.querySelector('.content main');
    const parts = main ? Array.from(main.querySelectorAll('.fs-part')) : [];
    if (!parts.length) return;
    const targetOf = function (hash) {
        if (!hash || hash === '#') return null;
        let id = hash.slice(1);
        try {
            id = decodeURIComponent(id);
        } catch (e) {
            // Not percent-encoded as an address would be: the id as written.
        }
        return document.getElementById(id) || document.getElementsByName(id)[0] || null;
    };
    // Draws each part that holds `target` or comes before it, until two frames have recorded
    // each one's drawn height as the height it skips at.
    const draw = function (target) {
        const reach = parts.filter(function (part) {
            return part.contains(target)
                || (part.compareDocumentPosition(target) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
        });
        // Drawn with the containment `auto` keeps, so each is as tall as when it draws itself.
        reach.forEach(function (part) {
            part.style.contentVisibility = 'visible';
            part.style.contain = 'layout style paint';
        });
        requestAnimationFrame(function () {
            requestAnimationFrame(function () {
                reach.forEach(function (part) {
                    part.style.removeProperty('content-visibility');
                    part.style.removeProperty('contain');
                });
            });
        });
    };
    let clicked = null;
    document.addEventListener('click', function (event) {
        const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
        if (!link) return;
        const url = new URL(link.getAttribute('href'), document.baseURI);
        if (url.origin !== location.origin || url.pathname !== location.pathname
            || url.search !== location.search) return;
        const target = targetOf(url.hash);
        if (!target) return;
        draw(target);
        // The same heading again changes no address, so no `hashchange` follows to clear this.
        clicked = url.hash === location.hash ? null : url.hash;
    }, true);
    window.addEventListener('hashchange', function () {
        const target = targetOf(location.hash);
        const followed = clicked === location.hash;
        clicked = null;
        if (!target || followed) return;
        draw(target);
        const top = target.getBoundingClientRect().top;
        if (top < 0 || top >= window.innerHeight) target.scrollIntoView({ block: 'start' });
    });
    const first = targetOf(location.hash);
    if (first) {
        draw(first);
        first.scrollIntoView({ block: 'start' });
    }
})();

// The sidebar's list as the page loads (#894). mdBook's `toc.js` scrolls the current page's
// entry to the list's middle while the page is still parsed, or, after a click on an entry in
// the sidebar, to where the clicked entry stood. Then the theme switch goes in above the list
// under 960 px (above) and `toc.js` adds the page's own headings under the entry, as the page
// finishes loading, and the fonts load after, rewrapping the entries above it; each moves the
// entry or leaves its centering clamped short: at 768 px it loaded cut by the window's bottom
// edge, or below it. So while the page loads, once the headings are in and again whenever the
// list or its entries change size, the entry goes back to the list's middle; after a click on an
// entry in the sidebar it stays where it is if it shows whole and clear of the list's faded
// edges (`hpr.css`), and goes back to the middle only if it doesn't. Loading ends when the page
// and its fonts have loaded, or as soon as the reader does anything in the list: after that
// two rules move it. No entry is left cut by the list's top edge or under its faded top, as the
// switch moves at 960 px. And as the reader comes to another section of the page, its entry is
// brought clear of the faded edges. It settles in the observer's
// callback, before the frame is drawn, not a frame later.
(function () {
    const list = document.querySelector('#mdbook-sidebar .sidebar-scrollbox');
    if (!list) return;
    // A click on a link to another page in the list, as `toc.js` counts one (on the link itself,
    // not a word inside it), marks the next page's load. Not a heading on this page, a fold
    // toggle, or a click that opens the page elsewhere, which load nothing in this tab.
    const CLICKED = 'hpr-sidebar-clicked';
    let clicked = false;
    try {
        clicked = sessionStorage.getItem(CLICKED) !== null;
        sessionStorage.removeItem(CLICKED);
    } catch (e) {
        // No session storage: every load centers the entry.
    }
    list.addEventListener('click', function (event) {
        const link = event.target;
        if (link.tagName !== 'A' || link.classList.contains('chapter-fold-toggle')
            || (link.getAttribute('href') || '#').startsWith('#') || event.button !== 0
            || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
        try {
            sessionStorage.setItem(CLICKED, '');
        } catch (e) {
            // No session storage: the next page centers its entry.
        }
    }, { passive: true });
    // The strip the system's theme fixes along the window's top, as the body's `::before`.
    const strip = function () {
        const before = window.getComputedStyle(document.body, '::before');
        if (before.position !== 'fixed' || parseFloat(before.top) !== 0) return 0;
        return parseFloat(before.height) || 0;
    };
    // The part of the window the list shows its entries in, top and bottom.
    const view = function () {
        const top = list.getBoundingClientRect().top + list.clientTop;
        return {
            top: Math.max(top, strip()),
            bottom: Math.min(top + list.clientHeight, window.innerHeight),
        };
    };
    // How deep the list's box fades at its top and bottom edges (`hpr.css`): its scroll padding.
    const fade = function () {
        const s = window.getComputedStyle(list);
        return {
            top: parseFloat(s.scrollPaddingTop) || 0,
            bottom: parseFloat(s.scrollPaddingBottom) || 0,
        };
    };
    // The current page's entry to the list's middle, or after a click only when it isn't whole
    // and clear of the faded edges.
    const center = function () {
        const active = list.querySelector('a.active');
        if (!active || list.clientHeight === 0) return;
        const shown = view();
        const box = active.getBoundingClientRect();
        const f = fade();
        const clear = box.top >= shown.top + f.top && box.bottom <= shown.bottom - f.bottom;
        if (clicked && clear) return;
        list.scrollTop += (box.top + box.bottom) / 2 - (shown.top + shown.bottom) / 2;
    };
    // No entry left cut by the list's top edge or under its faded top (`hpr.css`). Once a
    // position: moving an entry down clear of the fade can leave the one above it ending just
    // under the edge, and moving that one too would creep the list down an entry each call. A
    // layout change that leaves the list where it was is skipped too, on purpose.
    let trimmed = -1;
    const trim = function () {
        if (list.scrollTop <= 0 || list.scrollTop === trimmed) return;
        const edge = view().top;
        const clear = Math.max(4, fade().top);
        const cut = Array.from(list.querySelectorAll('a, .part-title')).find(function (entry) {
            const box = entry.getBoundingClientRect();
            return box.top < edge + clear && box.bottom > edge;
        });
        if (cut) list.scrollTop -= edge + clear - cut.getBoundingClientRect().top;
        trimmed = list.scrollTop;
    };
    let loading = true;
    const watch = window.ResizeObserver ? new ResizeObserver(function () { again(); }) : null;
    const again = function () {
        if (!loading) return;
        center();
        trim();
    };
    const done = function () {
        loading = false;
        if (watch) watch.disconnect();
    };
    // The reader's first act in the list: a wheel, a touch, a press, a key or focus.
    ['wheel', 'touchstart', 'pointerdown', 'keydown', 'focusin'].forEach(function (type) {
        list.addEventListener(type, done, { passive: true });
    });
    // After `toc.js`'s own handler, which was added first, has put the page's headings in.
    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', again);
    } else {
        again();
    }
    if (watch) {
        watch.observe(list);
        Array.from(list.children).forEach(function (child) { watch.observe(child); });
    }
    const loaded = new Promise(function (resolve) {
        if (document.readyState === 'complete') resolve();
        else window.addEventListener('load', resolve, { once: true });
    });
    // The section being read, which `toc.js` marks in the list as the page scrolls. Each time
    // another is marked, its entry is brought clear of the list's faded edges, with an entry's
    // room to spare, so the last sections of a page don't end up under the fade or past the
    // list's end. A list that changes size keeps it clear too. Once the reader moves the list
    // it stays where they put it until another section is marked.
    let marked = null;
    let moved = false;
    const ROOM_PX = 48;
    const keep = function () {
        if (!marked || list.clientHeight === 0) return;
        const shown = view();
        const f = fade();
        const top = shown.top + f.top;
        const bottom = shown.bottom - f.bottom;
        const box = marked.getBoundingClientRect();
        if (box.height === 0 || (box.top >= top && box.bottom <= bottom)) return;
        const room = Math.min(ROOM_PX, Math.max(0, (bottom - top - box.height) / 2));
        if (box.bottom > bottom) list.scrollTop += box.bottom - bottom + room;
        else list.scrollTop -= top - box.top + room;
        trimmed = -1;
        trim();
        // Moving a tall entry out from under the top fade can take more than the room left.
        const over = marked.getBoundingClientRect().bottom - bottom;
        if (over > 0) list.scrollTop += over;
        trimmed = list.scrollTop;
    };
    const mark = function () {
        const entry = list.querySelector('a.current-header');
        if (!entry || entry === marked) return;
        marked = entry;
        moved = false;
        keep();
    };
    ['wheel', 'touchstart', 'pointerdown', 'keydown', 'focusin'].forEach(function (type) {
        list.addEventListener(type, function () { moved = true; }, { passive: true });
    });
    Promise.all([loaded, document.fonts ? document.fonts.ready : null]).then(function () {
        const untouched = loading;
        again();
        done();
        // A page opened at a section has its entry brought clear now. A list the reader has
        // already moved, or clicked to come here, waits for another section.
        if (untouched && !(clicked && !location.hash)) mark();
        else {
            marked = list.querySelector('a.current-header');
            moved = true;
        }
        // `toc.js` takes the mark off and puts it back at every scroll, so this is called often
        // and measures only when another entry is marked.
        if (window.MutationObserver) {
            new MutationObserver(mark).observe(list, { subtree: true, attributeFilter: ['class'] });
        }
        if (window.ResizeObserver) {
            new ResizeObserver(function () { if (!moved) keep(); }).observe(list);
        }
    });
    window.matchMedia('(min-width: 960px)').addEventListener('change', function () {
        // The switch moves the list's box but not its scroll: trim this position afresh.
        trimmed = -1;
        if (loading) again();
        else trim();
    });
})();

// The first Tab on a long page (#504). A page opened with no fragment has no sequential focus
// navigation starting point (HTML Standard, *Focus*), so the browser's first Tab tests the
// document's elements for focus one by one before it moves: about 6,200 layout checks on
// `physics/aero.html`, a quarter of a second on a phone, which the page check's vitals measured as
// the page's slowest input. A click sets the starting point, and so do a fragment, a link to a
// passage of text (whose words `location.hash` doesn't show) and find in page, which also scroll
// or select. So only while none can have, with no click, no fragment, the page at its top and
// nothing selected, the first plain Tab focuses the body and lets it go first, which sets the
// starting point at the top. The Tab then lands on the first control, as it would have, without
// the walk (a positive `tabindex` would change that; the site has none, and the page check's
// vitals would catch one). Shift+Tab and every other Tab keep the browser's own starting point.
(function () {
    let started = false;
    addEventListener('pointerdown', function () { started = true; }, { capture: true, once: true });
    addEventListener('keydown', function (event) {
        if (started || event.key !== 'Tab') return;
        started = true;
        if (event.shiftKey || event.altKey || event.ctrlKey || event.metaKey) return;
        if (location.hash || document.activeElement !== document.body) return;
        const selection = window.getSelection();
        if (window.scrollY !== 0 || (selection && !selection.isCollapsed)) return;
        const body = document.body;
        body.tabIndex = -1;
        body.focus({ preventScroll: true });
        body.blur();
        body.removeAttribute('tabindex');
    }, { capture: true });
})();

// A table too wide for its column (#498, ADR-297): rather than scroll sideways and hide its last
// columns, its rows stack, each cell labeled by a copy of its column's head (`hpr.css`). The copies
// stay hidden while the table fits. A table is measured only when its part is laid out, since
// measuring one in a part that skips its layout off screen would lay that part out: those in
// view as the script runs, before the page is first drawn, so nothing on the first screen moves,
// and the rest as a resize observer sees them laid out. It watches an empty ruler at the top of
// each table's box, as wide as the box and never taller, so stacking, which only makes the box
// taller, can't set it off again within the frame. One stacked stands again once its box is as
// wide as it was; each font's arrival measures again what is laid out. A link in a head is copied
// as its text, so a row adds no stop for the keyboard.
(function () {
    const STACKED = 'fs-stacked';
    function label(table) {
        const head = table.tHead && table.tHead.rows[0];
        if (!head || table.dataset.fsLabeled) return;
        table.dataset.fsLabeled = '1';
        for (const body of table.tBodies) {
            for (const row of body.rows) {
                Array.from(row.cells).forEach(function (cell, i) {
                    const value = document.createElement('span');
                    value.className = 'fs-cell';
                    while (cell.firstChild) value.appendChild(cell.firstChild);
                    const name = head.cells[i];
                    if (name && name.textContent.trim()) {
                        const copy = document.createElement('span');
                        copy.className = 'fs-head';
                        for (const node of name.childNodes) copy.appendChild(node.cloneNode(true));
                        for (const link of copy.querySelectorAll('a')) link.replaceWith(...link.childNodes);
                        cell.appendChild(copy);
                    }
                    cell.appendChild(value);
                });
            }
        }
    }
    function laidOut(box) {
        return !box.checkVisibility || box.checkVisibility({ contentVisibilityAuto: true });
    }
    function settle(box) {
        if (!box.isConnected) return;
        if (box.classList.contains(STACKED)) {
            if (box.clientWidth + 0.5 < Number(box.dataset.fsWide)) return;
            box.classList.remove(STACKED);
        }
        if (box.scrollWidth <= box.clientWidth + 0.5) return;
        box.dataset.fsWide = String(box.scrollWidth);
        const table = box.querySelector('table');
        if (table) label(table);
        box.classList.add(STACKED);
    }
    const boxes = Array.from(document.querySelectorAll('main .table-wrapper'));
    if (!boxes.length || !window.ResizeObserver) return;
    const watch = new ResizeObserver(function (entries) {
        for (const entry of entries) settle(entry.target.parentElement);
    });
    for (const box of boxes) {
        const ruler = document.createElement('div');
        ruler.className = 'fs-ruler';
        box.insertBefore(ruler, box.firstChild);
        if (laidOut(box)) settle(box);
        watch.observe(ruler);
    }
    if (document.fonts) {
        const again = function () { boxes.filter(laidOut).forEach(settle); };
        document.fonts.ready.then(again);
        document.fonts.addEventListener('loadingdone', again);
    }
})();

// A figure shown smaller than drawn (#1698, ADR-394). A figure wider than its column shrinks to
// fit, and its words with it; mdBook's zoom, a checkbox in the figure's label, shows a copy over
// the page, which `hpr.css` keeps at its size in a box that scrolls. A figure that is shown
// smaller than drawn gets a class here, and `hpr.css` then says so under it and how to open it:
// only a script can compare the width an image is drawn at with the width it is shown at. The
// class follows the figure's width, by an observer on the image, and its loading. While a figure
// is open the arrow keys move it, Page Up and Page Down by most of a window, and Escape closes
// it: the keyboard's focus stays on the checkbox, outside the box that scrolls, so the arrows
// would otherwise move the page under it, and mdBook's script would turn the page on Left and
// Right, so a key taken here goes no further. Opening a figure gives its checkbox the focus, as a
// click on a label doesn't in every browser. An open figure larger than its box gets a second class,
// and the bar `hpr.css` draws over an open figure then says that it scrolls. The page check opens
// every shrunk figure at every width and fails one that isn't shown as drawn, can't be scrolled
// to its edges, has its corner covered, lets an arrow key through to the page, has no such
// words under it, or with the sidebar opened over it leaves the window or has its corner covered.
(function () {
    const SHRUNK = 'fs-shrunk';
    const PANS = 'fs-pans';
    const STEP_PX = 40;
    function laidOut(box) {
        return !box.checkVisibility || box.checkVisibility({ contentVisibilityAuto: true });
    }
    function settle(label, img) {
        if (!img.isConnected || !laidOut(img) || !(img.naturalWidth > 0) || !(img.clientWidth > 0)) return;
        // The page check's own rule for a figure shown smaller than drawn, to half a pixel.
        label.classList.toggle(SHRUNK, img.getBoundingClientRect().width < img.naturalWidth - 0.5);
    }
    const labels = Array.from(document.querySelectorAll('main label.checkbox-label'));
    // An open figure that doesn't fit its box: the bar over it then says that it scrolls.
    function pans(label, wrapper) {
        label.classList.toggle(PANS, wrapper.scrollWidth > wrapper.clientWidth + 1
            || wrapper.scrollHeight > wrapper.clientHeight + 1);
    }
    const watch = window.ResizeObserver ? new ResizeObserver(function (entries) {
        for (const entry of entries) {
            const label = entry.target.parentElement;
            if (entry.target.tagName === 'IMG') settle(label, entry.target);
            else pans(label, entry.target);
        }
    }) : null;
    for (const label of labels) {
        const box = label.querySelector(':scope > input.checkbox-img');
        const img = label.querySelector(':scope > img');
        const wrapper = label.querySelector(':scope > .img-wrapper');
        if (!box || !img || !wrapper) continue;
        settle(label, img);
        img.addEventListener('load', function () { settle(label, img); });
        if (watch) { watch.observe(img); watch.observe(wrapper); }
        box.addEventListener('change', function () {
            // A click on a label doesn't give its checkbox the focus in every browser, and the
            // keys below are read from the checkbox.
            if (box.checked) box.focus({ preventScroll: true });
            pans(label, wrapper);
        });
        box.addEventListener('keydown', function (event) {
            if (!box.checked || event.altKey || event.ctrlKey || event.metaKey) return;
            const page = Math.max(STEP_PX, wrapper.clientHeight - STEP_PX);
            const move = {
                ArrowLeft: [-STEP_PX, 0], ArrowRight: [STEP_PX, 0],
                ArrowUp: [0, -STEP_PX], ArrowDown: [0, STEP_PX],
                PageUp: [0, -page], PageDown: [0, page],
            }[event.key];
            if (event.key === 'Escape') box.checked = false;
            else if (move) wrapper.scrollBy(move[0], move[1]);
            else return;
            // mdBook's own script reads the arrows on the document and turns the page on Left
            // and Right: a key that moved or closed the figure goes no further.
            event.preventDefault();
            event.stopPropagation();
        });
    }
})();
