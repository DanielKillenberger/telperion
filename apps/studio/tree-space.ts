import { presetById, type Family } from "telperion";
import { PARAMETERS, type Parameter } from "telperion/internal/parameters";
import { blendRows } from "@telperion/render/bindings";
import { presetToParams } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { readRow, type Value } from "@telperion/render/rows";

// A and B span the base. C is one pad height above its midpoint.
export function triangle(x: number, y: number): number[] {
  const clamp = (v: number) => Math.max(0, Math.min(1, v));
  const b = x - y / 2;
  const a = 1 - x - y / 2;
  if (y <= 0) return [1 - clamp(x), clamp(x), 0];
  if (Math.min(a, b) >= 0) return [a, b, y];
  // Orthogonal projection onto the nearer sloping edge of the equilateral triangle.
  const c = clamp(Math.min(x, 1 - x) / 2 + y * .75);
  return x < .5 ? [1 - c, 0, c] : [0, 1 - c, c];
}

export function point(weights: number[]) {
  const [, b, c = 0] = weights;
  return { x: b + c / 2, y: c };
}

export interface Trait {
  row: Parameter;
  values: Value[];
  swing: number;
}

export function differences(vertices: Family[]): Trait[] {
  const traits: Trait[] = [];
  for (const row of PARAMETERS) {
    if (row.path === "/skeleton/seed") continue;
    const values = vertices.map(tree => readRow(tree, row.path));
    if (values.every(v => v === values[0])) continue;
    let swing = 1;
    if (values.every(v => typeof v === "number")) {
      const min = Math.min(...values), max = Math.max(...values);
      const [low, high] = row.dial?.window ?? [row.low, row.high];
      const span = Math.max(high, max) - Math.min(low, min);
      swing = (max - min) / (Number.isFinite(span) ? span : Math.max(Math.abs(min), Math.abs(max)));
    }
    traits.push({ row, values, swing });
  }
  return traits.sort((a, b) => b.swing - a.swing);
}

/** What a blend of these species needs, read once: how they differ, and each
 *  one's rows as the core's blend takes them (`blendRows`). */
export function spaceOf(vertices: Family[]) {
  return {
    base: vertices[0],
    traits: differences(vertices),
    rows: Float64Array.from(vertices.flatMap(tree => PARAMETERS.map(row => Number(readRow(tree, row.path) ?? NaN)))),
  };
}

export function space(ids: string[]) {
  return spaceOf(ids.map(id => presetToParams(presetById(id)).family));
}

const KEYS = PARAMETERS.map(row => row.path.slice(1).split("/"));

/** `base` with every row written in that reads another value than its `own`: one
 *  number a row in the catalogue's order, a switch 0 or 1, an unset row not a number. */
export function written(base: Family, values: Float64Array, own: Float64Array): Family {
  // Clone once per point, then write the rows that moved into that copy.
  const family = structuredClone(base);
  for (const [i, value] of values.entries()) {
    if (Object.is(value, own[i])) continue;
    const keys = KEYS[i], last = keys.length - 1;
    let parent = family as unknown as Record<string, unknown>;
    for (let k = 0; k < last; k++) parent = parent[keys[k]] as Record<string, unknown>;
    if (Number.isNaN(value)) delete parent[keys[last]];
    else parent[keys[last]] = PARAMETERS[i].kind === "switch" ? value !== 0 : value;
  }
  return family;
}

/** The tree at `weights` between the species of a space, by the core's own
 *  blend. Needs the renderer's module (`loadModule`). */
export function blend({ base, rows }: ReturnType<typeof spaceOf>, weights: number[], seed: number): GrowerParams {
  return { family: written(base, Float64Array.from(blendRows(rows, Float64Array.from(weights))), rows), seed, preset: base };
}

// The map's plane. Each axis is a fixed, weighted reading of named catalogue
// rows over a stated range, so a species stands where its own rows put it and
// never moves when another lands. A term whose `low` exceeds its `high` reads
// backwards: more of the row is less of the axis.
interface Term { path: string; low: number; high: number; weight: number }
export interface Axis { label: string; low: string; high: string; terms: Term[] }
export const AXES: readonly [Axis, Axis] = [
  { label: "Crown habit", low: "Upswept", high: "Weeping", terms: [
    { path: "/traits/form/twigDroopHi", low: -.5, high: 5, weight: .45 },
    { path: "/traits/form/twigDroopLo", low: -.5, high: 2, weight: .25 },
    { path: "/traits/form/lateralAngleTarget", low: 1.5, high: -.5, weight: .3 },
  ] },
  { label: "Apical control", low: "Spreading", high: "Single leader", terms: [
    { path: "/traits/form/apicalControl", low: .05, high: .99, weight: .6 },
    { path: "/traits/form/sympodialAbort", low: 1, high: 0, weight: .25 },
    { path: "/traits/form/whorlStrength", low: 0, high: 1, weight: .15 },
  ] },
];

export interface Spot { x: number; y: number }

