/* ------------------------------------------------------------------ *
 * WHERE THE EXPLORER'S TREES COME FROM
 *
 * A candidate is a walk between known trees with their parts mixed: its
 * habit, leaf, bark, root and flower each stand somewhere between two known
 * trees of one kin, by the core's own blend (`blendRows`). One whole number
 * names one candidate, so a sheet can go on without end and a link holds a
 * tree in a few characters. Rows are never drawn one by one: a tree made of
 * dice is hardly ever a tree.
 * ------------------------------------------------------------------ */

import { PRESETS, type Family } from "telperion";
import { CORE_VERSION, PARAMETERS } from "telperion/internal/parameters";
import { blendRows } from "@telperion/render/bindings";
import { presetToParams } from "@telperion/render/family";
import { SEED_MAX, type GrowerParams } from "@telperion/render/params";
import { readRow } from "@telperion/render/rows";
import { written } from "../tree-space";

export const PARTS = ["habit", "leaf", "bark", "root", "flower"] as const;
export type Part = (typeof PARTS)[number];

/** Which rows form a part: the first line whose pattern a row's path matches,
 *  and the habit for the rest. */
const ROWS: readonly [RegExp, Part][] = [
  [/^\/bloom\/|^\/material\/(bloom|fruit|stalk|cup)/, "flower"],
  [/^\/traits\/roots\/|\/flare\w*$/, "root"],
  [/^\/element\/|^\/skeleton\/twigs\//, "leaf"],
  [/^\/canopy\/(rosette|leaflet|rachis|leafBase|acantho|skirt|frond|cauline|branchRosette|pinna|terminalLeaflet|leafSplay)/, "habit"],
  [/^\/canopy\//, "leaf"],
  [/\/(lmaC|leafWetKgM2|leafYears|leafDarkRespRate|pMax|lightHalf|extinctionK|fineShootLenM|fineShootLeafM2)$/, "leaf"],
  [/^\/material\/(leaf|hue|brightness|interior|vein|transmission|thickness|blade|margin|cuticle|canopyNormal|lightWrap|diffuse|crownShade|lobeShade)/, "leaf"],
  [/^\/material\/|\/(cambialFluting|spiralGrain)$/, "bark"],
];
export const partOf = (path: string): Part => ROWS.find(([test]) => test.test(path))?.[1] ?? "habit";
export const PART_OF = PARAMETERS.map(row => partOf(row.path));

export interface Known { id: string; name: string; family: Family; rows: Float64Array }
export const rowsOf = (family: Family) => Float64Array.from(PARAMETERS, row => Number(readRow(family, row.path) ?? NaN));

/** The known trees by kin, read from their own rows: a tree that carries its
 *  leaves on its shoots goes on among its like, and a rosette tree, a palm,
 *  among palms. A legend with a light of its own is nobody's kin, and a kin of
 *  one has nowhere to walk to. */
export const KIN: readonly (readonly Known[])[] = (() => {
  const kin = new Map<boolean, Known[]>();
  for (const tree of PRESETS) {
    const { family } = presetToParams(tree);
    if (family.supernatural.enabled) continue;
    const shoots = family.canopy.cauline > 0;
    kin.set(shoots, [...kin.get(shoots) ?? [], { id: tree.id, name: tree.name, family, rows: rowsOf(family) }]);
  }
  return [...kin.values()].filter(trees => trees.length > 1);
})();

/** A small seeded sequence of numbers from 0 to 1 (mulberry32). */
export function sequence(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = a + 0x6d2b79f5 | 0;
    let t = Math.imul(a ^ a >>> 15, a | 1);
    t = t + Math.imul(t ^ t >>> 7, t | 61) ^ t;
    return ((t ^ t >>> 14) >>> 0) / 0x1_0000_0000;
  };
}

/** The candidate a number stands for. Needs the renderer's module (`loadModule`). */
export function candidate(n: number, kin = KIN): GrowerParams {
  const next = sequence(n), width = PARAMETERS.length;
  const trees = kin[Math.floor(next() * kin.length)];
  const mixed = new Float64Array(width);
  let base = trees[0];
  for (const part of PARTS) {
    const a = Math.floor(next() * trees.length);
    const b = (a + 1 + Math.floor(next() * (trees.length - 1))) % trees.length;
    const t = next();
    const pair = new Float64Array(2 * width);
    pair.set(trees[a].rows);
    pair.set(trees[b].rows, width);
    const rows = blendRows(pair, Float64Array.of(1 - t, t));
    PART_OF.forEach((of, i) => { if (of === part) mixed[i] = rows[i]; });
    if (part === "habit") base = trees[a];
  }
  const seed = Math.floor(next() * (SEED_MAX + 1));
  PARAMETERS.forEach(({ path }, i) => {
    if (path === "/age") mixed[i] = Math.round(mixed[i]);
    if (path === "/skeleton/seed") mixed[i] = seed;
  });
  const family = written(base.family, mixed, base.rows);
  return { family, seed, preset: structuredClone(family) };
}

/** What the candidates are walked between, in four letters. A number means
 *  another tree once the known trees change, and a link made before says so. */
export const ERA = (() => {
  let hash = 0x811c9dc5;
  const text = CORE_VERSION + JSON.stringify(KIN.map(trees => trees.map(tree => tree.family)));
  for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 0x01000193);
  return (hash >>> 0).toString(36).padStart(4, "0").slice(-4);
})();

/** Whose leaf is nearest among the known trees: by the rows of the leaf, each
 *  against how far the known trees differ in it. */
export function leafOf(family: Family, trees = KIN.flat()): Known {
  const rows = rowsOf(family);
  const spans = PART_OF.map((part, i) => {
    const values = part === "leaf" ? trees.map(tree => tree.rows[i]).filter(v => !Number.isNaN(v)) : [];
    return values.length ? Math.max(...values) - Math.min(...values) : 0;
  });
  const apart = (tree: Known) => spans.reduce((sum, span, i) =>
    span > 0 && !Number.isNaN(rows[i]) && !Number.isNaN(tree.rows[i]) ? sum + ((rows[i] - tree.rows[i]) / span) ** 2 : sum, 0);
  return trees.reduce((near, tree) => apart(tree) < apart(near) ? tree : near);
}
