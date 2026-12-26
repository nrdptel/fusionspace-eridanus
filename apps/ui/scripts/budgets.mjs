// ADR-456's launch times, as ADR-465 decision 11 holds them. A user is promised an apogee 10 s after
// a first launch and 2 s after a later one. Where a machine is slower than that, the promise is
// reported as missed, and the launch passes only if the wait is shown to be the system's: the app
// adds little to what a window with nothing in it takes there, and neither limit is passed.
export const FIRST_MS = 10_000;
export const LATER_MS = 2_000;
/** What the app may add to a blank window's time, by their medians, on every machine that has one. */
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
    if (own <= FIRST_PAGE_MS && first.apogee <= FIRST_LIMIT_MS) {
      missed.push(`${what}: ${first.page} ms passed before its page began, and ${own} after`);
    } else {
      failures.push(what);
    }
  }
  const app = median(later);
  const empty = blank.length > 0 ? median(blank) : null;
  if (empty !== null && !(app - empty <= ADDED_MS)) {
    failures.push(`the app took ${app} ms and a blank window ${empty}: it may add ${ADDED_MS}`);
  }
  if (!(app <= LATER_MS)) {
    const what = `launches after the first showed an apogee after ${app} ms, over their ${LATER_MS}`;
    if (empty !== null && app <= LATER_LIMIT_MS) missed.push(`${what}: a blank window took ${empty}`);
    else failures.push(what);
  }
  return { failures, missed };
}
