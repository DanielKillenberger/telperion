/* ------------------------------------------------------------------ *
 * THE EXPLORER'S NEW TREES
 *
 * One number names one tree. What makes a tree's shape is drawn as causes: how
 * strongly its leader rules, when a shoot forks, how limbs are set, what they
 * do with weight and light, each anywhere in what the generator admits. Only
 * what a plant cannot have apart is drawn together: dense wood is stiff and
 * strong, a leaf that lives long costs more and keeps for less, and a stem that
 * stores water carries few stout shoots. No known tree says how it should look.
 * What no cause here names (roots, fine details) stands between known trees, as
 * the number's older tree has it (`candidate`).
 * ------------------------------------------------------------------ */

import { PARAMETERS } from "telperion/internal/parameters";
import type { GrowerParams } from "@telperion/render/params";
import { admit } from "@telperion/render/rows";
import { written } from "../tree-space";
import { dress } from "./dress";
import { candidate, rowsOf, sequence } from "./space";

const PLACE = new Map(PARAMETERS.map((row, i) => [row.path, i]));

/** A tree's rows as they are drawn, one after the other, from one sequence. */
export interface Draw {
  rows: Float64Array;
  next(): number;
  at(path: string): number;
  put(path: string, value: number): void;
  /** Evenly between two values, or evenly by ratio. */
  lin(low: number, high: number): number;
  log(low: number, high: number): number;
  /** Absent in so many trees out of one, and drawn in the rest. */
  asleep(share: number, draw: () => number): number;
}

function drawing(rows: Float64Array, next: () => number): Draw {
  const place = (path: string) => {
    const i = PLACE.get(path);
    if (i === undefined) throw Error("There is no row " + path);
    return i;
  };
  return {
    rows, next,
    at: path => rows[place(path)],
    put(path, value) {
      const i = place(path), kept = admit(PARAMETERS[i], value);
      if (kept === null) throw Error(`${path} cannot be ${value}`);
      rows[i] = kept;
    },
    lin: (low, high) => low + next() * (high - low),
    log: (low, high) => low * (high / low) ** next(),
    asleep(share, draw) { const value = draw(); return next() < share ? 0 : value; },
  };
}

function shape({ next, put, lin, log, asleep }: Draw) {
  const form = (name: string, value: number) => put("/traits/form/" + name, value);
  // How big it can get, how fast, and for how long it has grown.
  const tall = log(9, 140), age = Math.round(log(24, 110));
  form("heightScale", tall);
  form("shootMaxM", Math.max(0.25, Math.min(2.2, 0.14 * Math.sqrt(tall) * log(0.6, 1.8))));
  form("twigReachM", log(0.45, 1.9));
  put("/age", age);
  // How strongly the leader rules, how often it is lost, and when it lets go.
  form("apicalControl", lin(0.05, 0.95));
  form("sympodialAbort", next() ** 1.4);
  form("sympodialOrderDecay", asleep(0.4, next));
  form("apicalRelax", asleep(0.4, next));
  form("crownArrest", asleep(0.6, () => lin(0.25, 1)));
  form("apicalRelaxHeightM", asleep(0.4, () => tall * lin(0.06, 0.4)));
  // When and how shoots fork.
  form("branchReadiness", log(0.7, 14));
  form("paStepBranch", lin(0.08, 0.5));
  form("paAgingRate", log(0.002, 0.045));
  form("acrotonyStart", lin(0, 0.95));
  form("whorlStrength", asleep(0.6, () => lin(0.15, 1)));
  form("phyllotaxisRad", lin(0.8, Math.PI));
  form("oppositeBranching", asleep(0.65, () => lin(0.2, 1)));
  form("twigForkProb", lin(0.05, 1));
  // How limbs are set and turned.
  form("insertionRad", lin(0.25, 1.7));
  form("insertionPaSlope", lin(-0.6, 1.2));
  form("lateralAngleTarget", lin(-1.3, 1.45));
  form("lateralPitchHi", lin(-1.5, 1.4));
  form("lateralPlanarity", asleep(0.4, next));
  form("boughUpturn", asleep(0.4, () => lin(-1.3, 1.4)));
  form("upturnHalfM", log(0.4, 6));
  // What they do with gravity, light and their own weight.
  form("tropism", log(0.08, 5));
  form("tropismHi", log(0.04, 5));
  form("phototropism", next() ** 2 * 1.6);
  form("wanderRadPerM", log(0.08, 2.8));
  form("wanderHi", log(0.1, 3.2));
  put("/traits/wood/reactionStrain", asleep(0.35, () => lin(0, 3000)));
  form("shootOrthotropy", asleep(0.6, next));
  form("twigDroopLo", asleep(0.25, () => log(0.08, 5)));
  form("twigDroopHi", log(0.06, 5));
  form("twigSlenderness", log(90, 600));
  form("twigRadialScale", asleep(0.5, () => lin(0, 1.2)));
}

