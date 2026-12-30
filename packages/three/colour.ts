/* Per-instance colour, the reference renderer's own rule in TypeScript.
 *
 * `vary` and `hueShift` are `crates/telperion-render/src/shaders/common.wgsl`'s
 * `vary` and `hue_shift`, and `instanceColours` is the hue and brightness line
 * of `foliage.wgsl`'s fragment: each placement draws two numbers from its own
 * seed, a leaf's key or a flower's index, turns the base colour about the
 * grey axis by a hue offset between the family's low and high, and scales it
 * by one plus a brightness offset. */

export type Rgb = readonly [number, number, number];
/** The family's variation rows: hue offsets in turns, brightness offsets about one. */
export interface Variation { hueLow: number; hueHigh: number; brightnessLow: number; brightnessHigh: number }

/** Two numbers in [0, 1) a placement draws from its seed, as `vary(id)`. */
export function vary(id: number): [number, number] {
  let h = (Math.imul(id, 747796405) + 2891336453) >>> 0;
  h = Math.imul((h >>> ((h >>> 28) + 4)) ^ h, 277803737) >>> 0;
  h = (h ^ (h >>> 22)) >>> 0;
  const second = Math.imul(h ^ 61, 2654435761) >>> 0;
  return [(h >>> 8) / 16777216, (second >>> 8) / 16777216];
}

/** A colour turned about the grey axis by a fraction of the colour circle
 * (Rodrigues' rotation), as `hue_shift`. */
export function hueShift([r, g, b]: Rgb, turns: number): [number, number, number] {
  const k = 1 / Math.sqrt(3);
  const angle = turns * 2 * Math.PI, c = Math.cos(angle), s = Math.sin(angle);
  const along = k * k * (r + g + b) * (1 - c);
  return [r * c + k * (b - g) * s + along, g * c + k * (r - b) * s + along, b * c + k * (g - r) * s + along];
}

const mix = (low: number, high: number, t: number) => low + (high - low) * t;
const unit = (v: number) => Math.min(1, Math.max(0, v));

/** The linear colour of one placement: `base` varied by its seed. */
export function placementColour(seed: number, base: Rgb, v: Variation): [number, number, number] {
  const [h, l] = vary(seed);
  const brightness = 1 + mix(v.brightnessLow, v.brightnessHigh, l);
  const [r, g, b] = hueShift(base, mix(v.hueLow, v.hueHigh, h));
  return [unit(r * brightness), unit(g * brightness), unit(b * brightness)];
}

/** Three unorm16 a wood vertex: the family's bark turned toward its mature
 * bark and its young shoot by the vertex's own two shares (`barkAges`). */
export function woodColours(ages: Uint8Array, bark: Rgb, mature: Rgb, shoot: Rgb): Uint16Array {
  const out = new Uint16Array(ages.length / 2 * 3);
  for (let i = 0; i < out.length; i++) {
    const c = i % 3, k = (i - c) / 3 * 2;
    out[i] = 65535 * unit(mix(mix(bark[c], mature[c], ages[k] / 255), shoot[c], ages[k + 1] / 255));
  }
  return out;
}

/** A prickle's cork above its foot, `THORN_CORK` of `thorn.wgsl`. */
const CORK: Rgb = [0.29, 0.255, 0.22];

/** Three linear floats a vertex of a prickle, from the bark's own colour at its
 * foot to cork a third of the way up, as `foliage.wgsl` colours one. */
export function corkColours(up: Float32Array, bark: Rgb): Float32Array {
  const out = new Float32Array(up.length * 3);
  for (let i = 0; i < out.length; i++) {
    const c = i % 3, t = unit(up[(i - c) / 3] / 0.35);
    out[i] = mix(bark[c], CORK[c], t * t * (3 - 2 * t));
  }
  return out;
}

/** What placement `i` is varied by. */
export type Seed = (i: number) => number;
/** A flower's: its place in the list. */
export const counted: Seed = i => i;

/** Three linear floats a placement, `placementColour`'s. */
export function instanceColours(count: number, base: Rgb, v: Variation, seed = counted): Float32Array {
  const out = new Float32Array(count * 3);
  for (let i = 0; i < count; i++) out.set(placementColour(seed(i), base, v), i * 3);
  return out;
}
