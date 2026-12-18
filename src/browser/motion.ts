/** A built tree's motion: the core's wind and contact solver for it, driven
 * from JavaScript, and the cantilever its poses stand for.
 *
 * The solver is the core's `wind::WindSolver`, the one the reference
 * renderer draws with, running in the engine that built the tree. This file
 * steps it and reads its poses; `deformPoint` is the one place in the
 * browser source that knows how a pose bends a point, as `eval_limb` in
 * `wind.wgsl` and `LimbPose::deform` in the core do. */
import type { Vector } from "./leaf";

/** Floats one packed limb pose holds, five `vec4` in this order: `baseRest`
 * (rest pivot, 1 / length), `baseWorld` (moved pivot, local gust), `baseQuat`
 * (the rotation its ancestors hand it, xyzw), `dir` (rest unit axis, signed
 * flexibility whose magnitude is the weight and whose negative sign selects
 * ground-anchored `point.y` bending on surface-rooted trunks) and `bend` (its
 * own bend as a rotation vector in radians, and the height where props fully follow their bearer). */
export const POSE_FLOATS = 20;
/** Floats per packed contact: `cx, cy, cz, radius, px, py, pz`. */
const CONTACT_FLOATS = 7;

type Point = readonly [number, number, number];

/** One sphere pressing on the tree, in the tree's own space: its centre and
 * radius in metres, and its push, a force in the units of the wind's drag on
 * a limb (about 1 for a moderate gust). */
export interface Contact { centre: Point; radius: number; push: Point }

/** One simulated limb at rest: the chord from its collar to its tip, the limb
 * it grows on (-1 for a trunk) and its branching order (0 for a trunk, 1 for a
 * bough on it, and so on outward). */
export interface Limb { baseRest: Vector; tipRest: Vector; parentLimb: number; order: number }

/** What a tree's motion asks of the engine that built it. Every call throws
 * by name once that build is gone from the engine. */
export interface MotionCore {
  wind(strength: number, direction: number, gust: number): void;
  contacts(packed: Float32Array): void;
  advance(seconds: number): void;
  settled(): boolean;
  /** Copies the limbs' poses as they stand into `into`. */
  read(into: Float32Array): void;
}

/** The wind and contact solver of one built tree (`outputs.motion`). It lives
 * in the engine that built the tree: building again on that engine, or
 * releasing or disposing it, ends this motion, and every call then throws.
 * A second moving tree takes a second engine. */
export class TreeMotion {
  /** Limbs the solver simulates. A `limbIds` entry indexes them. */
  readonly limbCount: number;
  /** Each limb at rest, by limb id: where to hang something on a real branch,
   * or what to test a pointer against. */
  readonly limbs: readonly Limb[];
  private readonly current: Float32Array;

  constructor(private readonly core: MotionCore, rest: Float32Array, links: Uint32Array) {
    this.current = rest;
    this.limbCount = rest.length / POSE_FLOATS;
    this.limbs = Array.from({ length: this.limbCount }, (_, i) => {
      const at = i * POSE_FLOATS, length = 1 / rest[at + 3];
      const axis = (k: number) => rest[at + k] + rest[at + 12 + k] * length;
      const parent = links[i * 2];
      return {
        baseRest: [rest[at], rest[at + 1], rest[at + 2]], tipRest: [axis(0), axis(1), axis(2)],
        parentLimb: parent === 0xffffffff ? -1 : parent, order: links[i * 2 + 1],
      };
    });
  }

  /** The wind from the next `advance` on: `strength` and `gust` as shares
   * from 0 to 1, and `direction` in degrees, 0 blowing along +X and 90 along
   * +Z. Zero strength is calm: the limbs return to rest at once unless a
   * contact is moving them. A value outside is refused by name, as the
   * number it was given, and the wind set before stays. */
  setWind(strength: number, direction = 45, gust = 0.35): void { this.core.wind(strength, direction, gust); }

  /** Replaces the spheres pressing on the tree; none releases the limbs to
   * spring back. They act as `advance` steps, in wind and in calm. A centre or
   * push that is not finite, or a radius that is not finite and positive, is
   * refused by name, and the contacts set before stay. A build that is gone
   * is refused as that before its contacts are read. */
  setContacts(contacts: readonly Contact[]): void {
    this.core.settled();
    this.core.contacts(packContacts(contacts));
  }

  /** Steps the limbs to `timeSeconds` on the caller's clock and returns
   * their poses, `POSE_FLOATS` floats a limb. The array is this motion's own:
   * the same one every call, rewritten in place. Steps are at most a tenth
   * of a second, so a clock that jumps does not throw the limbs. The core
   * keeps the clock as a 32-bit float: count from the scene's start
   * (`performance.now() / 1000`), not from an epoch, whose seconds are too
   * coarse there to step by. */
  advance(timeSeconds: number): Float32Array {
    this.core.advance(timeSeconds);
    return this.poses();
  }

