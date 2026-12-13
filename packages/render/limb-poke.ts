import { eyeOf, type Orbit, type Point } from "./orbit";
import type { Contact, Submitted } from "./render";

export interface Guide {
  x: number;
  y: number;
  radius: number;
  angle: number | null;
  state: "preview" | "pressing";
}

type Bounds = Submitted["bounds"];
type Pixel = Pick<PointerEvent, "clientX" | "clientY">;
type Rect = Pick<DOMRect, "left" | "top" | "width" | "height">;

export const VERTICAL_FOV = 38;
const tangent = Math.tan(VERTICAL_FOV * Math.PI / 360);
const dot = (a: Point, b: Point) => a[0]*b[0] + a[1]*b[1] + a[2]*b[2];
const minus = (a: Point, b: Point): Point => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
const scale = (a: Point, k: number): Point => [a[0]*k, a[1]*k, a[2]*k];

export function extent({ min, max }: Bounds): number {
  return Math.max(...minus(max, min));
}

export interface Stroke extends Pixel {
  centre: Point;
  ray: Point;
  direction: Point;
  travel: number;
}

export const brushRadius = (bounds: Bounds) => extent(bounds) * .17;

/** Project the box onto the pointer ray. Overlap the spheres because the
 * solver weights a limb by (1 - distance/radius)². Even halfway between
 * samples, a limb under the pointer gets a substantial part of the push. */
export function brush({ centre, ray, direction }: Stroke, bounds: Bounds): Contact[] {
  const radius = brushRadius(bounds);
  const push = scale(direction, 8);
  const a = minus(bounds.min, centre);
  const b = minus(bounds.max, centre);
  const mid = (dot(a, ray) + dot(b, ray)) / 2;
  const span = Math.abs(ray[0]*(b[0]-a[0])) + Math.abs(ray[1]*(b[1]-a[1])) +
    Math.abs(ray[2]*(b[2]-a[2]));
  const steps = Math.max(1, Math.ceil(span / (.75 * radius)));
  return Array.from({ length: steps+1 }, (_, i) => {
    const d = mid + span*(i/steps - .5);
    const at = (axis: number) => centre[axis] + ray[axis]*d;
    return { centre:[at(0), at(1), at(2)], radius, push };
  });
}

/** CSS pixel coordinates use the canvas rect. Perspective uses the actual
 * backing aspect, including rounding at fractional device pixel ratios. */
export function lens(orbit: Orbit, rect: Rect, aspect: number) {
  const { width, height, left, top } = rect;
  if (![width, height, aspect].every(n => n > 0 && Number.isFinite(n))) return null;
  const eye = eyeOf(orbit);
  const forward = scale(minus(orbit.target, eye), 1 / orbit.distance);
  const right: Point = [Math.cos(orbit.yaw), 0, -Math.sin(orbit.yaw)];
  const up: Point = [-right[2]*forward[1], right[2]*forward[0] - right[0]*forward[2],
    right[0]*forward[1]];
  const sx = width / (2 * tangent * aspect);
  const sy = height / (2 * tangent);

  function stroke({ clientX, clientY }: Pixel, bounds: Bounds, last?: Stroke): Stroke | null {
    const depth = (dot(minus(bounds.min, eye), forward) + dot(minus(bounds.max, eye), forward)) / 2;
    if (!(depth > 0 && extent(bounds) > 0)) return null;
    const x = (clientX - left - width/2) / sx;
    const y = (top + height/2 - clientY) / sy;
    const at = (i: number) => eye[i] + depth*(forward[i] + right[i]*x + up[i]*y);
    const centre: Point = [at(0), at(1), at(2)];
    if (!centre.every(Number.isFinite)) return null;
    const delta = minus(centre, eye);
    const ray = scale(delta, 1 / Math.hypot(...delta));
    if (!ray.every(Number.isFinite)) return null;
    if (!last) return { centre, ray, clientX, clientY, direction: forward, travel: 0 };
    const step = Math.hypot(clientX - last.clientX, clientY - last.clientY);
    if (step < 1) return last;
    const travel = Math.min(8, last.travel + step);
    const dx = (clientX - last.clientX) / sx;
    const dy = (last.clientY - clientY) / sy;
    const blend = (i: number) => forward[i]*(8-travel) +
      (right[i]*dx + up[i]*dy)*travel / Math.hypot(dx, dy);
    const force: Point = [blend(0), blend(1), blend(2)];
    return { centre, ray, clientX, clientY, travel, direction: scale(force, 1 / Math.hypot(...force)) };
  }

  function project({ centre, direction, travel }: Stroke, metres: number, state: Guide["state"]): Guide | null {
    const delta = minus(centre, eye);
    const z = dot(delta, forward);
    const radius = metres * sy / z;
    const x = left + width/2 + dot(delta, right) * sx / z;
    const y = top + height/2 - dot(delta, up) * sy / z;
    if (!(z > 0 && radius > 0) || ![x, y, radius].every(Number.isFinite) ||
        x + radius < left || x - radius > left + width ||
        y + radius < top || y - radius > top + height) return null;
    const angle = !travel ? null : Math.atan2(-dot(direction, up), dot(direction, right));
    return { x, y, radius, angle, state };
  }
  return { stroke, project };
}
