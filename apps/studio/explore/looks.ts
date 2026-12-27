/* Which trees a sheet leads with, by their looks and by how much they differ.
 * It chooses and never forbids: a tree it passes over still stands
 * (`stands.ts`), and its own address opens it. */

import type { Family } from "telperion";
import { strangeness, structureOf, type Known } from "./likeness";
import { measure, type Metrics } from "./stands";

type Triple = [number, number, number];

/** What the eye takes in at a glance, in numbers. */
export interface Glance {
  height: number;
  /** Crown width by height, and where the crown begins, as a share of the height. */
  wide: number;
  base: number;
  /** Leaf area over the ground the crown covers. */
  dense: number;
  /** The share its leaves and petals fill of a square picture that just holds it. */
  fills?: number;
  /** Petals as a share of petals and leaves together, on the day it is shown. */
  blossom: number;
  crown: Triple;
  bark: Triple;
  /** The numbers of the shape alone, for the nearest known tree. */
  shape: number[];
  /** How far its structure is from every known tree (`likeness.ts`), where that was asked. */
  strange?: number;
}
/** Nearer than this to a known tree, it may be taken for that tree in other colours. */
const STRANGE = 1.5;
/** How full a tree looks, up to 1: a pole or a bare crown leaves its picture empty. */
const full = (at: Glance) => Math.min(1, (at.fills ?? FULL) / FULL);
/** Filling this much of its picture, a crown is a full one. */
const FULL = 0.15;

/** A linear colour as the eye places it: lightness, green to red, blue to yellow. */
function lab([r, g, b]: Triple): Triple {
  const f = (t: number) => t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116;
  const x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
  const y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
  const z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
}
const chroma = ([, a, b]: Triple) => Math.hypot(a, b);
const ln = (v: number) => Math.log(Math.max(1e-4, v));

/** Roughly the petals open on the day the tree is shown, in square metres. The
 *  measures count no flower, so they are taken from the leaves: a bud stands
 *  by each, and three times as many flower as its shares alone say. Against
 *  the flowers counted on 2,898 built trees this tells a tree in blossom from
 *  one that is not 93 times in 100, which is enough to choose by. */
export function petalArea(b: Family["bloom"], leaves: number): number {
  const since = (b.displayPhase + b.seasonAdvance - b.opens + 2) % 1;
  if (since >= b.lasts || b.petals <= 0) return 0;
  const buds = 1 - (1 - b.flowering) * (1 - b.lateralFlowering);
  return 3 * leaves * buds * b.florets * b.petals * b.petalLength * b.petalWidth * 0.6;
}

const leafColour = (m: Family["material"]): Triple => [m.leafFrontRed, m.leafFrontGreen, m.leafFrontBlue];
/** Whether a colour is red, copper or gold. */
const warm = (at: Triple) => at[1] > 0 && at[2] > 0 && chroma(at) > 18;
export const warmLeaves = (family: Family) => warm(lab(leafColour(family.material)));

/** What the eye takes in of a grown tree, and with the `known` trees how unlike them it is. */
export function glance(family: Family, metrics: Metrics, known?: Known | null): Glance {
  const at = (key: string, part?: string) => measure(metrics, key, part) ?? 0;
  const { material, bloom } = family;
  const height = at("height_m"), width = at("crown_width_m"), area = at("leaf_area_m2");
  const long = at("foliage_length_m", "median"), broad = at("foliage_width_m", "median");
  const petals = petalArea(bloom, at("retained_instances")), blossom = petals > 0 ? petals / (petals + area) : 0;
  const structure = known && structureOf(metrics), fills = measure(metrics, "crown_fills");
  const leaf = leafColour(material), petal: Triple = [material.bloomFrontRed, material.bloomFrontGreen, material.bloomFrontBlue];
  return {
    height, wide: width / height, base: at("crown_base_m") / height, dense: area / (0.785 * width * width), blossom,
    crown: lab(leaf.map((v, i) => (1 - blossom) * v + blossom * petal[i]) as Triple),
    bark: lab([material.barkRed, material.barkGreen, material.barkBlue]),
    shape: [ln(height), ln(width / height), ln(at("dbh_m") / height), ln(long), ln(long / Math.max(broad, 1e-4)), ln(area / (width * width)), at("leaf_hang_deg") / 30],
    ...(fills !== null && { fills: Math.min(1, fills / Math.max(0.01, 1 - blossom)) }),
    ...(structure && { strange: strangeness(structure, known) }),
  };
}

