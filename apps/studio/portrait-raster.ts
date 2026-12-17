import type { Family, TreeOutput } from "telperion";
import { LEAF_WORDS, leafPosition, leafRotation, leafScale, leafWords, type Vector } from "telperion";

export const SIZE = 180;

function colors(family: Family) {
  const { material: m, supernatural: magic } = family;
  const surface = magic.enabled ? { ...m, ...magic.material } : m;
  const leaf = [surface.leafFrontRed, surface.leafFrontGreen, surface.leafFrontBlue];
  if (magic.enabled) {
    const back = [magic.backRed, magic.backGreen, magic.backBlue];
    const edge = [surface.marginRed, surface.marginGreen, surface.marginBlue];
    for (let i = 0; i < 3; i++) {
      leaf[i] += 0.42 * (back[i] * magic.backReflectance + edge[i] * magic.marginReflectance);
    }
  }
  // Lift linear reflectances for the dark card background.
  const display = (channels: number[]) => {
    const exposure = 356 / Math.sqrt(1 + 4 * Math.max(...channels));
    return channels.map(n => exposure * Math.sqrt(n));
  };
  return {
    shoot: display([m.shootRed, m.shootGreen, m.shootBlue]),
    bark: display([m.barkRed, m.barkGreen, m.barkBlue]),
    leaf: display(leaf),
    withered: display([m.leafDeadRed, m.leafDeadGreen, m.leafDeadBlue]),
    fruit: (t: number) => display([m.fruitRed, m.fruitGreen, m.fruitBlue].map((v, k) => v * t + [0.10, 0.24, 0.028][k] * (1 - t))),
    bloom: display([m.bloomFrontRed, m.bloomFrontGreen, m.bloomFrontBlue]),
  };
}

// Orthographic side view. The depth buffer lets twigs and leaves interleave
// without sorting hundreds of thousands of tiny marks or creating GPU state.
export function portrait(family: Family, tree: TreeOutput, size = SIZE): Uint8ClampedArray<ArrayBuffer> {
  if (!tree.structure || !tree.foliage) throw Error("A portrait needs structure and foliage");
  const { values: v, topology } = tree.structure;
  const { bounds } = tree.foliage;
  let left = bounds?.min[0] ?? 0, right = bounds?.max[0] ?? 0;
  let bottom = bounds?.min[1] ?? 0, top = bounds?.max[1] ?? 0;
  for (let i = 0; i < v.length; i += 6) {
    left = Math.min(left, v[i] - v[i + 3]);
    right = Math.max(right, v[i] + v[i + 3]);
    bottom = Math.min(bottom, v[i + 1]);
    top = Math.max(top, v[i + 1]);
  }
  const scale = (size - 10) / Math.max(right - left, top - bottom, 0.001);
  const cx = (size - (left + right) * scale) / 2;
  const cy = (size + (top + bottom) * scale) / 2;
  const pixels = new Uint8ClampedArray(size * size * 4);
  const depth = new Float32Array(size * size).fill(-Infinity);
  const palette = colors(family);

  // A lit disc, with sub-pixel twigs and leaves widened to survive downsampling.
  function dab(x: number, y: number, z: number, r: number, rgb: number[], light: number) {
    for (let j = Math.max(0, Math.ceil(y-r)); j <= y+r && j < size; j++) {
      for (let i = Math.max(0, Math.ceil(x-r)); i <= x+r && i < size; i++) {
        const index = j * size + i;
        const dx = i-x, dy = j-y;
        if (depth[index] >= z || dx*dx + dy*dy > r*r) continue;
        depth[index] = z;
        const shade = light * (1 - 0.18 * (dx + dy) / r);
        pixels[4 * index] = rgb[0] * shade;
        pixels[4 * index + 1] = rgb[1] * shade;
        pixels[4 * index + 2] = rgb[2] * shade;
        pixels[4 * index + 3] = 255;
      }
    }
  }

  for (let i = 0; i < v.length; i += 6) {
    const parent = topology[i / 2];
    if (parent === 0xffffffff) continue;
    const p = parent * 6;
    const dx = v[i] - v[p], dy = v[i + 1] - v[p + 1], dz = v[i + 2] - v[p + 2];
    const steps = Math.ceil(Math.hypot(dx, dy) * scale) || 1;
    for (let k = 0; k <= steps; k++) {
      const t = k / steps;
      const radius = v[i + 4] * (1 - t) + v[i + 3] * t;
      dab(cx + (v[p] + t * dx) * scale, cy - (v[p + 1] + t * dy) * scale, v[p + 2] + t * dz,
        Math.max(0.57, radius * scale), radius < family.material.shootRadius ? palette.shoot : palette.bark, 1.18);
    }
  }

  function foliage(batch: TreeOutput["foliage"] | TreeOutput["organ"], bloom: boolean) {
    if (!batch?.reference) return;
    // Use the generated prototype's length, including any override.
    let length = 0, skinRadius = 0, skinHeight = 0;
    const state = bloom ? tree.organ?.development : undefined;
    for (let i = 1; i < batch.positions.length; i += 3) {
      if (state && tree.organ?.coords?.[(i - 1) / 3 * 2] === 2) {
        skinRadius = Math.max(skinRadius, Math.abs(batch.positions[i - 1]));
        skinHeight = Math.max(skinHeight, batch.positions[i]);
        continue;
      }
      length = Math.max(length, batch.positions[i]);
    }
    for (let i = 0; i < batch.leaves.length / LEAF_WORDS; i++) {
      const words = leafWords(batch.leaves, i);
      // The sign bit marks a stalk in the organ buffer and a dead leaf
      // in foliage. leafScale returns the magnitude for both.
      const marked = (words[2] & 0x80000000) !== 0;
      if (bloom && marked) continue;
      const tint = bloom ? palette.bloom : marked ? palette.withered : palette.leaf;
      const [x, y, z] = leafPosition(words, batch.reference);
      const axis: Vector = leafRotation(words)[1];
      const light = 1.05 + 0.83 * (y - bottom) / (top - bottom || 1) + 0.42 * axis[1] - 0.35 * axis[0];
      if (state) {
        const growth = leafScale(words) * ((state[i] >>> 8) & 255) / 255;
        const radius = skinRadius * growth;
        if (radius) {
          const centre = 0.5 * skinHeight * growth;
          dab(cx + (x + centre * axis[0]) * scale, cy - (y + centre * axis[1]) * scale,
            z + centre * axis[2], Math.max(0.65, radius * scale),
            palette.fruit(((state[i] >>> 16) & 255) / 255), light);
        }
      }
      const size = leafScale(words) * length * (state ? (state[i] & 255) / 255 : 1);
      const steps = Math.ceil(size * scale);
      for (let k = 0; k < steps; k++) {
        const along = size * k / steps;
        dab(cx + (x + along * axis[0]) * scale, cy - (y + along * axis[1]) * scale, z + along * axis[2],
          bloom ? 1.1 : 1.45, tint, light);
      }
    }
  }
  foliage(tree.foliage, false);
  foliage(tree.organ, true);
  return pixels;
}
