import type { GrowerParams } from "@telperion/render/params";
import type {
  CutEvent,
  CutRegion,
  Environment,
  Obstacle,
  Point,
  Preview,
  WoodHit,
} from "@telperion/render/environment";
import { OPEN_SKY } from "@telperion/render/environment";
import fixtures from "./scenarios.json";

/* ------------------------------------------------------------------ *
 * THE SCENE EDITOR'S OWN ARITHMETIC
 *
 * What Studio's Obstacles & Pruning panel does to a scene, with no page
 * and no renderer in it: the history an edit joins, the shapes a
 * placement starts from, the cuts a pick or a plane becomes, the four
 * scenes a card loads, and what the canvas is asked to preview. Shape
 * labels and scene names live here, never in a family.
 * ------------------------------------------------------------------ */

/** One edit: the scene after it, and the specimen it swapped in where it
 *  loaded one (a scene card), so undoing it puts the earlier tree back. */
export interface Entry {
  environment: Environment;
  swap?: { from: GrowerParams; to: GrowerParams; /** `to` is a scene card's own specimen. */ demo?: boolean };
}

/** The session's edits, kept in memory: undo steps back one whole edit. */
export interface History {
  past: readonly Entry[];
  present: Entry;
  future: readonly Entry[];
}

export const START: History = { past: [], present: { environment: OPEN_SKY }, future: [] };

export function edit(history: History, environment: Environment, swap?: Entry["swap"]): History {
  return { past: [...history.past, history.present], present: { environment, swap }, future: [] };
}

/** One edit back, and the specimen to restore where that edit swapped it. */
export function undo(history: History): { history: History; params?: GrowerParams } {
  const earlier = history.past.at(-1);
  if (!earlier) return { history };
  return {
    history: { past: history.past.slice(0, -1), present: earlier, future: [history.present, ...history.future] },
    params: history.present.swap?.from,
  };
}

export function redo(history: History): { history: History; params?: GrowerParams } {
  const [later, ...future] = history.future;
  if (!later) return { history };
  return { history: { past: [...history.past, history.present], present: later, future }, params: later.swap?.to };
}

export const SHAPES = ["wall", "roof", "box", "sphere", "cylinder"] as const;
export type Shape = typeof SHAPES[number];

const round = (value: number) => Math.round(value * 100) / 100;

/** A new obstacle standing on the ground at `at`, in proportions worth
 *  starting from. Walls, roofs and boxes are one box. */
export function place(shape: Shape, at: Point, taken: readonly Obstacle[]): Obstacle {
  let n = 1;
  while (taken.some((o) => o.id === `${shape}-${n}`)) n += 1;
  const id = `${shape}-${n}`;
  const [x, z] = [round(at[0]), round(at[2])];
  switch (shape) {
    case "wall": return { id, kind: "box", center: [x, 2, z], size: [0.4, 4, 6], yaw: 0 };
    case "roof": return { id, kind: "box", center: [x, 3.5, z], size: [4, 0.3, 4], yaw: 0 };
    case "box": return { id, kind: "box", center: [x, 0.75, z], size: [1.5, 1.5, 1.5], yaw: 0 };
    case "sphere": return { id, kind: "sphere", center: [x, 1, z], radius: 1 };
    case "cylinder": return { id, kind: "cylinder", center: [x, 1.5, z], radius: 0.5, height: 3 };
  }
}