function wood({ next, at, put, lin, log }: Draw) {
  const row = (name: string, value: number) => put("/traits/wood/" + name, value);
  // Dense wood is heavy, stiff and strong.
  const dense = next();
  row("rhoDry", 230 + 720 * dense);
  row("rhoGreen", 880 + 330 * dense);
  row("moeGpa", (3.6 + 13 * dense) * log(0.85, 1.18));
  row("workingStressMpa", (7 + 11 * dense) * log(0.85, 1.18));
  row("sapwoodRingsLo", log(8, 70));
  row("sapwoodRingsHi", at("/traits/wood/sapwoodRingsLo") * lin(1, 1.5));
  const carries = log(0.14, 0.6);
  row("leafPerSapwoodLo", carries);
  row("leafPerSapwoodHi", carries * log(0.8, 1.4));
  // A leaf that lives long costs more to make and less to keep, and every leaf
  // earns more than it costs, or nothing grows.
  const years = next() < 0.6 ? 1 : log(1.3, 8), dear = 0.04 * years ** 0.45 * log(0.72, 1.4);
  const dark = 0.9 * years ** -0.55, half = log(0.05, 0.25);
  const roots = at("/traits/wood/fineRootRatio"), keep = at("/traits/wood/frootMaintRate");
  const cost = 1.25 * dear * (1 + roots) / years + dear * (dark + roots * keep);
  row("leafYears", years);
  row("lmaC", dear);
  row("leafWetKgM2", 0.15 + 2.6 * (dear - 0.03));
  row("leafDarkRespRate", dark);
  row("lightHalf", half);
  row("pMax", cost * (1 + half) * lin(2.3, 4.2));
  row("extinctionK", lin(0.38, 0.75));
}

function foot({ next, at, put, lin, log, asleep }: Draw) {
  const form = (name: string, value: number) => put("/traits/form/" + name, value);
  // Whether it stands on one stem or many, and how close its neighbours stood.
  form("basitony", asleep(0.7, () => lin(0.15, 1)));
  form("basalStoolSpread", asleep(0.8, next));
  form("basalBudRelease", asleep(0.8, next));
  form("basalDecumbency", asleep(0.85, () => lin(0, 0.5)));
  form("neighbourCloseness", asleep(0.2, () => (next() + next()) / 2));
  form("budStockPerM", log(4, 150));
  form("budDecayRate", log(0.015, 0.15));
  // A stem that stores water is thick, with few, stout shoots, and is shown
  // before it is old.
  const stores = asleep(0.88, () => log(0.5, 9));
  put("/traits/wood/storageParenchyma", stores);
  if (stores > 0) {
    put("/age", Math.min(at("/age"), 45));
    form("twigReachM", 1.5);
    form("twigForkProb", 0.05 + 0.25 * next());
  }
  put("/traits/wood/storageFocus", next());
  // How far a limb gives under its load: at once, and over the years.
  put("/traits/wood/limbMoeShare", lin(0.25, 1));
  put("/traits/wood/creepRatio", lin(0.3, 2.5));
}

/** The tree a number stands for. Needs the renderer's module (`loadModule`). */
export function newTree(n: number): GrowerParams {
  const { family: ground, seed } = candidate(n), own = rowsOf(ground), rows = own.slice();
  const draw = drawing(rows, sequence(n));
  shape(draw);
  wood(draw);
  foot(draw);
  dress(drawing(rows, sequence(n ^ 0x2545f491)), drawing(rows, sequence(n ^ 0x1b873593)));
  const family = written(ground, rows, own);
  return { family, seed, preset: structuredClone(family) };
}
