/* ------------------------------------------------------------------ *
 * GOING ON FROM A TREE
 *
 * Every step moves whole parts of a tree the way one known tree of its kin
 * differs from another, from wherever the tree stands, so it leaves the known
 * trees behind without ever drawing a row by itself. "More like this" is many
 * small steps, each its own way; "Further out" is one direction, gone on in
 * for as long as what grows is a tree. A step is a pure rule over rows: the
 * same words in an address give the same tree.
 * ------------------------------------------------------------------ */

import type { Family } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import type { GrowerParams } from "@telperion/render/params";
import { admit } from "@telperion/render/rows";
import { written } from "../tree-space";
import { KIN, PART_OF, PARTS, rowsOf, sequence, type Known, type Part } from "./space";

/** What a visitor can keep, by the words on the screen. The foot of a tree
 *  stays with the crown it carries. */
export const KEEPS = ["crown", "leaves", "bark", "flowers"] as const;
export type Keep = (typeof KEEPS)[number];
const HELD_BY: Readonly<Record<Part, Keep>> = { habit: "crown", root: "crown", leaf: "leaves", bark: "bark", flower: "flowers" };

const free = (keep: readonly Keep[]) => PARTS.filter(part => !keep.includes(HELD_BY[part]));
/** Whether anything is left to change. */
export const canStep = (keep: readonly Keep[]) => free(keep).length > 0;

/** How far a small step goes, and a quarter of a step further out, as a share
 *  of what lies between two known trees. */
const SMALL = [0.12, 0.35] as const, QUARTER = 0.075;
/** One step further out, in quarters: where it ends in no tree, half and a quarter of it are tried. */
export const STEP = 4;

/** The known trees whose differences move this one: its own kin. The one palm
 *  known has none, so it moves by how trees differ from each other. What makes
 *  it a palm is alike in all of those and never moves, so it stays one. */
const kinOf = ({ canopy }: Family): readonly Known[] =>
  KIN.find(trees => trees[0].family.canopy.cauline > 0 === canopy.cauline > 0) ?? KIN[0];

/** One part's way: as one known tree differs from another, so far. */
type Way = readonly [part: Part, from: Known, to: Known, far: number];

function pair(next: () => number, trees: readonly Known[]) {
  const a = Math.floor(next() * trees.length);
  return [trees[a], trees[(a + 1 + Math.floor(next() * (trees.length - 1))) % trees.length]] as const;
}

const row = (path: string) => PARAMETERS.findIndex(p => p.path === path);
const AGE = row("/age"), SEED = row("/skeleton/seed");
const [SECTIONS, LOBES, STALK, BLADE] = ["axialSegments", "lobeCount", "connectorLength", "length"].map(key => row("/element/" + key));
const RANGES = ["brightness", "hue"].map(name => [row(`/material/${name}RangeLow`), row(`/material/${name}RangeHigh`)]);

/** The tree moved every way at once, each row inside what the catalogue
 *  admits. A size, which has no upper bound, moves by ratio, so it never
 *  passes through zero; everything else by difference. */
function moved({ family, seed }: GrowerParams, ways: readonly Way[]): GrowerParams {
  const rows = rowsOf(family), at = rows.slice();
  for (const [part, from, to, far] of ways) PARAMETERS.forEach((p, i) => {
    if (PART_OF[i] !== part || i === AGE || i === SEED || p.kind === "switch" || p.group === "supernatural") return;
    const x = at[i], a = from.rows[i], b = to.rows[i];
    if (Number.isNaN(x + a + b) || a === b) return;
    const size = p.high === Infinity && Math.min(x, a, b) > 0;
    at[i] = admit(p, size ? x * (b / a) ** far : x + far * (b - a)) ?? x;
  });
  // What one leaf's rows ask of each other: enough sections for its lobes, a
  // stalk shorter than its blade, and ranges that do not end before they begin.
  if (ways.some(([part]) => part === "leaf")) {
    at[SECTIONS] = Math.max(at[SECTIONS], Math.min(PARAMETERS[SECTIONS].high, 2 * at[LOBES] + 1));
    at[STALK] = Math.min(at[STALK], 0.4 * at[BLADE]);
    for (const [low, high] of RANGES) at[low] = Math.min(at[low], at[high]);
  }
  const next = written(family, at, rows);
  next.skeleton.seed = seed;
  return { family: next, seed, preset: structuredClone(next) };
}

/** Small step number `n` from a tree: some of its free parts, a little way each. */
export function near(params: GrowerParams, keep: readonly Keep[], n: number): GrowerParams {
  const next = sequence(n), trees = kinOf(params.family), parts = free(keep);
  const sure = parts[Math.floor(next() * parts.length)];
  return moved(params, parts.flatMap(part => {
    const taken = next() < 0.5, [from, to] = pair(next, trees), far = SMALL[0] + next() * (SMALL[1] - SMALL[0]);
    return part === sure || taken ? [[part, from, to, far] as const] : [];
  }));
}

/** The tree so many quarters of a step out from this one, in direction number `way`. */
export function far(params: GrowerParams, keep: readonly Keep[], way: number, quarters: number): GrowerParams {
  const next = sequence(way), trees = kinOf(params.family);
  return moved(params, free(keep).map(part => [part, ...pair(next, trees), quarters * QUARTER] as const));
}
