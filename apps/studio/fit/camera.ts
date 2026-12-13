import type { Orbit, Point } from "@telperion/render/orbit";

export const SHOTS = ["frame", "front", "side", "back", "top", "closeup_bark", "closeup_crown"] as const;
export type Shot = typeof SHOTS[number];
export interface Angles { yaw?: number; pitch?: number; distance?: number; target?: number[] }
export interface Bounds { min: Point; max: Point }

const DEG = Math.PI / 180;
/** The stage's own limits: never at the horizon or the pole (orbit.ts). */
const PITCH_LOW = 1, PITCH_HIGH = 89;
/** Breast height, where bark is judged. */
const BARK_HEIGHT = 1.3;

function bad(detail: string): never { throw Error("bad-camera · " + detail); }

/** Where a named shot stands, from the framed orbit and the tree's bounds. */
function shot(framed: Orbit, name: Shot, { min, max }: Bounds): Orbit {
  const pitch = (deg: number) => deg * DEG;
  const [cx, cz] = [(min[0] + max[0]) / 2, (min[2] + max[2]) / 2];
  const height = max[1] - min[1];
  switch (name) {
    case "frame": case "front": return framed;
    case "side": return { ...framed, yaw: framed.yaw + Math.PI / 2 };
    case "back": return { ...framed, yaw: framed.yaw + Math.PI };
    case "top": return { ...framed, elevation: pitch(PITCH_HIGH) };
    case "closeup_bark": return { ...framed, target: [cx, Math.min(min[1] + BARK_HEIGHT, max[1]), cz],
      elevation: pitch(5), distance: Math.max(framed.closest, framed.distance * 0.12) };
    case "closeup_crown": return { ...framed, target: [cx, min[1] + height * 0.75, cz],
      elevation: pitch(15), distance: Math.max(framed.closest, framed.distance * 0.4) };
  }
}

/** The orbit a camera request asks for: a named shot, or angles in degrees
 *  and metres on top of the framed pose. Refused, never clamped, outside
 *  the stage's limits. */
export function aim(framed: Orbit, camera: unknown, bounds: Bounds): Orbit {
  if (typeof camera === "string") {
    if (!(SHOTS as readonly string[]).includes(camera)) bad("use one of " + SHOTS.join(", ") + " or {yaw, pitch, distance, target}");
    return shot(framed, camera as Shot, bounds);
  }
  if (!camera || typeof camera !== "object" || Array.isArray(camera)) bad("camera must be a shot name or an object");
  const { yaw, pitch, distance, target, ...rest } = camera as Angles;
  if (Object.keys(rest).length) bad("unknown field " + Object.keys(rest)[0]);
  const finite = (v: unknown) => typeof v === "number" && Number.isFinite(v);
  if (yaw !== undefined && !finite(yaw)) bad("yaw is degrees");
  if (pitch !== undefined && !(finite(pitch) && pitch >= PITCH_LOW && pitch <= PITCH_HIGH)) bad(`pitch is ${PITCH_LOW}…${PITCH_HIGH} degrees`);
  if (distance !== undefined && !(finite(distance) && distance >= framed.closest && distance <= framed.furthest))
    bad(`distance is ${range(framed).join("…")} m in this view`);
  if (target !== undefined && !(Array.isArray(target) && target.length === 3 && target.every(finite))) bad("target is [x, y, z] in metres");
  return {
    ...framed,
    yaw: yaw === undefined ? framed.yaw : yaw * DEG,
    elevation: pitch === undefined ? framed.elevation : pitch * DEG,
    distance: distance ?? framed.distance,
    target: target ? [target[0], target[1], target[2]] : framed.target,
  };
}

/** The orbit's distance limits to the centimetre, rounded inward so both ends are accepted. */
const range = (orbit: Orbit) => [Math.ceil(orbit.closest * 100) / 100, Math.floor(orbit.furthest * 100) / 100];

/** The orbit as an agent reads it: degrees and metres. */
export function pose(orbit: Orbit | null) {
  if (!orbit) return null;
  const round = (v: number) => Math.round(v * 100) / 100;
  return { yaw: round(orbit.yaw / DEG), pitch: round(orbit.elevation / DEG), distance: round(orbit.distance),
    target: orbit.target.map(round), distance_range: range(orbit) };
}
