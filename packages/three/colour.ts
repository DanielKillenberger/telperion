/* Per-instance colour, the reference renderer's own rule in TypeScript.
 *
 * `vary` and `hueShift` are `crates/telperion-render/src/shaders/common.wgsl`'s
 * `vary` and `hue_shift`, and `instanceColours` is the hue and brightness line
 * of `foliage.wgsl`'s fragment: each placement draws two numbers from its own
 * index, turns the base colour about the grey axis by a hue offset between the
 * family's low and high, and scales it by one plus a brightness offset. */
import { eyeShare } from "./eye.generated";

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

/** Four linear floats a flower vertex: the petal, turned toward the eye at
 * its base as far as `share`, and what the eye leaves of the petal. White
 * without an eye, and on a fruit's skin (a coordinate of 2). */
export function eyeColours(coords: Float32Array, petal: Rgb, eye: Rgb, share: number): Float32Array {
  const out = new Float32Array(coords.length * 2).fill(1);
  if (share > 0) for (let i = 0; i < coords.length; i += 2) if (coords[i] <= 1) {
    const covered = eyeShare(coords[i], share, coords[i] > 0 ? 1 : 0, 0);
    out.set([...petal.map((c, k) => mix(c, eye[k], covered)), 1 - covered], 2 * i);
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

/** The same as a tint of a petal that `eyeColours` has coloured. No tint
 * lifts petal or eye past white, or past its own brightness: a hue turned
 * into a channel the petal lacks must not light the eye. */
export function petalTints(count: number, petal: Rgb, eye: Rgb, v: Variation): Float32Array {
  return instanceColours(count, petal, v).map((varied, i) => {
    const p = petal[i % 3], most = Math.max(1 / Math.max(p, eye[i % 3], 0.01), 1 + v.brightnessHigh);
    // A channel the petal lacks says nothing of the tint: there it tends to one.
    return Math.min((varied + 1e-3) / (p + 1e-3), most);
  });
}
