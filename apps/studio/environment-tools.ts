import type { Pointer, Tool } from "@telperion/render/rust-stage";
import {
  groundPoint,
  planePoint,
  type EnvironmentPick,
  type Obstacle,
  type Point,
  type Ray,
  type WoodHit,
} from "@telperion/render/environment";
import { place, reachOf, type Shape } from "./environment";

/* ------------------------------------------------------------------ *
 * WHAT A PRESS ON THE CANVAS DOES WHILE THE SCENE IS EDITED
 *
 * Three tools the stage hands a plain press to: placing a new obstacle,
 * moving one that stands, and choosing where a cut goes. Each shows what
 * it is doing through the preview alone and reports one finished edit;
 * nothing here grows a tree. A press a tool leaves moves the camera.
 * ------------------------------------------------------------------ */

/** What the tools ask of the canvas: the stage's own ray and pick. */
export interface Canvas {
  ray(at: Pointer): Ray;
  pickEnvironment(at: Pointer): EnvironmentPick | null;
}

/** A drag shorter than this, in metres, is a tap. */
const MOVED = 0.01;

const round = (value: number) => Math.round(value * 100) / 100;

/** A new obstacle follows the pointer over the ground as a ghost and is
 *  placed where the press lifts. */
export function placing(canvas: Canvas, shape: Shape, taken: () => readonly Obstacle[],
  show: (ghost: Obstacle | null) => void, done: (placed: Obstacle) => void): Tool {
  const at = (pointer: Pointer) => {
    const ground = groundPoint(canvas.ray(pointer));
    return ground && place(shape, ground, taken());
  };
  return {
    down: (pointer) => { show(at(pointer)); return true; },
    move: (pointer) => show(at(pointer)),
    up: (pointer) => {
      const placed = at(pointer);
      show(null);
      if (placed) done(placed);
    },
    cancel: () => show(null),
  };
}

/** The obstacle with its centre carried by a drag from where the press
 *  met it: over the ground by its body, up and down by its handle. */
export function carried(o: Obstacle, pick: EnvironmentPick, ray: Ray): Obstacle | null {
  if (pick.part === "body") {
    const to = planePoint(ray, pick.point, [0, 1, 0]);
    if (!to) return null;
    return { ...o, center: [round(o.center[0] + to[0] - pick.point[0]), o.center[1], round(o.center[2] + to[2] - pick.point[2])] };
  }
  const [x, , z] = ray.direction;
  const flat = Math.hypot(x, z);
  const to = flat > 1e-6 ? planePoint(ray, pick.point, [x / flat, 0, z / flat]) : null;
  if (!to) return null;
  return { ...o, center: [o.center[0], round(o.center[1] + to[1] - pick.point[1]), o.center[2]] };
}

/** A press on an obstacle selects it; dragging carries it in the preview
 *  and reports the one edit when it lifts. A press on nothing is the
 *  camera's. */
export function moving(canvas: Canvas, find: (id: string) => Obstacle | undefined, select: (id: string) => void,
  show: (moved: Obstacle | null) => void, done: (moved: Obstacle) => void): Tool {
  let held: { from: Obstacle; pick: EnvironmentPick; now: Obstacle } | null = null;
  const drop = () => { held = null; show(null); };
  return {
    down: (pointer) => {
      const pick = canvas.pickEnvironment(pointer);
      const from = pick && find(pick.id);
      if (!pick || !from) return false;
      select(pick.id);
      held = { from, pick, now: from };
      return true;
    },
    move: (pointer, pressed) => {
      if (!pressed || !held) return;
      const now = carried(held.from, held.pick, canvas.ray(pointer));
      if (!now) return;
      held.now = now;
      show(now);
    },
    up: () => {
      const last = held;
      drop();
      if (!last) return;
      const far = last.now.center.some((value, k) => Math.abs(value - last.from.center[k]) >= MOVED);
      if (far) done(last.now);
    },
    cancel: drop,
  };
}

const dot = (a: Point, b: Point) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const plus = (a: Point, b: Point, by: number): Point => [a[0] + b[0] * by, a[1] + b[1] * by, a[2] + b[2] * by];

/** Where a ray meets the bark of the wood it hit. The wood's own place is
 *  its middle, which a slanting look sees through the bark at another height. */
function bark({ origin, direction }: Ray, hit: WoodHit): Point {
  const toward = plus([0, 0, 0], direction, 1 / Math.hypot(...direction));
  const gap = Math.hypot(...plus(plus(origin, toward, hit.distance), hit.drawn, -1));
  const across = Math.hypot(...plus(toward, hit.axis, -dot(toward, hit.axis)));
  // Beside the wood, within a finger's reach, and in a look along it, which
  // never crosses its bark, the nearest place stands for it.
  const inside = across < 0.1 ? 0 : Math.sqrt(Math.max(0, hit.radius ** 2 - gap ** 2)) / across;
  return plus(origin, toward, Math.max(0, hit.distance - inside));
}

/** Where a press chose a cut: the wood it met, and for a plane the height
 *  it was dragged to. */
export interface Chosen {
  hit: WoodHit;
  height?: number;
}

/** A press on living wood chooses it. For a branch cut that is the whole
 *  gesture; for a plane the drag then carries the plane's height. A press
 *  beside the tree is the camera's. The choice is shown while the press
 *  is held and kept when it lifts: a press cut short chooses `null`, and
 *  the cut is where it was before. */
export function cutting(canvas: Canvas, plane: boolean, pick: (ray: Ray, reach: number) => WoodHit | null,
  cssHeight: () => number, choose: (chosen: Chosen | null) => void): Tool {
  let held: WoodHit | null = null;
  let from: Point = [0, 0, 0];
  const lifted = (hit: WoodHit, pointer: Pointer): Chosen => {
    const ray = canvas.ray(pointer);
    const flat = Math.hypot(ray.direction[0], ray.direction[2]);
    const to = flat > 1e-6 ? planePoint(ray, from, [ray.direction[0] / flat, 0, ray.direction[2] / flat]) : null;
    return { hit, height: round(Math.max(0.05, to ? to[1] : from[1])) };
  };
  return {
    down: (pointer) => {
      held = pick(canvas.ray(pointer), reachOf(pointer.pointerType, cssHeight()));
      if (!held) return false;
      from = bark(canvas.ray(pointer), held);
      choose(plane ? lifted(held, pointer) : { hit: held });
      return true;
    },
    move: (pointer, pressed) => { if (pressed && held && plane) choose(lifted(held, pointer)); },
    up: () => { held = null; },
    cancel: () => {
      if (held) choose(null);
      held = null;
    },
  };
}