/** Where a family stands on the plane, each reading from 0 to 1. */
export function locate(family: Family): Spot {
  const [x, y] = AXES.map(axis => axis.terms.reduce((sum, { path, low, high, weight }) => {
    const value = readRow(family, path);
    const share = typeof value === "number" ? (value - low) / (high - low) : 0;
    return sum + weight * Math.max(0, Math.min(1, share));
  }, 0));
  return { x, y };
}

/** The three dots nearest a point and each one's share of the blend there,
 *  strongest first. Shares fall with squared distance, reach exactly one on a
 *  dot and taper to nothing at the fourth dot's distance, so a dot joins or
 *  leaves the three with no share and the blend never jumps. Dots sharing a
 *  spot count as one place, read as the first of them, so a shared spot adds
 *  no line of ties; the others are chosen by name (`turn`). Only at an
 *  isolated point equally far from the three and the fourth does no limit
 *  exist, and there the three share equally. */
export function nearest(dots: readonly Spot[], x: number, y: number): { index: number; weight: number }[] {
  const places = new Set<string>();
  const ranked = dots.map((dot, index) => ({ index, at: dot.x + "," + dot.y, d2: (dot.x - x) ** 2 + (dot.y - y) ** 2 }))
    .filter(dot => !places.has(dot.at) && places.add(dot.at))
    .sort((a, b) => a.d2 - b.d2 || a.index - b.index);
  const near = ranked.slice(0, 3);
  if (near[0].d2 === 0) return near.map(({ index }, i) => ({ index, weight: Number(i === 0) }));
  const reach = ranked[3] ? Math.sqrt(ranked[3].d2) : Infinity;
  const raw = near.map(({ d2 }) => {
    const taper = reach === Infinity ? 1 : Math.max(0, 1 - Math.sqrt(d2) / reach);
    return taper * taper / d2;
  });
  const sum = raw.reduce((a, b) => a + b, 0);
  return near.map(({ index }, i) => ({ index, weight: sum > 0 ? raw[i] / sum : 1 / near.length }));
}

/** The species and weights a point on the map stands for. With `id`, the
 *  point is that species itself, whichever of a shared spot it is, and its
 *  neighbours ride along at zero so the blend's corners stay filled. */
export function choose(dots: readonly (Spot & { id: string })[], at: Spot, id?: string) {
  const near = nearest(dots, at.x, at.y).map(({ index, weight }) => ({ id: dots[index].id, weight }));
  if (id === undefined || !dots.some(dot => dot.id === id)) return { ids: near.map(n => n.id), weights: near.map(n => n.weight) };
  const ids = [id, ...near.map(n => n.id).filter(other => other !== id)].slice(0, near.length);
  return { ids, weights: ids.map((_, i) => Number(i === 0)) };
}

/** The species a press on dot `index` means. Species sharing its spot take
 *  turns: a press while one of them is the whole blend gives the next. */
export function turn<T extends Spot & { id: string }>(dots: readonly T[], index: number, held?: string): T {
  const twins = dots.filter(dot => dot.x === dots[index].x && dot.y === dots[index].y);
  return twins[(twins.findIndex(dot => dot.id === held) + 1) % twins.length];
}

export const LABEL_CHARS = 18;
/** A species name cut to what a map label holds. */
export const short = (name: string) => name.length > LABEL_CHARS ? name.slice(0, LABEL_CHARS - 1).trimEnd() + "…" : name;

export interface Label { index: number; x: number; y: number; width: number; end: boolean }

/** Which dots are named at rest, in the order given: a name is drawn only
 *  where it stays on the map, crosses no name already drawn and covers no
 *  other dot. The rest are named when pointed at. Coordinates are the map's
 *  own units; `x`,`y` is the name's left or right end on its baseline. */
export function labels(dots: readonly (Spot & { name: string })[], width: number, height: number,
  glyph = 6, line = 12, gap = 6): Label[] {
  const placed: { left: number; top: number; right: number; bottom: number }[] = [];
  const out: Label[] = [];
  for (const [index, dot] of dots.entries()) {
    const wide = Math.min(dot.name.length, LABEL_CHARS) * glyph;
    for (const end of [false, true]) {
      const left = end ? dot.x - gap - wide : dot.x + gap;
      const box = { left, top: dot.y - line / 2, right: left + wide, bottom: dot.y + line / 2 };
      if (box.left < 0 || box.right > width || box.top < 0 || box.bottom > height) continue;
      if (placed.some(p => p.left < box.right && box.left < p.right && p.top < box.bottom && box.top < p.bottom)) continue;
      const pad = gap / 2;
      if (dots.some((other, j) => j !== index && other.x > box.left - pad && other.x < box.right + pad &&
        other.y > box.top - pad && other.y < box.bottom + pad)) continue;
      placed.push(box);
      out.push({ index, x: end ? dot.x - gap : dot.x + gap, y: dot.y, width: wide, end });
      break;
    }
  }
  return out;
}
