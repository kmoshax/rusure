import type { Point } from "./types";

/** The robot's shape, the same numbers the firmware keeps (plot::calibration::Area). All in mm except `k`. */
export interface Geometry {
  /** distance between the two servo axes */
  l1: number;
  /** servo-to-elbow arm */
  l2: number;
  /** elbow-to-pen link */
  l3: number;
  /** how far in front of the servos the drawing starts */
  y0: number;
  /** drawing size: 1 = the full 74 x 90 mm page */
  k: number;
}

export const DEFAULT_GEOMETRY: Geometry = { l1: 25.8, l2: 60, l3: 75, y0: 63, k: 0.64 };

/** Allowed values, the same as the firmware (plot::calibration). */
export const LIMITS: Record<keyof Geometry, readonly [number, number]> = {
  l1: [0, 80],
  l2: [20, 150],
  l3: [20, 150],
  y0: [20, 150],
  k: [0.3, 1],
};

export const PAGE_W = 74;
export const PAGE_H = 90;
/** Same margin as the firmware: both servos must stay this far from their 0 and 180 degree stops. */
const REACH_MARGIN_DEG = 5;
const REACH_GRID = 20;
const DEG = 180 / Math.PI;

export const toArray = (g: Geometry) => new Float32Array([g.l1, g.l2, g.l3, g.y0, g.k]);

// The math below mirrors crates/plot/src/machine.rs, so the dialog and the 3D view agree with the robot.

/** Page mm (u away from the robot, v across) -> robot frame (x across, y away from the servos). */
export const pageToRobot = (g: Geometry, u: number, v: number): Point => [g.k * v - (PAGE_H * g.k) / 2, g.y0 + g.k * u];
export const robotToPage = (g: Geometry, x: number, y: number): Point => [(y - g.y0) / g.k, x / g.k + PAGE_H / 2];

/** Servo angles (left, right) in degrees for a robot point, or null if the arms cannot get there. */
export function ik(g: Geometry, px: number, py: number): [number, number] | null {
  const x = -px, y = py;
  const x1 = x + g.l1 / 2, x2 = x - g.l1 / 2;
  const d1 = Math.hypot(x1, y), d2 = Math.hypot(x2, y);
  const outOfSpan = (d: number) => d > g.l2 + g.l3 || d < Math.abs(g.l2 - g.l3) || d < 1e-6;
  if (outOfSpan(d1) || outOfSpan(d2)) return null;
  const elbow = (d: number) => Math.acos((g.l2 * g.l2 + d * d - g.l3 * g.l3) / (2 * g.l2 * d));
  const left = (elbow(d1) - Math.atan2(x1, y)) * DEG;
  const right = 180 - (Math.atan2(x2, y) + elbow(d2)) * DEG;
  if (!(left >= 0 && left <= 180 && right >= 0 && right <= 180)) return null;
  return [left, right];
}

/** Elbow positions in the robot frame for servo angles in degrees. */
export function elbows(g: Geometry, left: number, right: number): [Point, Point] {
  const l = left / DEG, r = right / DEG;
  return [[g.l1 / 2 + g.l2 * Math.sin(l), g.l2 * Math.cos(l)], [-(g.l1 / 2 + g.l2 * Math.sin(r)), -g.l2 * Math.cos(r)]];
}

/** Where the pen really is for servo angles in degrees (the far crossing of the two forearms). */
export function fk(g: Geometry, left: number, right: number): Point {
  const [a, b] = elbows(g, left, right);
  const d = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const mid: Point = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const h = Math.sqrt(Math.max(0, g.l3 * g.l3 - (d * d) / 4));
  const nx = -(b[1] - a[1]) / d, ny = (b[0] - a[0]) / d;
  const p: Point = [mid[0] + nx * h, mid[1] + ny * h], q: Point = [mid[0] - nx * h, mid[1] - ny * h];
  return p[1] > q[1] ? p : q;
}

/** Same check as the firmware: every point of the drawing reachable, servos away from their stops. */
export function reachable(g: Geometry): boolean {
  const inside = (value: number, [min, max]: readonly [number, number]) => value >= min && value <= max;
  if (!(Object.keys(LIMITS) as (keyof Geometry)[]).every((key) => inside(g[key], LIMITS[key]))) return false;
  const low = REACH_MARGIN_DEG, high = 180 - REACH_MARGIN_DEG;
  for (let i = 0; i <= REACH_GRID; i++) {
    for (let j = 0; j <= REACH_GRID; j++) {
      const angles = ik(g, ...pageToRobot(g, (PAGE_W * i) / REACH_GRID, (PAGE_H * j) / REACH_GRID));
      if (!angles || angles.some((a) => a < low || a > high)) return false;
    }
  }
  return true;
}

/** Where the pen rests: the near edge of the drawing, like the firmware. */
export const parkPoint = (g: Geometry): Point => [0, g.y0];
