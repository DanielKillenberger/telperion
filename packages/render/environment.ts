/* ------------------------------------------------------------------ *
 * WHAT STANDS BESIDE A GROWING TREE
 *
 * Studio's scene: the solid obstacles that stand in a tree's light from
 * germination, and the cuts scheduled into its years. It belongs beside
 * the family, not in it: a family's parameters, presets and recipe links
 * say nothing of where the tree grew.
 *
 * Metres, Y up, the tree at the origin; yaw in radians, positive turning
 * +X towards -Z. The renderer's module reads these shapes as they are
 * written here (`crates/telperion-render/src/environment.rs`).
 * ------------------------------------------------------------------ */

export type Point = readonly [number, number, number];

export type Obstacle = { id: string; center: Point } & (
  | { kind: "box"; size: Point; yaw: number }
  | { kind: "sphere"; radius: number }
  | { kind: "cylinder"; radius: number; height: number }
);

/** What a cut removes: everything behind a plane (`outward` points out of
 *  what goes), or everything inside a box. */
export type CutRegion =
  | { kind: "plane"; point: Point; outward: Point }
  | { kind: "box"; center: Point; size: Point; yaw: number };

/** A cut made after the growth of whole year `year`, in its summer pose. */
export interface CutEvent {
  id: string;
  year: number;
  region: CutRegion;
}

export interface Environment {
  obstacles: readonly Obstacle[];
  cuts: readonly CutEvent[];
}

export const OPEN_SKY: Environment = { obstacles: [], cuts: [] };

export const isOpen = (environment: Environment): boolean =>
  environment.obstacles.length === 0 && environment.cuts.length === 0;

/** What a cut took, in the core's counts and units (kg of carbon). */
export interface CutOutcome {
  severed: number;
  removedSegments: number;
  removedCarbon: number;
  removedReserve: number;
}

/** A cut may take twigs and leaves alone, which only its carbon tells. */
export const cutNothing = (outcome: CutOutcome): boolean =>
  outcome.severed === 0 && outcome.removedSegments === 0 && outcome.removedCarbon === 0;

export interface Ray {
  origin: Point;
  direction: Point;
}

/** Where a ray met the summer wood: `drawn` is the place on the canvas,
 *  `structural` the same place on the wood the grower holds, which is
 *  where a cut's region goes. They differ on a scaled or bent tree. */
export interface WoodHit {
  segment: number;
  fraction: number;
  drawn: Point;
  structural: Point;
  axis: Point;
  radius: number;
  distance: number;
}

/** The previewed obstacle a pointer met, and which part of it. */
export interface EnvironmentPick {
  id: string;
  part: "body" | "height";
  point: Point;
}

/** What the canvas shows of the editor's scene. */
export interface Preview {
  obstacles: readonly (Obstacle & { state?: "idle" | "selected" | "ghost" | "invalid" })[];
  /** Each cut's region; `reach` is how far a plane is drawn from its point. */
  cuts: readonly { region: CutRegion; reach: number }[];
}

type Pixel = { clientX: number; clientY: number };
type Rect = Pick<DOMRect, "left" | "top" | "width" | "height">;

/** A pointer's place on the canvas from -1 to 1, +Y up, by its CSS box. */
export function ndcOf({ clientX, clientY }: Pixel, rect: Rect): [number, number] {
  return [2 * (clientX - rect.left) / rect.width - 1, 1 - 2 * (clientY - rect.top) / rect.height];
}

/** Where the ray meets the plane through `point` across `normal`, or null
 *  where it runs beside the plane or the plane lies behind the eye. */
export function planePoint({ origin, direction }: Ray, point: Point, normal: Point): Point | null {
  const dot = (a: Point, b: Point) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const rate = dot(direction, normal);
  if (Math.abs(rate) < 1e-9) return null;
  const t = dot([point[0] - origin[0], point[1] - origin[1], point[2] - origin[2]], normal) / rate;
  if (!(t > 0) || !Number.isFinite(t)) return null;
  return [origin[0] + direction[0] * t, origin[1] + direction[1] * t, origin[2] + direction[2] * t];
}

/** Where the ray meets the ground the tree stands on. */
export const groundPoint = (ray: Ray): Point | null => planePoint(ray, [0, 0, 0], [0, 1, 0]);