/** "back-wall" and "wall-2" as a person reads them. */
export function label(id: string): string {
  const words = id.replace(/-/g, " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** One number of an obstacle the inspector edits, as it shows it. */
export interface Field {
  key: string;
  label: string;
  value: number;
  unit: "m" | "°";
  /** A dimension, which stays above zero. */
  size: boolean;
}

export function fields(o: Obstacle): Field[] {
  const metres = (key: string, text: string, value: number, size = false): Field =>
    ({ key, label: text, value: round(value), unit: "m", size });
  const where = [metres("x", "X", o.center[0]), metres("z", "Z", o.center[2]), metres("y", "Elevation", o.center[1])];
  if (o.kind === "sphere") return [...where, metres("radius", "Radius", o.radius, true)];
  if (o.kind === "cylinder") {
    return [...where, metres("radius", "Radius", o.radius, true), metres("height", "Height", o.height, true)];
  }
  return [
    ...where,
    metres("width", "Width", o.size[0], true),
    metres("height", "Height", o.size[1], true),
    metres("depth", "Depth", o.size[2], true),
    { key: "yaw", label: "Rotation", value: Math.round(o.yaw * 180 / Math.PI * 10) / 10, unit: "°", size: false },
  ];
}

/** The obstacle with one field restated, or null for a number it cannot
 *  take: not finite, or a dimension at or below zero. */
export function withField(o: Obstacle, key: string, value: number): Obstacle | null {
  const field = fields(o).find((f) => f.key === key);
  if (!field || !Number.isFinite(value) || (field.size && value <= 0)) return null;
  const [x, y, z] = o.center;
  if (key === "x") return { ...o, center: [value, y, z] };
  if (key === "y") return { ...o, center: [x, value, z] };
  if (key === "z") return { ...o, center: [x, y, value] };
  if (o.kind === "box") {
    if (key === "yaw") return { ...o, yaw: value * Math.PI / 180 };
    const axis = ["width", "height", "depth"].indexOf(key);
    return { ...o, size: [0, 1, 2].map((k) => (k === axis ? value : o.size[k])) as unknown as Point };
  }
  return { ...o, [key]: value } as Obstacle;
}

export const replaced = (environment: Environment, next: Obstacle): Environment =>
  ({ ...environment, obstacles: environment.obstacles.map((o) => (o.id === next.id ? next : o)) });

/** A horizontal cut plane at `height`, tilted `tilt` degrees about Z: it
 *  removes everything above it. */
export function topping(id: string, year: number, height: number, tilt = 0): CutEvent {
  const turn = tilt * Math.PI / 180;
  return { id, year, region: { kind: "plane", point: [0, height, 0], outward: [Math.sin(turn), -Math.cos(turn), 0] } };
}

/** The height and tilt `topping` made a plane from, or null for another region. */
export function toppingOf(region: CutRegion): { height: number; tilt: number } | null {
  if (region.kind !== "plane" || region.point[0] !== 0 || region.point[2] !== 0 || region.outward[2] !== 0) return null;
  return { height: region.point[1], tilt: Math.round(Math.atan2(region.outward[0], -region.outward[1]) * 1800 / Math.PI) / 10 };
}

/** A bounded cut across the axis a pick met: a small box about the place
 *  the grower holds that wood, wide enough to take its centreline and
 *  small enough to leave its neighbours. */
export function branchCut(id: string, year: number, hit: WoodHit): CutEvent {
  const half = Math.max(1.5 * hit.radius, 0.04);
  return { id, year, region: { kind: "box", center: hit.structural, size: [2 * half, 2 * half, 2 * half], yaw: 0 } };
}

/** The cuts with `event` in the place of the one it restates, else last. */
export function withCut(cuts: readonly CutEvent[], event: CutEvent): CutEvent[] {
  return cuts.some((cut) => cut.id === event.id) ? cuts.map((cut) => (cut.id === event.id ? event : cut)) : [...cuts, event];
}

/** An id no cut of the scene has. */
export function cutId(cuts: readonly CutEvent[]): string {
  let n = 1;
  while (cuts.some((cut) => cut.id === `cut-${n}`)) n += 1;
  return `cut-${n}`;
}

/** "2 obstacles · 1 cut", or null under the open sky. */
export function summary({ obstacles, cuts }: Environment): string | null {
  const count = (n: number, word: string) => (n ? [`${n} ${word}${n === 1 ? "" : "s"}`] : []);
  return [...count(obstacles.length, "obstacle"), ...count(cuts.length, "cut")].join(" · ") || null;
}

/** How wide a pointer's ray is taken to be, in metres a metre: a finger
 *  covers more of the canvas than a mouse's point. */
export function reachOf(pointerType: string, cssHeight: number, fieldOfView = 38): number {
  const pixels = pointerType === "touch" ? 22 : 6;
  return pixels * 2 * Math.tan(fieldOfView * Math.PI / 360) / Math.max(1, cssHeight);
}

/** What the canvas previews: every obstacle with how it stands in the
 *  editor, and the cuts shown. Null where there is nothing to draw. */
export function previewOf(environment: Environment, shown: {
  selected?: string | null;
  ghost?: Obstacle | null;
  /** An edit the grower refused, drawn where it was tried. */
  refused?: Obstacle | null;
  /** An obstacle mid-drag, drawn in place of the one it moves. */
  moving?: Obstacle | null;
  cuts?: readonly CutRegion[];
  /** How far a cut's plane is drawn from the trunk. */
  reach?: number;
}): Preview | null {
  const obstacles: Preview["obstacles"][number][] = environment.obstacles.map((o) => {
    const at = shown.moving?.id === o.id ? shown.moving : o;
    return { ...at, state: o.id === shown.selected ? "selected" : "idle" };
  });
  if (shown.ghost) obstacles.push({ ...shown.ghost, state: "ghost" });
  if (shown.refused) obstacles.push({ ...shown.refused, id: "refused", state: "invalid" });
  const cuts = (shown.cuts ?? []).map((region) => ({ region, reach: Math.max(1, shown.reach ?? 1) }));
  return obstacles.length + cuts.length > 0 ? { obstacles, cuts } : null;
}

/** One scene card: the specimen and scene the fixture file states, which
 *  the renderer's own tests grow (`environment/tests/scenarios.rs`), and
 *  how Studio presents it. */
export interface Scenario {
  id: keyof typeof fixtures;
  title: string;
  ages: string;
  watch: string;
  preset: string;
  seed: number;
  age: number;
  environment: Environment;
  /** The side the scene reads from: yaw and elevation, radians. */
  view: { yaw: number; elevation: number };
  /** The year its playback starts after; from year 1 where unset. */
  from?: number;
}

const shows: Record<Scenario["id"], Pick<Scenario, "title" | "ages" | "watch" | "view" | "from">> = {
  alcove: {
    title: "Sunlit Alcove",
    ages: "Years 1–5",
    watch: "A wall behind and a roof above: the young leader turns towards the open side.",
    view: { yaw: 0.35, elevation: 0.2 },
  },
  wall: {
    title: "Side Wall",
    ages: "Years 1–30",
    watch: "The shaded side grows fewer shoots and the crown shifts away from the wall.",
    view: { yaw: 0.25, elevation: 0.22 },
  },
  overhang: {
    title: "Overhang",
    ages: "Years 1–12",
    watch: "Under a roof with one open edge, the crown reaches out towards the light.",
    view: { yaw: 0.3, elevation: 0.18 },
  },
  topped: {
    title: "Topped Trunk",
    ages: "Cut at 25, to 45",
    watch: "The trunk is cut at 25. Dormant buds wake and a new leader rises.",
    view: { yaw: 0.4, elevation: 0.2 },
    from: 23,
  },
};

/* The file's shapes are checked where they are read as a scene: the
   renderer's tests parse every one through the module's own reader. */
const stated = fixtures as unknown as Record<Scenario["id"], Pick<Scenario, "preset" | "seed" | "age" | "environment">>;

export const SCENARIOS: Scenario[] = (Object.keys(shows) as Scenario["id"][]).map((id) =>
  ({ id, ...shows[id], ...stated[id] }));
