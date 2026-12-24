// Numbers as they are read: units converted and rounded here and nowhere else.
//
// The rounding is `hpr sim`'s own (`crates/hpr-cli/src/units.rs`): a figure that flatters when it
// reads high, the stability margin and the speed off the rail, is rounded down, so 0.996 calibers
// never shows as 1.00 (#1223). The top speed is rounded up: read low, it flatters a fin's flutter
// margin (#2041). A range's edges go outward. Everything else goes to the nearest.
import type { Quantity } from './engine/types';

export type Units = 'metric' | 'us';

/** A number and its unit, apart, so each can be set in its own type. */
export interface Shown {
  value: string;
  unit: string;
}

const FOOT_M = 0.3048;
const INCH_M = 0.0254;
const POUND_KG = 0.45359237;
const MILE_PER_HOUR_M_S = 0.44704;
const NO_BREAK = '\u00a0';

/**
 * `value` to `decimals` places, thousands apart, and never `-0`. From a billion up, which only a
 * file's mistake reaches, it is a power of ten, `1.00e+300`, so that it has room.
 */
export function fixed(value: number, decimals: number): string {
  if (Math.abs(value) >= 1e9) return value.toExponential(2);
  const text = value.toLocaleString('en-US', {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  });
  return /^-[0.,]+$/.test(text) ? text.slice(1) : text;
}

/** Rounded down; a part in 10⁹ is let go, so a value stored a hair under its own isn't a step low. */
export function down(value: number, decimals: number): number {
  const scale = 10 ** decimals;
  const scaled = value * scale;
  return Math.floor(scaled + Math.abs(scaled) * 1e-9) / scale;
}

/** Rounded up, on the same terms. */
export function up(value: number, decimals: number): number {
  return -down(-value, decimals);
}

/** Text for one line: the number, a space that doesn't break, and the unit. */
export function line({ value, unit }: Shown): string {
  return unit ? `${value}${NO_BREAK}${unit}` : value;
}

/** A height above the ground at the pad. */
export function height(m: number, units: Units): Shown {
  return units === 'us'
    ? { value: fixed(m / FOOT_M, 0), unit: 'ft AGL' }
    : { value: fixed(m, 0), unit: 'm AGL' };
}

/**
 * A range of heights, each edge rounded outward, so the range shown is never narrower than the one
 * found.
 */
export function range(lowM: number, highM: number, units: Units): string {
  const per = units === 'us' ? FOOT_M : 1;
  const low = fixed(Math.floor(lowM / per), 0);
  const high = fixed(Math.ceil(highM / per), 0);
  return `${low}\u2013${high}${NO_BREAK}${units === 'us' ? 'ft' : 'm'}`;
}

/** A distance on the ground, or a rail. */
export function distance(m: number, units: Units, decimals = 1): Shown {
  return units === 'us'
    ? { value: fixed(m / FOOT_M, decimals), unit: 'ft' }
    : { value: fixed(m, decimals), unit: 'm' };
}

/** A part's length or diameter. */
export function length(m: number, units: Units): Shown {
  if (units === 'us') {
    const inches = m / INCH_M;
    return { value: fixed(inches, Math.abs(inches) < 1 ? 3 : 2), unit: 'in' };
  }
  const mm = m * 1000;
  return { value: fixed(mm, Math.abs(mm) < 100 ? 1 : 0), unit: 'mm' };
}

/** A station along the rocket, for a label on the drawing. */
export function station(m: number, units: Units): Shown {
  return units === 'us'
    ? { value: fixed(m / INCH_M, 1), unit: 'in' }
    : { value: fixed(m * 1000, 0), unit: 'mm' };
}

/** The top speed, rounded up. */
export function topSpeed(mPerS: number, units: Units): Shown {
  return units === 'us'
    ? { value: fixed(up(mPerS / FOOT_M, 0), 0), unit: 'ft/s' }
    : { value: fixed(up(mPerS, 1), 1), unit: 'm/s' };
}

/** A wind at the field, in the units it is read in there. */
export function wind(mPerS: number, units: Units): Shown {
  return units === 'us'
    ? { value: fixed(mPerS / MILE_PER_HOUR_M_S, 1), unit: 'mph' }
    : { value: fixed(mPerS, 1), unit: 'm/s' };
}

/** The speed off the rail, rounded down. */
export function railSpeed(mPerS: number, units: Units): Shown {
  return units === 'us'
    ? { value: fixed(down(mPerS / FOOT_M, 0), 0), unit: 'ft/s' }
    : { value: fixed(down(mPerS, 1), 1), unit: 'm/s' };
}

/** A diameter to set beside another: to a tenth of a millimeter, or a hundredth of an inch. */
export function diameter(m: number, units: Units): Shown {
  return units === 'us'
    ? { value: fixed(m / INCH_M, 2), unit: 'in' }
    : { value: fixed(m * 1000, 1), unit: 'mm' };
}

/** A stability margin, rounded down. */
export function margin(calibers: number): Shown {
  return { value: fixed(down(calibers, 2), 2), unit: 'cal' };
}

export function mass(kg: number, units: Units): Shown {
  if (units === 'us') {
    const pounds = kg / POUND_KG;
    return pounds < 1
      ? { value: fixed(pounds * 16, 2), unit: 'oz' }
      : { value: fixed(pounds, 2), unit: 'lb' };
  }
  return kg < 1 ? { value: fixed(kg * 1000, 1), unit: 'g' } : { value: fixed(kg, 3), unit: 'kg' };
}

/** A fact about a part. Densities stay in the SI units makers and design files give them in. */
export function quantity(fact: Quantity, units: Units): Shown {
  switch (fact.is) {
    case 'length':
      return length(fact.value, units);
    case 'mass':
      return mass(fact.value, units);
    case 'angle':
      return { value: fixed((fact.value * 180) / Math.PI, 2), unit: '°' };
    case 'density':
      return { value: fixed(fact.value, 0), unit: 'kg/m³' };
    case 'areal_density':
      return { value: fixed(fact.value * 1000, 1), unit: 'g/m²' };
    case 'line_density':
      return { value: fixed(fact.value * 1000, 2), unit: 'g/m' };
    case 'count':
      return { value: fixed(fact.value, 0), unit: '' };
    case 'text':
      return { value: fact.value, unit: '' };
  }
}
