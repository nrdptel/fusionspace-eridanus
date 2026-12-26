import { expect, test } from 'vitest';
import type { DrawnPart, Drawing, Shape } from '../../src/engine/types';
import { side } from '../../src/side';

const HERE = { offset_m: [0, 0] as [number, number], aft_m: 0, roll_rad: 0 };

function part(id: string, shape: Shape, more: Partial<DrawnPart> = {}): DrawnPart {
  return {
    id,
    name: id,
    kind: id,
    depth: 1,
    fore_station_m: 0,
    length_m: 1,
    inside: false,
    shape,
    places: [HERE],
    facts: [],
    ...more,
  };
}
const drawing = (...parts: DrawnPart[]): Drawing => ({
  length_m: 1,
  reference_diameter_m: 0.1,
  liftoff_mass_kg: 1,
  parts,
});
const tube = part('tube', { is: 'turned', profile_m: [[0, 0.05], [1, 0.05]] });
const fins = (angles_rad: number[], more: Partial<DrawnPart> = {}) =>
  part(
    'fins',
    {
      is: 'fins',
      angles_rad,
      thickness_m: 0.003,
      cant_rad: 0,
      root_middle_m: 0.9,
      outline_m: [[0.8, 0.05], [0.9, 0.15], [1, 0.05]],
    },
    more,
  );
const tops = (outlines: { points: [number, number][] }[]) =>
  outlines.map(({ points }) => Math.max(...points.map(([, up]) => up)));

test('a fin along +x stands its whole span up, and its turned ones stand shorter', () => {
  const third = (2 * Math.PI) / 3;
  const { outlines, box } = side(drawing(fins([0, third, 2 * third])));
  const up = outlines.map(({ points }) => points[1]![1]);
  expect(Math.max(...up)).toBeCloseTo(0.15, 12);
  // cos 120° is a half, and both of the others hang down by it.
  expect(up.filter((x) => Math.abs(x + 0.075) < 1e-12)).toHaveLength(2);
  expect(box).toEqual([0.8, expect.closeTo(-0.075, 12), 1, expect.closeTo(0.15, 12)]);
});

test('the body hides a fin behind it, and one in front hides the body', () => {
  // The view looks along +y, so a fin at +90° is on the far side and one at −90° on the near.
  const far = side(drawing(tube, fins([Math.PI / 2]))).outlines.map(({ part }) => part);
  const near = side(drawing(tube, fins([-Math.PI / 2]))).outlines.map(({ part }) => part);
  expect(far).toEqual(['fins', 'tube']);
  expect(near).toEqual(['tube', 'fins']);
  // Seen edge on, it has no height of its own.
  const [fin] = side(drawing(fins([Math.PI / 2]))).outlines;
  expect(Math.max(...fin!.points.map(([, up]) => Math.abs(up)))).toBeLessThan(1e-12);
});

test('what is inside is drawn over the tube, dashed, and under a near fin', () => {
  const motor = part('motor', { is: 'turned', profile_m: [[0.7, 0.02], [1, 0.02]] }, { inside: true });
  const { outlines } = side(drawing(motor, fins([-1]), tube));
  expect(outlines.map(({ part }) => part)).toEqual(['tube', 'motor', 'fins']);
  expect(outlines.map(({ inside }) => inside)).toEqual([false, true, false]);
});

test('a copy is moved across the axis, turned and set back along it', () => {
  const pods = part('pod', { is: 'turned', profile_m: [[0.5, 0.01], [0.6, 0.01]] }, {
    places: [
      { offset_m: [0.1, 0], aft_m: 0, roll_rad: 0 },
      { offset_m: [-0.1, 0], aft_m: 0.2, roll_rad: 0 },
    ],
  });
  const { outlines, box } = side(drawing(pods));
  expect(tops(outlines).sort()).toEqual([expect.closeTo(-0.09, 12), expect.closeTo(0.11, 12)]);
  expect(box[0]).toBeCloseTo(0.5, 12);
  expect(box[2]).toBeCloseTo(0.8, 12);
  // A pod turned a quarter takes its fins with it.
  const turned = fins([0], { places: [{ offset_m: [0, 0], aft_m: 0, roll_rad: Math.PI }] });
  expect(tops(side(drawing(turned)).outlines)[0]).toBeCloseTo(-0.05, 12);
});

test('a rail button is a disc from its end and a box from its side', () => {
  const button = (angle_rad: number) =>
    side(
      drawing(
        part('button', {
          is: 'post',
          station_m: 0.5,
          diameter_m: 0.01,
          foot_m: 0.05,
          height_m: 0.008,
          angle_rad,
        }),
      ),
    ).box;
  const [, low, , high] = button(0);
  expect([low, high]).toEqual([expect.closeTo(0.05, 12), expect.closeTo(0.058, 12)]);
  const end = button(-Math.PI / 2);
  expect(end[3] - end[1]).toBeCloseTo(0.01, 12);
  expect(end[2] - end[0]).toBeCloseTo(0.01, 12);
});
