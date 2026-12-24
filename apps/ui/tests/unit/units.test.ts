import { expect, test } from 'vitest';
import { fixed, height, length, line, margin, mass, quantity, railSpeed, range, topSpeed, wind } from '../../src/units';

test('the margin and the rail’s speed round down, so neither reads as meeting a rule it misses', () => {
  // `crates/hpr-cli/src/units.rs` pins the same three values for the command line (#1223).
  expect(margin(0.996).value).toBe('0.99');
  expect(railSpeed(15.09, 'metric').value).toBe('15.0');
  expect(railSpeed(15.09, 'us').value).toBe('49');
  // A value stored a hair under its own is still itself.
  expect(margin(1.6999999999999997).value).toBe('1.70');
  expect(margin(-0.996).value).toBe('-1.00');
});

test('a range rounds outward', () => {
  expect(range(239.14, 441.86, 'metric')).toBe('239–442\u00a0m');
  expect(range(239.14, 441.86, 'us')).toBe('784–1,450\u00a0ft');
  // Both edges the same height still hold it.
  expect(range(100.5, 100.5, 'metric')).toBe('100–101\u00a0m');
});

test('a top speed rounds up, since fins are judged by it', () => {
  // `crates/hpr-cli/src/units.rs`'s `speed_up`, and #2041.
  expect(line(topSpeed(285.62, 'metric'))).toBe('285.7\u00a0m/s');
  expect(line(topSpeed(285.62, 'us'))).toBe('938\u00a0ft/s');
  // A value stored a hair over its own is still itself.
  expect(topSpeed(285.6 + 1e-10, 'metric').value).toBe('285.6');
});

test('heights and winds go to the nearest', () => {
  expect(line(height(1064.97, 'metric'))).toBe('1,065\u00a0m AGL');
  expect(line(height(1064.97, 'us'))).toBe('3,494\u00a0ft AGL');
  expect(line(wind(4.2, 'us'))).toBe('9.4\u00a0mph');
  expect(line(wind(4.2, 'metric'))).toBe('4.2\u00a0m/s');
  expect(fixed(-0.004, 2)).toBe('0.00');
  // A file's mistake still has room.
  expect(fixed(999_999_999, 0)).toBe('999,999,999');
  expect(fixed(1e303, 2)).toBe('1.00e+303');
  expect(fixed(-1e9, 0)).toBe('-1.00e+9');
});

test('small things keep their figures', () => {
  expect(line(length(0.0012, 'us'))).toBe('0.047\u00a0in');
  expect(line(length(0.0012, 'metric'))).toBe('1.2\u00a0mm');
  expect(line(length(0.9, 'us'))).toBe('35.43\u00a0in');
  expect(line(mass(0.012, 'us'))).toBe('0.42\u00a0oz');
  expect(line(mass(1.5, 'metric'))).toBe('1.500\u00a0kg');
  expect(line(quantity({ is: 'areal_density', value: 0.067 }, 'us'))).toBe('67.0\u00a0g/m²');
  expect(line(quantity({ is: 'count', value: 3 }, 'us'))).toBe('3');
  expect(line(quantity({ is: 'text', value: 'Balsa' }, 'us'))).toBe('Balsa');
});
