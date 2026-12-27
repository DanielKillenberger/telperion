/* What a new tree wears over its shape (`causes.ts`): bark, leaves and flowers
 * of its own. A leaf goes with the life it has in the wood's rows, and leaves
 * stand in pairs where branches do. Only the bark's fine grain is taken from
 * known trees, several at once, since its rows mean little apart. */

import { PARAMETERS } from "telperion/internal/parameters";
import { admit } from "@telperion/render/rows";
import type { Draw } from "./causes";
import { KIN, PART_OF } from "./space";

/** Red, green and blue of a hue in degrees, a saturation and a value. */
function hsv(hue: number, saturation: number, value: number): number[] {
  const sixth = (hue % 360 + 360) % 360 / 60;
  return [5, 3, 1].map(k => {
    const n = (k + sixth) % 6;
    return value * (1 - saturation * Math.max(0, Math.min(1, Math.min(n, 4 - n))));
  });
}
function colour({ put }: Draw, name: string, channels: number[]) {
  ["Red", "Green", "Blue"].forEach((channel, i) => put(`/material/${name}${channel}`, channels[i]));
}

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

function bark(draw: Draw) {
  const { rows, next, put, lin, log, asleep } = draw;
  const mix = shares(next), reach = 1 + 0.6 * next();
  PART_OF.forEach((part, i) => { if (part === "bark") rows[i] = beyond(i, mix, reach); });
  const hue = next() < 0.85 ? lin(8, 46) : lin(0, 360), pale = log(0.025, 0.8), rich = next() * 0.75 * (1 - 0.5 * pale);
  colour(draw, "bark", hsv(hue, rich, pale));
  colour(draw, "shoot", hsv(lin(0, 110), lin(0.2, 0.8), log(0.04, 0.3)));
  put("/surface/spiralGrain", asleep(0.6, () => lin(-0.6, 0.6)));
  put("/surface/cambialFluting", asleep(0.65, () => lin(0.1, 0.9)));
  put("/surface/flareRadius", lin(1.2, 3));
  put("/surface/flareFalloff", log(0.012, 0.06));
  put("/material/exfoliation", asleep(0.75, () => lin(0.2, 1)));
}

function leaf(draw: Draw) {
  const { next, at, put, lin, log, asleep } = draw;
  // From a needle to a broad blade, whole, lobed, toothed, or cut into leaflets.
  const years = at("/traits/wood/leafYears"), needle = next() < 0.12 + 0.12 * Math.min(4, years - 1);
  const long = needle ? log(0.015, 0.17) : log(0.035, 0.3), broad = needle ? log(0.02, 0.08) : log(0.14, 1.15);
  const cut = !needle && next() < 0.35, fan = cut && next() < 0.35;
  const leaflets = !cut ? 1 : fan ? 3 + 2 * Math.floor(next() * 4) : 3 + 2 * Math.floor(next() * 10);
  const one = long * leaflets ** -0.35, wide = one * (cut ? Math.min(broad, 0.6) : broad);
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
  put("/element/lobeDepth", lobes ? lin(0.2, 0.95) : 0);
  put("/element/palmate", lobes ? asleep(0.5, () => lin(0.5, 1)) : 0);
  const teeth = needle || lobes ? 0 : asleep(0.5, () => 6 + Math.floor(next() * 30));
  put("/element/serrationCount", teeth);
  put("/element/serrationDepth", teeth ? lin(0.1, 0.6) : 0);
  // The generator asks for sections enough to draw the lobes and teeth.
  put("/element/axialSegments", Math.max(5, 2 * lobes + 2, teeth ? 10 : 0));
  put("/element/crossSegments", needle ? 4 : 2);
  put("/canopy/leafletCount", leaflets);
  put("/canopy/rachisLength", cut ? (fan ? long * log(0.4, 1.1) : leaflets * wide * log(0.55, 1.1)) : 0);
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
  const tough = Math.min(1, Math.log(years) / 2), usual = next() < 0.72;
  const hue = usual ? lin(68, 145) : lin(0, 360), rich = usual ? lin(0.55, 0.92) : lin(0.3, 0.85);
  const light = log(0.09, 0.26) * (1 - 0.55 * tough);
  colour(draw, "leafFront", hsv(hue, rich, light));
  colour(draw, "leafBack", hsv(hue, rich * lin(0.4, 0.95), light * lin(1.1, 2)));
  colour(draw, "transmission", hsv(hue - 8, Math.min(0.95, rich * 1.1), Math.min(0.7, light * 3)));
  put("/material/transmissionStrength", 0.6 * (1 - tough));
  put("/material/thickness", 0.5 + 2.2 * tough);
  put("/material/cuticleGloss", 0.05 + 0.4 * next() * (0.4 + tough));
  put("/material/leafBackPubescence", asleep(0.7, next));
}

function flower(draw: Draw) {
  const { next, put, lin, log, asleep } = draw;
  // Any colour, any number of petals, alone or many on one stalk.
  const blooms = next() < 0.35;
  put("/bloom/flowering", blooms ? lin(0.3, 1) : 0);
  put("/bloom/lateralFlowering", blooms ? asleep(0.6, () => lin(0.05, 0.3)) : 0);
  put("/bloom/displayPhase", 0.5);
  put("/bloom/opens", lin(0.38, 0.46));
  put("/bloom/lasts", 0.12);
  put("/bloom/axillaryShare", asleep(0.5, next));
  const many = log(1, 14);
  put("/bloom/florets", many);
  put("/bloom/rachis", many > 3 ? asleep(0.4, () => log(0.02, 0.16)) : 0);
  put("/bloom/petals", 4 + Math.floor(next() * 5));
  const petal = log(0.007, 0.05) * many ** -0.3;
  put("/bloom/petalLength", petal);
  put("/bloom/petalWidth", petal * lin(0.35, 1));
  put("/bloom/corollaFusion", asleep(0.6, () => lin(0.2, 0.9)));
  put("/bloom/droop", asleep(0.5, () => lin(-0.6, 0.9)));
  put("/bloom/pedicel", log(0.006, 0.05));
  const hue = lin(0, 360), full = next() ** 0.7 * 0.8;
  colour(draw, "bloomFront", hsv(hue, full, lin(0.6, 0.98)));
  colour(draw, "bloomBack", hsv(hue, full * 0.7, lin(0.5, 0.9)));
  colour(draw, "bloomEye", hsv(hue + lin(-90, 90), 0.8, lin(0.1, 0.7)));
  put("/material/bloomEyeShare", asleep(0.5, () => lin(0.1, 0.35)));
}

export function dress(draw: Draw) {
  bark(draw);
  leaf(draw);
  flower(draw);
}