  /** The limbs' poses as they stand, in the array `advance` returns. */
  poses(): Float32Array {
    this.core.read(this.current);
    return this.current;
  }

  /** Whether every limb stands at rest: true before anything moves the tree,
   * and again once calm has returned it to its exact rest poses. While it is
   * true and nothing new is set, `advance` changes nothing. */
  settled(): boolean { return this.core.settled(); }

  /** Where `restPoint`, a point of limb `limbId` at rest, stands now: a
   * branch tip, or an anchor a consumer hung on the wood. */
  deformPoint(limbId: number, restPoint: Point): Vector { return deformPoint(this.poses(), limbId, restPoint); }
}

/** Packs contacts seven floats each, the way the core reads them. A centre
 * or push that is not three numbers would shift every float after it, so
 * it is refused by name here, before anything is packed. */
export function packContacts(contacts: readonly Contact[]): Float32Array {
  const three = (member: string, vector: Point) => {
    if (vector?.length !== 3) throw Error(`contact.${member} takes three numbers, not ${vector?.length ?? "none"}`);
    return vector;
  };
  const packed = new Float32Array(contacts.length * CONTACT_FLOATS);
  contacts.forEach(({ centre, radius, push }, i) => packed.set([...three("centre", centre), radius, ...three("push", push)], i * CONTACT_FLOATS));
  return packed;
}

type Quaternion = readonly [number, number, number, number];
const cross = (a: Point, b: Point): Vector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const scaled = (a: Point, s: number): Vector => [a[0] * s, a[1] * s, a[2] * s];
const sum = (a: Point, b: Point): Vector => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];

/** The rotation a rotation vector stands for, as a unit quaternion (xyzw). */
function turn(r: Point): Quaternion {
  const angle = Math.hypot(...r);
  if (angle < 1e-6) {
    const n = Math.hypot(0.5 * r[0], 0.5 * r[1], 0.5 * r[2], 1);
    return [0.5 * r[0] / n, 0.5 * r[1] / n, 0.5 * r[2] / n, 1 / n];
  }
  const s = Math.sin(0.5 * angle) / angle;
  return [r[0] * s, r[1] * s, r[2] * s, Math.cos(0.5 * angle)];
}

function rotate(q: Quaternion, v: Point): Vector {
  const axis: Point = [q[0], q[1], q[2]];
  const t = scaled(cross(axis, v), 2);
  return sum(sum(v, scaled(t, q[3])), cross(axis, t));
}

/** Where the rest point `point` of limb `limbId` stands under `poses`, packed
 * `POSE_FLOATS` floats a limb: the rigid cantilever the reference shaders
 * draw. The point's part along the limb's axis turns by half the bend its
 * place along the limb has reached, and its part across by all of it, about
 * the limb's collar; then the limb's ancestors carry both. A limb outside
 * the poses is refused by name. */
export function deformPoint(poses: Float32Array, limbId: number, point: Point): Vector {
  const at = limbId * POSE_FLOATS;
  if (!Number.isInteger(limbId) || limbId < 0 || at + POSE_FLOATS > poses.length) {
    throw Error(`Limb ${limbId} is outside the ${poses.length / POSE_FLOATS} limb poses`);
  }
  const read = (k: number): Vector => [poses[at + k], poses[at + k + 1], poses[at + k + 2]];
  const [baseRest, baseWorld, dir, bend] = [read(0), read(4), read(12), read(16)];
  const rel = sum(point, scaled(baseRest, -1));
  const along = rel[0] * dir[0] + rel[1] * dir[1] + rel[2] * dir[2];
  const s = Math.min(Math.max((poses[at + 15] < 0 ? point[1] : along) * poses[at + 3], 0), 1);
  const axial = scaled(dir, along), off = sum(rel, scaled(axial, -1));
  const local = sum(rotate(turn(scaled(bend, 0.5 * s)), axial), rotate(turn(scaled(bend, s)), off));
  const inherited: Quaternion = [poses[at + 8], poses[at + 9], poses[at + 10], poses[at + 11]];
  const moved = sum(baseWorld, rotate(inherited, local));
  const height = poses[at + 19];
  if (height > 0 && point[1] < height) {
    const t = Math.max(0, point[1] / height);
    return sum(point, scaled(sum(moved, scaled(point, -1)), t * t * (3 - 2 * t)));
  }
  return moved;
}