/** The looks a sheet wants one of each before it takes a second. */
export const LOOKS: Readonly<Record<string, (at: Glance) => boolean>> = {
  blossom: at => at.blossom > 0.35,
  umbrella: at => at.wide > 1.25 && at.base > 0.25,
  colour: at => at.blossom <= 0.35 && warm(at.crown),
  bark: at => at.bark[0] > 80 || chroma(at.bark) > 28,
  column: at => at.wide < 0.5,
  giant: at => at.height > 20,
};
export const looksOf = (at: Glance) => Object.keys(LOOKS).filter(name => LOOKS[name](at));

/** How far two trees are apart at a glance; from about a half they read as two. */
export function apart(a: Glance, b: Glance): number {
  const seen = (at: Glance) => [ln(at.height) / 0.5, ln(at.wide) / 0.4, at.base / 0.15,
    Math.max(-3, Math.min(1.5, ln(at.dense))) / 1.5, at.blossom / 0.4];
  const other = seen(b);
  const far = (p: Triple, q: Triple, unit: number) => p.reduce((sum, v, i) => sum + ((v - q[i]) / unit) ** 2, 0);
  const shape = seen(a).reduce((sum, v, i) => sum + (v - other[i]) ** 2, 0);
  return Math.sqrt((shape + 3 * far(a.crown, b.crown, 22) + far(a.bark, b.bark, 25)) / 8);
}

/** How a tree would serve a sheet that holds `taken`: how far it stands from
 *  the nearest of them, more for a look the sheet has not got, and less the
 *  nearer it is to a known tree. */
export function worth(at: Glance, taken: readonly Glance[]): number {
  const had = new Set(taken.flatMap(looksOf));
  const near = Math.min(1.5, ...taken.map(other => apart(at, other)));
  // A crown with next to nothing on it is a tree, seldom taken and hardly ever as the first.
  return near * full(at) + (looksOf(at).some(look => !had.has(look)) ? 0.4 : 0)
    - Math.max(0, STRANGE - (at.strange ?? STRANGE)) - (taken.length ? 0 : 1 - full(at));
}

/** Which of a sheet's trees to show large, but for the places already given: a
 *  full crown unlike any known, of the looks fewest of the others have. A bare
 *  one only where all are. */
export function lead(trees: readonly Glance[], given: readonly number[]): number {
  const score = (at: Glance) => Math.min(1, at.dense / 1.5) + Math.min(1, Math.max(0, (at.strange ?? 0) - STRANGE)) - 3 * (1 - full(at)) + Math.max(0, ...looksOf(at).map(look =>
    1 / trees.filter(other => looksOf(other).includes(look)).length));
  return trees.reduce((best, at, i) => given.includes(i) || best >= 0 && score(at) <= score(trees[best]) ? best : i, -1);
}

export interface Landmark { id: string; name: string; shape: number[]; moods?: string[] }

/** The known tree whose shape is nearest, each number against how far the
 *  known trees spread in it. */
export function nearestShape(at: Glance, known: readonly Landmark[]): Landmark {
  const spread = at.shape.map((_, i) => {
    const mean = known.reduce((sum, tree) => sum + tree.shape[i], 0) / known.length;
    return Math.sqrt(known.reduce((sum, tree) => sum + (tree.shape[i] - mean) ** 2, 0) / known.length) || 1;
  });
  const off = (tree: Landmark) => tree.shape.reduce((sum, v, i) => sum + ((v - at.shape[i]) / spread[i]) ** 2, 0);
  return known.reduce((near, tree) => off(tree) < off(near) ? tree : near);
}
