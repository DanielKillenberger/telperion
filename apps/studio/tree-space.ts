import { presetById, type Family } from "telperion";
import { PARAMETERS, type Parameter } from "telperion/internal/parameters";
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

export function space(ids: string[]) {
  const vertices = ids.map(id => presetToParams(presetById(id)).family);
  return { base: vertices[0], traits: differences(vertices) };
}

// Angles are bounded extents, RGB is linear reflectance. Interpolate in
// catalogue units. Switches and optional presence follow the strongest
// vertex (first wins ties). Blend present numbers over their own mass.
export function interpolate({ row, values }: Trait, weights: number[]): Value {
  const winner = values[weights.indexOf(Math.max(...weights))];
  if (typeof winner !== "number") return winner;
  let sum = 0, mass = 0;
  for (const [i, v] of values.entries()) {
    if (typeof v !== "number") continue;
    sum += weights[i] * (v - winner);
    mass += weights[i];
  }
  const value = winner + sum / mass;
  return row.kind === "count" || row.path === "/age" ? Math.round(value) : value;
}

export function blend({ base, traits }: ReturnType<typeof space>, weights: number[], seed: number): GrowerParams {
  // Clone once per point, then write the catalogue pointers into that copy.
  const family = structuredClone(base);
  for (const trait of traits) {
    const keys = trait.row.path.slice(1).split("/");
    const key = keys.pop()!;
    let parent = family as unknown as Record<string, unknown>;
    for (const part of keys) parent = parent[part] as Record<string, unknown>;
    const value = interpolate(trait, weights);
    if (value === undefined) delete parent[key];
    else parent[key] = value;
  }
  return { family, seed, preset: base };
}
