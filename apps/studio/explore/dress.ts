/* What a new tree wears over its shape (`causes.ts`): bark, leaves and flowers
 * of its own. A leaf goes with the life it has in the wood's rows, and leaves
 * stand in pairs where branches do. Only the bark's fine grain is taken from
 * known trees, several at once, since its rows mean little apart. Colours come
 * from what stains a plant (`pigments.ts`). */

import { PARAMETERS } from "telperion/internal/parameters";
import { admit } from "@telperion/render/rows";
import type { Draw } from "./causes";
import { barkColours, leafColours, petalColours } from "./pigments";
import { KIN, PART_OF } from "./space";

/** Four of the known trees by random shares. */
function shares(next: () => number): number[] {
  const trees = KIN[0], taken = new Set<number>();
  while (taken.size < Math.min(4, trees.length)) taken.add(Math.floor(next() * trees.length));
  const raw = trees.map((_, i) => taken.has(i) ? -Math.log(1 - next()) : 0), sum = raw.reduce((a, b) => a + b);
  return raw.map(share => share / sum);
}

/** A row as several known trees have it together, `reach` times as far from
 *  the middle of all; by ratio where it spans more than a doubling. */
function beyond(i: number, mix: readonly number[], reach: number): number {
  const row = PARAMETERS[i], values = KIN[0].map(tree => tree.rows[i]);
  if (row.kind === "switch" || values.some(Number.isNaN)) return values[0];
  const low = Math.min(...values), high = Math.max(...values);
  if (low === high) return low;
  const ratio = low > 0 && high / low > 2, to = (v: number) => ratio ? Math.log(v) : v;
  const middle = values.reduce((sum, v) => sum + to(v), 0) / values.length;
  const mixed = values.reduce((sum, v, k) => sum + to(v) * mix[k], 0);
  const out = middle + reach * (mixed - middle);
  return admit(row, ratio ? Math.exp(out) : out) ?? mixed;
}

function bark(draw: Draw, dyes: Draw) {
  const { rows, next, put, lin, log, asleep } = draw;
  const mix = shares(next), reach = 1 + 0.6 * next();
  PART_OF.forEach((part, i) => { if (part === "bark") rows[i] = beyond(i, mix, reach); });
  put("/surface/spiralGrain", asleep(0.6, () => lin(-0.6, 0.6)));
  put("/surface/cambialFluting", asleep(0.65, () => lin(0.1, 0.9)));
  put("/surface/flareRadius", lin(1.2, 3));
  put("/surface/flareFalloff", log(0.012, 0.06));
  const peel = asleep(0.7, () => lin(0.2, 1));
  put("/material/barkShedding", peel);
  barkColours(dyes, peel);
}

