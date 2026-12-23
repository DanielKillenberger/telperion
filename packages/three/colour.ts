/* Per-instance colour, the reference renderer's own rule in TypeScript.
 *
 * `vary` and `hueShift` are `crates/telperion-render/src/shaders/common.wgsl`'s
 * `vary` and `hue_shift`, and `instanceColours` is the hue and brightness line
 * of `foliage.wgsl`'s fragment: each placement draws two numbers from its own
 * index, turns the base colour about the grey axis by a hue offset between the
 * family's low and high, and scales it by one plus a brightness offset. */

export type Rgb = readonly [number, number, number];
/** The family's variation rows: hue offsets in turns, brightness offsets about one. */
export interface Variation { hueLow: number; hueHigh: number; brightnessLow: number; brightnessHigh: number }

/** Two numbers in [0, 1) a placement draws from its index, as `vary(id)`. */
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

/** A colour no channel of which is quite zero, so that it can be tinted. */
export const lifted = (rgb: Rgb) => rgb.map(c => Math.max(c, 0.01)) as unknown as Rgb;

/** The share of `footprint` about `at` between `low` and `high`, as
 * `foliage.wgsl`'s `band`. */
export function band(at: number, low: number, high: number, footprint: number): number {
  const half = 0.5 * Math.max(footprint, 1e-6), start = Math.max(at - half, 0), end = Math.min(at + half, 1);
  return Math.max(Math.min(end, high) - Math.max(start, low), 0) / Math.max(end - start, 1e-12);
}

/** Three linear floats a flower vertex, over the petal's own `lifted` colour:
 * the eye the reference renderer puts at a petal's base, as far as `share`. */
export function eyeColours(coords: Float32Array, petal: Rgb, eye: Rgb, share: number): Float32Array {
  const out = new Float32Array(coords.length / 2 * 3).fill(1);
  if (share > 0) for (let i = 0; i < out.length; i++) {
    const c = i % 3, along = coords[(i - c) / 3 * 2];
    out[i] = mix(1, eye[c] / lifted(petal)[c], band(along, 0, share, along > 0 ? Math.min(0.21, share) : 0));
  }
  return out;
}

/** Three linear floats a placement: `base` varied by the placement's index. */
export function instanceColours(count: number, base: Rgb, v: Variation): Float32Array {
  const out = new Float32Array(count * 3);
  for (let i = 0; i < count; i++) {
    const [h, l] = vary(i);
    const brightness = 1 + mix(v.brightnessLow, v.brightnessHigh, l);
    const turned = hueShift(base, mix(v.hueLow, v.hueHigh, h));
    for (let c = 0; c < 3; c++) out[i * 3 + c] = unit(turned[c] * brightness);
  }
  return out;
}
