import { eyeOf, type Orbit, type Point } from "./orbit";
import type { Submitted } from "./render";

export interface PokeSettings {
  enabled: boolean;
  pin: boolean;
  radiusFraction: number;
  strength: number;
}

export interface Guide {
  x: number;
  y: number;
  radius: number;
  angle: number;
  state: "preview" | "pressing" | "pinned";
}

type Bounds = Submitted["bounds"];
type Pixel = Pick<PointerEvent, "clientX" | "clientY">;
type Rect = Pick<DOMRect, "left" | "top" | "width" | "height">;

export const VERTICAL_FOV = 38;
const tangent = Math.tan(VERTICAL_FOV * Math.PI / 360);
const dot = (a: Point, b: Point) => a[0]*b[0] + a[1]*b[1] + a[2]*b[2];
const minus = (a: Point, b: Point): Point => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
export const scale = (a: Point, k: number): Point => [a[0]*k, a[1]*k, a[2]*k];

export function extent({ min, max }: Bounds): number {
  return Math.max(...minus(max, min));
}

export interface Stroke extends Pixel {
  centre: Point;
  direction: Point;
  travel: number;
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
    if (!last) return { centre, clientX, clientY, direction: forward, travel: 0 };
    const step = Math.hypot(clientX - last.clientX, clientY - last.clientY);
    if (step < 1) return last;
    const travel = Math.min(8, last.travel + step);
    const dx = (clientX - last.clientX) / sx;
    const dy = (last.clientY - clientY) / sy;
    const blend = (i: number) => forward[i]*(8-travel) +
      (right[i]*dx + up[i]*dy)*travel / Math.hypot(dx, dy);
    const force: Point = [blend(0), blend(1), blend(2)];
    return { centre, clientX, clientY, travel, direction: scale(force, 1 / Math.hypot(...force)) };
  }

  function project({ centre, direction }: Stroke, metres: number, state: Guide["state"]): Guide | null {
    const delta = minus(centre, eye);
    const z = dot(delta, forward);
    const radius = metres * sy / z;
    const x = left + width/2 + dot(delta, right) * sx / z;
    const y = top + height/2 - dot(delta, up) * sy / z;
    if (!(z > 0 && radius > 0) || ![x, y, radius].every(Number.isFinite) ||
        x + radius < left || x - radius > left + width ||
        y + radius < top || y - radius > top + height) return null;
    const angle = Math.atan2(-dot(direction, up), dot(direction, right));
    return { x, y, radius, angle, state };
  }
  return { stroke, project };
}
