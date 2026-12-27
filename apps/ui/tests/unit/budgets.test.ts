import { expect, test } from 'vitest';
// @ts-expect-error -- a build script, with no types of its own.
import { judge } from '../../scripts/budgets.mjs';

const quick = { apogee: 900, page: 500 };
const all = (ms: number) => [ms, ms, ms, ms, ms];

test('a launch inside its times is neither missed nor failed', () => {
  const nothing = { failures: [], missed: [] };
  expect(judge({ first: quick, later: all(400), blank: all(300) })).toEqual(nothing);
  expect(judge({ first: { apogee: 10_000, page: 9_000 }, later: all(2_000), blank: [] })).toEqual(nothing);
});

test('a slow machine’s miss is reported, and passes only beside a blank window as slow', () => {
  const slow = judge({ first: quick, later: [2_126, 2_137, 2_179, 2_312, 2_359], blank: all(1_500) });
  expect(slow.failures).toEqual([]);
  expect(slow.missed.join()).toContain('2179 ms, over their 2000: a blank window took 1500');
  // The same times with no blank window to show the wait is the system's.
  expect(judge({ first: quick, later: all(2_179), blank: [] }).failures).toHaveLength(1);
  // Past the limit no machine excuses.
  expect(judge({ first: quick, later: all(4_001), blank: all(3_900) }).failures).toHaveLength(1);
});

test('time the app itself adds fails on any machine, a quick one too', () => {
  expect(judge({ first: quick, later: all(1_400), blank: all(300) }).failures).toHaveLength(1);
  expect(judge({ first: quick, later: all(1_300), blank: all(300) }).failures).toEqual([]);
});

test('a machine that changes speed halfway is judged launch by launch', () => {
  // CI's Mac on 2026-12-26: the medians were 1193 ms apart, and the app added 307.
  const sped = { later: [1_805, 2_769, 1_992, 688, 855], blank: [1_583, 1_707, 612, 522, 548] };
  expect(judge({ first: quick, ...sped })).toEqual({ failures: [], missed: [] });
  // An app that adds 1.15 s or more to four of five fails, though the medians here are the same.
  const slowed = { later: [1_600, 1_650, 1_700, 2_900, 2_900], blank: [450, 500, 1_700, 1_700, 1_700] };
  expect(judge({ first: quick, ...slowed }).failures.join()).toContain('added 1150 ms');
});

test('a first launch may wait for the system, and not for the app’s own page', () => {
  const first = (apogee: number, page: number) =>
    judge({ first: { apogee, page }, later: all(400), blank: [] });
  expect(first(30_264, 29_924).failures).toEqual([]);
  expect(first(30_264, 29_924).missed.join()).toContain('29924 ms passed before its page began');
  expect(first(12_100, 10_000).failures).toHaveLength(1);
  expect(first(45_000, Number.POSITIVE_INFINITY).failures).toHaveLength(1);
  expect(first(60_001, 59_900).failures).toHaveLength(1);
});

test('a launch that gave no apogee fails, whatever the blank window took', () => {
  const none = Number.POSITIVE_INFINITY;
  expect(judge({ first: { apogee: none, page: none }, later: all(400), blank: [] }).failures).toHaveLength(1);
  expect(judge({ first: quick, later: [400, 400, none, none, none], blank: all(none) }).failures).not.toEqual([]);
  // One lost launch of the five fails in `self-test.mjs`; the median here holds.
  expect(judge({ first: quick, later: [400, 400, 400, 400, none], blank: [] }).failures).toEqual([]);
});
