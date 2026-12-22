/* ------------------------------------------------------------------ *
 * THE TREE IN THE PART THE CONTROLS LEAVE FREE
 *
 * On a phone the canvas is the whole screen and the controls lie over
 * its edges. The orbit a hand moves stays what it was, the tree in the
 * middle of the canvas; what the renderer is given is derived from it
 * here: the same eye further back, so the crown fits the free part, and
 * turned aside, so the subject stands in the middle of that part. The
 * eye turns rather than slides, so it never sinks into the ground, and
 * nothing is remembered: closing a sheet gives the first picture back.
 * ------------------------------------------------------------------ */

import { VERTICAL_FOV } from "./limb-poke";
import type { Orbit, Point } from "./orbit";

/** How far controls reach in from each edge of the canvas, in CSS pixels. */
export interface Insets { top: number; right: number; bottom: number; left: number }

const TANGENT = Math.tan((VERTICAL_FOV * Math.PI) / 360);
/** The air the renderer's own pose leaves (`camera.rs`, `FRAME_MARGIN`). */
const FRAME_MARGIN = 1.15;
/** As near to straight down as the picture still has an up. */
const POLE = Math.PI / 2 - Math.PI * 0.005;
/** The free part is never taken as less than this much of an edge. */
const LEAST = 0.15;

export function mix(from: Insets, to: Insets, t: number): Insets {
  const at = (key: keyof Insets) => from[key] + (to[key] - from[key]) * t;
  return { top: at("top"), right: at("right"), bottom: at("bottom"), left: at("left") };
}

/** The crown's reach across and up the picture from this side, as the
 *  ellipsoid its bounds hold (`crates/telperion-render/src/camera.rs`). */
export function reach({ min, max }: { min: Point; max: Point }, { yaw, elevation }: Orbit) {
  const half = [0, 1, 2].map((i) => (max[i] - min[i]) / 2);
  const along = (x: number, y: number, z: number) => Math.hypot(half[0] * x, half[1] * y, half[2] * z);
  const [sin, cos] = [Math.sin(yaw), Math.cos(yaw)];
  const tilt = Math.sin(elevation);
  return { across: along(cos, 0, -sin), up: along(-tilt * sin, Math.cos(elevation), -tilt * cos) };
}

/** The most a subject fitted by this pose can reach: all of the canvas but
 *  the renderer's margin around it. */
export function widest({ distance }: Orbit, width: number, height: number) {
  const up = (distance * TANGENT) / FRAME_MARGIN;
  return { across: (up * width) / height, up };
}

/** `orbit` as the renderer should stand it so that what filled the canvas
 *  fills the free part of it, centred there. A pose with no fit of its own is
 *  taken to fill this canvas both ways. */
export function frameFree(orbit: Orbit, free: Insets, width: number, height: number): Orbit {
  if (!(width > 0 && height > 0)) return orbit;
  const fitted = orbit.fitted ?? { across: width, up: height, width, height };
  const wide = Math.max(width * LEAST, width - free.left - free.right);
  const tall = Math.max(height * LEAST, height - free.top - free.bottom);
  const stand = (w: number, h: number, of: number) => Math.max(fitted.across / w, fitted.up / h) * of;
  const back = stand(wide, tall, height) / stand(fitted.width, fitted.height, fitted.height);

  // Where the subject goes, from the middle of the picture, right and up.
  const x = ((free.left - free.right) / height) * TANGENT;
  const y = ((free.bottom - free.top) / height) * TANGENT;
  // The turn that puts it exactly there with the picture still level.
  const length = Math.hypot(x, y, 1);
  const upright = Math.hypot(y, 1) / length;
  const lean = Math.asin(Math.min(1, Math.max(-1, Math.sin(orbit.elevation) / upright)));
  const elevation = Math.min(POLE, lean + Math.atan2(y, 1));
  const yaw = orbit.yaw + Math.atan2(x, Math.cos(elevation) + y * Math.sin(elevation));

  const distance = orbit.distance * back;
  const flat = Math.cos(orbit.elevation) * distance;
  const eye: Point = [
    orbit.target[0] + flat * Math.sin(orbit.yaw),
    orbit.target[1] + distance * Math.sin(orbit.elevation),
    orbit.target[2] + flat * Math.cos(orbit.yaw),
  ];
  return {
    ...orbit, yaw, elevation, distance,
    target: [
      eye[0] - distance * Math.cos(elevation) * Math.sin(yaw),
      eye[1] - distance * Math.sin(elevation),
      eye[2] - distance * Math.cos(elevation) * Math.cos(yaw),
    ],
  };
}
