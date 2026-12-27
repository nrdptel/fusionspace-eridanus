// ADR-456's launch times, as ADR-465 decision 11 holds them. A user is promised an apogee 10 s after
// a first launch and 2 s after a later one. Where a machine is slower than that, the promise is
// reported as missed, and passes only within the limits here. A later launch must add little to what
// a window with nothing in it takes there. A first launch has no such window to be held to, so all
// that is shown is that the wait came before the app's page began: it may still be the app's own.
//
// Each limit lies above the slowest such time on a Mac or Windows when it was set: 0.8 s added, 1.1 s
// from the page's start on a first launch, a median of 2.7 s, and a first launch of 30.3 s.
export const FIRST_MS = 10_000;
export const LATER_MS = 2_000;
/**
 * What the app may add to the blank window timed right after a launch: the median of the five
 * differences, on every machine that has such windows.
 */
export const ADDED_MS = 1_000;
/** What a first launch may take from the start of its page, which is when the app's own page runs. */
export const FIRST_PAGE_MS = 2_000;
export const FIRST_LIMIT_MS = 60_000;
export const LATER_LIMIT_MS = 4_000;

/** The middle one of an odd count of times. */
export const median = (times) => [...times].sort((a, b) => a - b)[(times.length - 1) / 2];

/**
 * Judges the launches of one machine, in milliseconds from before each program was started. No time
 * is `Infinity`. `first` has when its apogee showed and when its page began, `later` the five apogees
 * after it, and `blank` the blank window's times beside them, or nothing where none was timed.
 */
export function judge({ first, later, blank }) {
  const failures = [];
  const missed = [];
  if (!(first.apogee <= FIRST_MS)) {
    const own = first.apogee - first.page;
    const what = `the first launch showed an apogee after ${first.apogee} ms, over its ${FIRST_MS}`;
    // A page that gave no time of its own is no excuse.
    if (own >= 0 && own <= FIRST_PAGE_MS && first.apogee <= FIRST_LIMIT_MS) {
      missed.push(`${what}: ${first.page} ms passed before its page began, and ${own} after`);
    } else {
      failures.push(what);
    }
  }
  const app = median(later);
  const empty = blank.length > 0 ? median(blank) : null;
  // Each launch against the blank window right after it. A machine that speeds up halfway can move
  // the two medians apart with no change in the app: 1805 and 612 ms on one of CI's Macs, where the
  // app added 307. A launch or a window that gave no time counts as over the limit.
  const added = median(blank.map((ms, i) => (Number.isFinite(ms) ? later[i] - ms : Infinity)));
  if (empty !== null && !(added <= ADDED_MS)) {
    failures.push(`the app added ${added} ms to the blank window beside it: it may add ${ADDED_MS}`);
  }
  if (!(app <= LATER_MS)) {
    const what = `launches after the first showed an apogee after ${app} ms, over their ${LATER_MS}`;
    if (empty !== null && app <= LATER_LIMIT_MS) missed.push(`${what}: a blank window took ${empty}`);
    else failures.push(what);
  }
  return { failures, missed };
}