/** Whether its leaves are turning, too. */
function leaf(draw: Draw, dyes: Draw): boolean {
  const { next, at, put, lin, log, asleep } = draw;
  // From a needle to a broad blade, whole, lobed, toothed, or cut into leaflets.
  const years = at("/traits/wood/leafYears"), needle = next() < 0.12 + 0.12 * Math.min(4, years - 1);
  // A needle is a millimetre or a few across, however long.
  const long = needle ? log(0.015, 0.17) : log(0.045, 0.3), broad = needle ? log(0.0013, 0.004) / long : log(0.2, 1.15);
  const cut = !needle && next() < 0.35, fan = cut && next() < 0.35;
  const leaflets = !cut ? 1 : fan ? 3 + 2 * Math.floor(next() * 4) : 3 + 2 * Math.floor(next() * 10);
  // A leaf in leaflets is a large one: each leaflet is near a whole leaf's size.
  const one = cut ? log(0.05, 0.17) * (7 / leaflets) ** 0.3 : long, wide = one * (cut ? lin(0.3, 0.65) : broad);
  put("/canopy/size", needle ? log(1.2, 2.2) : 1);
  put("/element/length", one);
  put("/element/width", wide);
  put("/element/connectorLength", long * log(0.03, 0.5));
  put("/element/sectionRoundness", needle ? lin(0.4, 1) : 0);
  put("/element/widestAt", needle ? 0.2 : lin(0.2, 0.75));
  put("/element/baseFullness", needle ? 0.2 : lin(0.3, 1));
  put("/element/tipSharpness", needle ? 0.2 : log(0.5, 2.2));
  put("/element/cup", lin(-0.1, 0.5));
  put("/element/curl", lin(-0.1, 0.6));
  const lobes = needle || cut ? 0 : asleep(0.6, () => 3 + Math.floor(next() * 6));
  put("/element/lobeCount", lobes);
  const depth = lobes ? lin(0.2, 0.95) : 0, rays = lobes ? asleep(0.5, () => lin(0.5, 1)) : 0;
  // The more the leaf is rays, the deeper they are parted; rays end pointed, side lobes round.
  put("/element/lobeDepth", rays ? depth + (1 - depth) * (2 * rays - 1) : depth);
  put("/element/palmate", rays);
  put("/element/lobeBluntness", lobes && !rays ? 1 : 0);
  const teeth = needle || lobes ? 0 : asleep(0.5, () => 6 + Math.floor(next() * 30));
  put("/element/serrationCount", teeth);
  put("/element/serrationDepth", teeth ? lin(0.1, 0.6) : 0);
  // Sections enough for the mesh to follow the lobes and teeth.
  put("/element/axialSegments", Math.max(5, 2 * lobes + 2, teeth ? 10 : 0));
  put("/element/crossSegments", needle ? 4 : 2);
  put("/canopy/leafletCount", leaflets);
  put("/canopy/rachisLength", cut ? (fan ? one * log(0.4, 1.3) : leaflets * wide * log(0.55, 1.1)) : 0);
  put("/canopy/leafletFanSpread", fan ? 1 : 0);
  put("/canopy/leafletPitch", lin(35, 80));
  put("/canopy/terminalLeaflet", cut ? 1 : 0);
  put("/canopy/leafletTaper", cut ? lin(0, 0.6) : 0);
  // Buds set in pairs pair the branches and the leaves alike.
  put("/canopy/oppositeLeaves", at("/traits/form/oppositeBranching") > 0.15 ? 1 : 0);
  put("/canopy/apicalTuft", asleep(0.7, () => lin(0.2, 1)));
  put("/canopy/sprayFlatten", needle ? asleep(0.5, () => lin(0.4, 1)) : 0);
  put("/canopy/scatter", lin(5, 70));
  put("/canopy/upward", lin(-0.9, 0.7));
  put("/canopy/outward", lin(-0.2, 0.8));
  put("/canopy/forwardLean", lin(0, 0.8));
  put("/canopy/surfaceContact", needle ? 1 : 0);
  put("/canopy/leafSplay", 0);
  // Kept for years it is thick, dark and glossy; a year's leaf is thin and lets light through.
  const tough = Math.min(1, Math.log(years) / 2);
  put("/material/transmissionStrength", 0.6 * (1 - tough));
  put("/material/thickness", 0.5 + 2.2 * tough);
  put("/material/cuticleGloss", 0.05 + 0.4 * next() * (0.4 + tough));
  const down = asleep(0.7, next);
  put("/material/leafBackPubescence", down);
  return leafColours(dyes, years, down);
}

function flower(draw: Draw, dyes: Draw, turning: boolean) {
  const { next, put, lin, log, asleep } = draw;
  // Any number of petals, alone or many on one stalk, and seldom in autumn.
  const blooms = next() < (turning ? 0.05 : 0.45);
  put("/bloom/flowering", blooms ? lin(0.4, 1) : 0);
  put("/bloom/lateralFlowering", blooms ? asleep(0.6, () => lin(0.05, 0.3)) : 0);
  put("/bloom/displayPhase", 0.5);
  put("/bloom/opens", lin(0.38, 0.46));
  put("/bloom/lasts", 0.12);
  put("/bloom/axillaryShare", asleep(0.5, next));
  const many = log(1, 14);
  put("/bloom/florets", many);
  put("/bloom/rachis", many > 3 ? asleep(0.4, () => log(0.02, 0.16)) : 0);
  put("/bloom/petals", 4 + Math.floor(next() * 5));
  const petal = log(0.01, 0.055) * many ** -0.3;
  put("/bloom/petalLength", petal);
  put("/bloom/petalWidth", petal * lin(0.35, 1));
  put("/bloom/corollaFusion", asleep(0.6, () => lin(0.2, 0.9)));
  put("/bloom/droop", asleep(0.5, () => lin(-0.6, 0.9)));
  put("/bloom/pedicel", log(0.006, 0.05));
  petalColours(dyes);
  put("/material/bloomEyeShare", asleep(0.5, () => lin(0.1, 0.35)));
}

/** `dyes` draws the colours alone, so that no colour moves a leaf. */
export function dress(draw: Draw, dyes: Draw) {
  bark(draw, dyes);
  flower(draw, dyes, leaf(draw, dyes));
}
