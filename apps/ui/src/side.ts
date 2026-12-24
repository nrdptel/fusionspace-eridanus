// The side view: the engine's shapes projected onto a plane, with no size worked out here.
//
// It looks along the body's +y axis with +x up and the nose to the left, so what is at a negative
// y is nearer. Stations run to the right. Every part is a true projection: a fin turned toward the
// viewer looks as short as it would from there, and one behind the body is hidden by it.
import type { DrawnPart, Drawing, Place, Post } from './engine/types';

/** A point as `[station, up]`, m. */
export type Point = [number, number];

/** One outline to draw, still in meters. */
export interface Outline {
  part: string;
  points: Point[];
  /** Whether it closes on itself. */
  closed: boolean;
  /** Dashed, inside the body. */
  inside: boolean;
}

interface Layered extends Outline {
  layer: number;
  depth: number;
}

export interface Side {
  outlines: Outline[];
  /** The box around everything drawn: `[fore, down, aft, up]`, m. */
  box: [number, number, number, number];
}

const ARC_STEPS = 16;
/** Closer to the axis than this is on it, m. */
const ON_AXIS_M = 1e-6;

export function side(drawing: Drawing): Side {
  const outlines = drawing.parts.flatMap((part) => part.places.flatMap((at) => project(part, at)));
  // Far to near: behind the body, the bodies, what is inside them, then what is in front.
  outlines.sort((a, b) => a.layer - b.layer || b.depth - a.depth);
  const box: Side['box'] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const { points } of outlines) {
    for (const [station, up] of points) {
      box[0] = Math.min(box[0], station);
      box[1] = Math.min(box[1], up);
      box[2] = Math.max(box[2], station);
      box[3] = Math.max(box[3], up);
    }
  }
  return { outlines: outlines.map(({ layer: _, depth: __, ...outline }) => outline), box };
}

function project(part: DrawnPart, at: Place): Layered[] {
  const [up, away] = at.offset_m;
  const outline = (points: Point[], depth: number, layer: number, closed = true): Layered => ({
    part: part.id,
    points: points.map(([station, x]) => [station + at.aft_m, x]),
    closed,
    inside: part.inside,
    depth,
    layer: part.inside ? 2 : layer,
  });
  // A body off the axis, such as a pod, stands behind the airframe or in front of it.
  const layerOf = (depth: number) => (Math.abs(depth) < ON_AXIS_M ? 1 : depth > 0 ? 0 : 3);
  const { shape } = part;
  switch (shape.is) {
    case 'nothing':
      return [];
    case 'turned': {
      const top = shape.profile_m.map(([s, r]): Point => [s!, up + r!]);
      const bottom = shape.profile_m.map(([s, r]): Point => [s!, up - r!]).reverse();
      return [outline([...top, ...bottom], away, layerOf(away))];
    }
    case 'fins':
      return shape.angles_rad.map((angle) => {
        const turned = angle + at.roll_rad;
        const out = Math.max(...shape.outline_m.map(([, h]) => h!));
        const depth = away + (out / 2) * Math.sin(turned);
        const points = shape.outline_m.map(([s, h]): Point => [s!, up + h! * Math.cos(turned)]);
        // A fin square to the view has its root on the body's edge: in front of nothing.
        return outline(points, depth, layerOf(Math.abs(Math.sin(turned)) < 1e-9 ? away : depth));
      });
    case 'post': {
      const depth = away + shape.foot_m * Math.sin(shape.angle_rad + at.roll_rad);
      return [outline(post(shape, up, shape.angle_rad + at.roll_rad), depth, layerOf(depth))];
    }
  }
}

/** A round post from the side: two edges between the ovals of its foot and its top. */
function post(shape: Post, up: number, angle: number): Point[] {
  const radius = shape.diameter_m / 2;
  const ends = [shape.foot_m, shape.foot_m + shape.height_m].map((r) => up + r * Math.cos(angle));
  const [low, high] = [Math.min(...ends), Math.max(...ends)];
  const bulge = radius * Math.abs(Math.sin(angle));
  const arc = (from: number, middle: number): Point[] =>
    Array.from({ length: ARC_STEPS + 1 }, (_, index) => {
      const turn = from + (Math.PI * index) / ARC_STEPS;
      return [shape.station_m - radius * Math.cos(turn), middle + bulge * Math.sin(turn)];
    });
  return [...arc(0, high), ...arc(Math.PI, low)];
}
