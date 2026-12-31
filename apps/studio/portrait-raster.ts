import type { Family, TreeOutput } from "telperion";
import { LEAF_WORDS, leafPosition, leafRotation, leafScale, leafWords, type Vector } from "telperion";

export const SIZE = 180;
/** Projected pixels of width above which a leaf shows its own outline. */
const BROAD = 2.9;
/** Depth over breadth below which a crown is flat, and shown from its broad side. */
const FLAT = 0.4;

const smooth = (from: number, span: number, x: number) => {
  const t = Math.min(1, Math.max(0, (x - from) / Math.max(span, 1e-6)));
  return t * t * (3 - 2 * t);
};

function colors(family: Family) {
  const { material: m, bloom: b, supernatural: magic } = family;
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
    // The renderer's rule (material_math.wgsl, bark_age_eval): thick, low wood
    // wears the old bark, and wood thinner than `shootRadius` is still green.
    wood(radius: number, height: number) {
      const grown = m.matureRadius > 0 ? smooth(m.matureRadius, m.matureSpan, radius) : 1;
      const low = m.upperBarkHeight > 0 ? 1 - smooth(m.upperBarkHeight, m.upperBarkSpan, height) : 1;
      const old = m.matureRadius > 0 || m.upperBarkHeight > 0 ? grown * low : 0;
      const young = m.shootRadius > 0 ? 1 - smooth(m.shootRadius, m.shootRadius, radius) : 0;
      const channel = (bark: number, mature: number, shoot: number) =>
        (bark * (1 - old) + mature * old) * (1 - young) + shoot * young;
      return display([channel(m.barkRed, m.matureRed, m.shootRed),
        channel(m.barkGreen, m.matureGreen, m.shootGreen), channel(m.barkBlue, m.matureBlue, m.shootBlue)]);
    },
    leaf: display(leaf),
    // The renderer's rule (material_math.wgsl, leaf_senescence and leaf_season):
    // a leaf high under the sky turns first, through gold or crimson to dead.
    autumn(clock: number, sky: number, across: number) {
      const progress = Math.min(1, Math.max(0, (clock - 0.38 * (1 - sky) - 0.08 * (1 + across)) / 0.46));
      const red = b.anthocyanin * smooth(0.02, 0.72, sky) * smooth(0.08, 0.4, progress);
      const turned = smooth(0, 0.42, progress), dead = smooth(0.67, 0.29, progress);
      const gold = [0.72, 0.40, 0.024], crimson = [0.57, 0.018, 0.008];
      const last = [m.leafDeadRed, m.leafDeadGreen, m.leafDeadBlue];
      return display(leaf.map((green, i) =>
        (green * (1 - turned) + (gold[i] * (1 - red) + crimson[i] * red) * turned) * (1 - dead) + last[i] * dead));
    },
    withered: display([m.leafDeadRed, m.leafDeadGreen, m.leafDeadBlue]),
    fruit: (t: number) => display([m.fruitRed, m.fruitGreen, m.fruitBlue].map((v, k) => v * t + [0.10, 0.24, 0.028][k] * (1 - t))),
    bloom: display([m.bloomFrontRed, m.bloomFrontGreen, m.bloomFrontBlue]),
  };
}

type Batch = NonNullable<TreeOutput["foliage"] | TreeOutput["organ"]>;

/** How finely a blade is sampled across its longer side, and so the most
 * pixels it is resolved to. */
const FINE = 128;

/** A leaf or flower prototype as the marks a portrait draws it with. */
interface Blade {
  length: number;
  width: number;
  /** The longer of the two. */
  extent: number;
  /** The blade as points a pixel or less apart where its extent is `pixels`:
   * x, y, z in the prototype's own frame, three numbers a point. */
  marks(pixels: number): Float32Array;
}

/** Reads the prototype's outline from its triangles; the few pixels a leaf
 * takes do not show the lobes a mask would cut. `skip` names vertices that
 * are not blade, such as a fruit's skin. */
function blade(batch: Batch, skip: (vertex: number) => boolean): Blade {
  const { positions, indices } = batch;
  let length = 0, left = 0, right = 0;
  for (let i = 0; i < positions.length / 3; i++) {
    if (skip(i)) continue;
    length = Math.max(length, positions[3 * i + 1]);
    left = Math.min(left, positions[3 * i]);
    right = Math.max(right, positions[3 * i]);
  }
  const width = right - left, extent = Math.max(length, width);
  const levels = new Map<number, Float32Array>();
  return {
    length, width, extent,
    marks(pixels) {
      // Half octaves, so that a crown of many leaf sizes shares a few levels.
      const level = Math.min(FINE, Math.ceil(2 ** (Math.ceil(2 * Math.log2(pixels)) / 2)));
      let found = levels.get(level);
      if (!found) {
        const cell = extent / level;
        levels.set(level, found = thin(sample(batch, cell / 2, skip), cell));
      }
      return found;
    },
  };
}

/** Points inside every triangle, no further apart than `step`. */
function sample({ positions: p, indices }: Batch, step: number, skip: (vertex: number) => boolean): number[] {
  const points: number[] = [];
  for (let t = 0; t < indices.length; t += 3) {
    const [a, b, c] = indices.subarray(t, t + 3);
    if (skip(a)) continue;
    const edge = (i: number, j: number) =>
      Math.hypot(p[3 * i] - p[3 * j], p[3 * i + 1] - p[3 * j + 1], p[3 * i + 2] - p[3 * j + 2]);
    const n = Math.ceil(Math.max(edge(a, b), edge(b, c), edge(c, a)) / step) || 1;
    for (let i = 0; i < n; i++) for (let j = 0; j < n - i; j++) {
      const u = (i + 1 / 3) / n, v = (j + 1 / 3) / n;
      const mix = (k: number) => p[3 * a + k] * (1 - u - v) + p[3 * b + k] * u + p[3 * c + k] * v;
      points.push(mix(0), mix(1), mix(2));
    }
  }
  return points;
}

/** One point for each occupied cell of a grid, at the middle of what lies in
 * it, so that a leaflet narrower than a cell keeps its place. */
function thin(points: number[], cell: number): Float32Array {
  const cells = new Map<number, [number, number, number, number]>();
  for (let i = 0; i < points.length; i += 3) {
    const [x, y, z] = [points[i], points[i + 1], points[i + 2]];
    // A blade is under two thousand cells either way, so three indices fit one key.
    const key = [x, y, z].reduce((sum, at) => 4096 * sum + Math.floor(at / cell) + 2048, 0);
    const sum = cells.get(key);
    if (sum) { sum[0] += x; sum[1] += y; sum[2] += z; sum[3]++; } else cells.set(key, [x, y, z, 1]);
  }
  return Float32Array.from([...cells.values()].flatMap(([x, y, z, n]) => [x / n, y / n, z / n]));
}

/** How far the tree's autumn has come, 0 to 1, as the core reads it
 * (convert.rs, `annual`). */
function autumnClock({ age, bloom: b }: Family): number {
  const phase = (age % 1 + b.displayPhase + b.seasonAdvance) % 1;
  return Math.min(1, Math.max(0, (phase - b.senescence) / b.senescenceDuration));
}

/** The turn about the trunk, as a cosine and a sine, that shows a flat crown
 * (a traveller's palm's fan) from its broad side; any other keeps its own. */
function broadside(leaves: NonNullable<TreeOutput["foliage"]>, length: number): [number, number] {
  const count = leaves.leaves.length / LEAF_WORDS;
  if (!leaves.reference || !count) return [1, 0];
  let sx = 0, sz = 0, xx = 0, xz = 0, zz = 0;
  for (let i = 0; i < count; i++) {
    const words = leafWords(leaves.leaves, i), at = leafPosition(words, leaves.reference);
    const axis = leafRotation(words)[1], reach = leafScale(words) * length;
    const x = at[0] + reach * axis[0], z = at[2] + reach * axis[2];
    sx += x; sz += z; xx += x * x; xz += x * z; zz += z * z;
  }
  xx -= sx * sx / count; xz -= sx * sz / count; zz -= sz * sz / count;
  const spread = Math.hypot(xx - zz, 2 * xz);
  if (xx + zz - spread > FLAT * FLAT * (xx + zz + spread)) return [1, 0];
  const angle = Math.atan2(2 * xz, xx - zz) / 2;
  return [Math.cos(angle), Math.sin(angle)];
}

// Orthographic side view. The depth buffer lets twigs and leaves interleave
// without sorting hundreds of thousands of tiny marks or creating GPU state.
export function portrait(family: Family, tree: TreeOutput, size = SIZE, dusk = false): Uint8ClampedArray<ArrayBuffer> {
  if (!tree.structure || !tree.foliage) throw Error("A portrait needs structure and foliage");
  const { values: v, topology, roots } = tree.structure;
  const { stations: s, ends } = roots;
  const { bounds } = tree.foliage;
  const leaf = blade(tree.foliage, () => false);
  // Match the clearing's camera (Shot::default in shot.rs). The small
  // previews can omit perspective, but a turn changes the silhouette.
  const yaw = -115 * Math.PI / 180, pitch = dusk ? 13.415 * Math.PI / 180 : 0;
  const [cos, sin] = dusk ? [Math.cos(yaw), Math.sin(yaw)] : broadside(tree.foliage, leaf.length);
  const up = Math.cos(pitch), rise = Math.sin(pitch);
  const turn = ([x, y, z]: Vector): Vector => {
    const depth = z * cos - x * sin;
    return [x * cos + z * sin, y * up - depth * rise, y * rise + depth * up];
  };
  const corners = bounds ? [bounds.min, bounds.max].flatMap(a =>
    [bounds.min, bounds.max].map(b => turn([a[0], 0, b[2]])[0])) : [0];
  let left = Math.min(...corners), right = Math.max(...corners);
  // The tree stands on its ground, and nothing below it shows.
  const bottom = v[1];
  let top = bounds?.max[1] ?? 0;
  for (let i = 0; i < v.length; i += 6) {
    const [x, y] = turn([v[i], v[i + 1], v[i + 2]]);
    left = Math.min(left, x - v[i + 3]);
    right = Math.max(right, x + v[i + 3]);
    top = Math.max(top, y);
  }
  for (let i = 0; i < s.length; i += 5) {
    if (s[i + 1] + s[i + 3] <= bottom) continue;
    const [x] = turn([s[i], 0, s[i + 2]]);
    left = Math.min(left, x - s[i + 4]);
    right = Math.max(right, x + s[i + 4]);
  }
  const scale = (dusk ? size * 0.90 : size - 10) / Math.max(right - left, top - bottom, 0.001);
  const cx = (size - (left + right) * scale) / 2;
  const cy = (size + (top + bottom) * scale) / 2;
  const ground = Math.min(size - 1, cy - bottom * scale);
  const pixels = new Uint8ClampedArray(size * size * 4);
  const depth = new Float32Array(size * size).fill(-Infinity);
  const palette = colors(family);
  const clock = autumnClock(family);
  // The share of leaves that live on into a second year and keep their green.
  const kept = Math.min(1, Math.max(0, family.traits.wood.leafYears - 1));

  // A lit disc, with sub-pixel twigs and leaves widened to survive downsampling.
  function dab(x: number, y: number, z: number, r: number, rgb: number[], light: number, wood = false, solid = r) {
    for (let j = Math.max(0, Math.ceil(y-r)); j <= y+r && j <= ground; j++) {
      for (let i = Math.max(0, Math.ceil(x-r)); i <= x+r && i < size; i++) {
        const index = j * size + i;
        const dx = i-x, dy = j-y;
        const distance2 = dx*dx + dy*dy;
        if (depth[index] >= z || distance2 > r*r) continue;
        // A twig widened for continuity only fills blank pixels outside its
        // actual radius. Leave those pixels open to later leaves and wood.
        if (distance2 <= solid*solid) depth[index] = z;
        else if (pixels[4 * index + 3]) continue;
        // A low warm sun from the left and cool skylight in the shade.
        // The old cards lift every leaf to stand out against black.
        const shade = light * (1 - 0.18 * (dx + dy) / r);
        if (dusk) {
          const sun = Math.max(0, .75 - i / size - .5 * j / size + z * scale / size);
          const lit = shade * (wood ? .88 : .5 + .54 * sun);
          const sky = (rgb[0] + rgb[1] + rgb[2]) * lit * .08;
          pixels[4 * index] = rgb[0] * lit * .94 + sky + 12;
          pixels[4 * index + 1] = rgb[1] * lit * .76 + sky + 17;
          pixels[4 * index + 2] = rgb[2] * lit * .69 + sky + 19;
          pixels[4 * index + 3] = 255;
          continue;
        }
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
    const from = turn([v[p], v[p + 1], v[p + 2]]), to = turn([v[i], v[i + 1], v[i + 2]]);
    const dx = to[0] - from[0], dy = to[1] - from[1], dz = to[2] - from[2];
    const steps = Math.ceil(Math.hypot(dx, dy) * scale) || 1;
    for (let k = 0; k <= steps; k++) {
      const t = k / steps;
      const radius = v[i + 4] * (1 - t) + v[i + 3] * t;
      const y = from[1] + t * dy;
      dab(cx + (from[0] + t * dx) * scale, cy - y * scale, from[2] + t * dz,
        Math.max(dusk ? .16 : .57, radius * scale), palette.wood(radius, y - v[1]), 1.18, true,
        dusk ? undefined : radius * scale);
    }
  }

  // Roots, each station an oval on edge: a stack of discs as wide as the root.
  for (let run = 0, at = 0; run < ends.length; at = ends[run++]) {
    for (let i = 5 * at; i < 5 * ends[run] - 5; i += 5) {
      const from = turn([s[i], s[i + 1], s[i + 2]]), to = turn([s[i + 5], s[i + 6], s[i + 7]]);
      const steps = Math.ceil(Math.hypot(to[0] - from[0], to[1] - from[1]) * scale) || 1;
      for (let k = 0; k <= steps; k++) {
        const t = k / steps, mix = (a: number, b: number) => a * (1 - t) + b * t;
        const [x, y, z] = [0, 1, 2].map(n => mix(from[n], to[n]));
        const half = mix(s[i + 3], s[i + 8]), width = mix(s[i + 4], s[i + 9]), stack = half - width;
        const discs = Math.ceil(stack * scale);
        for (let d = -discs; d <= discs; d++) {
          const height = y + (discs && stack * d / discs);
          dab(cx + x * scale, cy - height * scale, z, Math.max(dusk ? .16 : .57, width * scale),
            palette.wood(half, height - v[1]), 1.18, true);
        }
      }
    }
  }

  function foliage(batch: TreeOutput["foliage"] | TreeOutput["organ"], bloom: boolean) {
    if (!batch?.reference) return;
    // Use the generated prototype's size, including any override.
    let skinRadius = 0, skinHeight = 0, shutRadius = 0;
    const state = bloom ? tree.organ?.development : undefined;
    // A cone's scales stand with its body, wide open in the mesh.
    const { hinges, scales } = (bloom && tree.organ) || {};
    const hinged = (vertex: number) => !!hinges && [3, 4, 5].some(k => hinges[6 * vertex + k]);
    const skin = (vertex: number) => state !== undefined && (tree.organ?.coords?.[2 * vertex] === 2 || hinged(vertex));
    for (let i = 0; i < batch.positions.length / 3; i++) {
      if (!skin(i)) continue;
      skinRadius = Math.max(skinRadius, Math.abs(batch.positions[3 * i]));
      skinHeight = Math.max(skinHeight, batch.positions[3 * i + 1]);
      if (!hinged(i)) shutRadius = Math.max(shutRadius, Math.abs(batch.positions[3 * i]));
    }
    const shape = bloom ? blade(batch, skin) : leaf;
    for (let i = 0; i < batch.leaves.length / LEAF_WORDS; i++) {
      const words = leafWords(batch.leaves, i);
      // The sign bit marks a stalk in the organ buffer and a dead leaf
      // in foliage. leafScale returns the magnitude for both.
      const marked = (words[2] & 0x80000000) !== 0;
      if (bloom && marked) continue;
      const position = leafPosition(words, batch.reference), axes = leafRotation(words);
      const [x, y, z] = turn(position);
      const [side, axis, face] = axes.map(turn);
      // The rule reads the leaf's own side, from before the portrait's turn.
      const across = dusk ? axes[0][0] : cos * side[0] - sin * side[2];
      const turning = clock > 0 && kept < 1 && (1 + across) / 2 >= kept;
      // Library cards read the same sky byte as shedding (open sky if absent).
      // The dusk preview keeps its height gradient.
      const sky = dusk ? (position[1] - bottom) / (top - bottom || 1) : (batch.skyVisibility[i] ?? 255) / 255;
      const tint = bloom ? palette.bloom : marked ? palette.withered
        : turning ? palette.autumn(clock, sky, across) : palette.leaf;
      const light = 1.05 + 0.83 * (y - bottom) / (top - bottom || 1) + 0.42 * axis[1] - 0.35 * axis[0];
      if (state) {
        const size = leafScale(words) / 255, ripe = size * (state[i] >>> 8 & 255), scaled = scales ? size * scales[2 * i] : 0;
        const growth = Math.max(ripe, scaled), open = scales ? scales[2 * i + 1] / 255 : 0;
        const radius = scales ? Math.max(ripe * shutRadius, scaled * (shutRadius + (skinRadius - shutRadius) * open)) : ripe * skinRadius;
        // A fruit is one mark, and a cone, longer than wide, a row of them,
        // no more than the pixels it is long.
        const row = scales ? Math.ceil(Math.min(skinHeight * growth / (1.5 * radius), skinHeight * growth * scale)) || 0 : 1;
        for (let k = 0; radius && k < row; k++) {
          const centre = (k + 0.5) / row * skinHeight * growth;
          dab(cx + (x + centre * axis[0]) * scale, cy - (y + centre * axis[1]) * scale,
            z + centre * axis[2], dusk ? Math.max(0.65, radius * scale) : radius * scale,
            palette.fruit(((state[i] >>> 16) & 255) / 255), light);
        }
      }
      const growth = leafScale(words) * (state ? (state[i] & 255) / 255 : 1);
      const pixels = growth * scale;
      if (shape.width * pixels > BROAD) {
        const marks = shape.marks(shape.extent * pixels);
        const lit = light + 0.25 * Math.abs(face[1]) - 0.12;
        for (let k = 0; k < marks.length; k += 3) {
          const at = (n: number) => growth * (marks[k] * side[n] + marks[k + 1] * axis[n] + marks[k + 2] * face[n]);
          dab(cx + (x + at(0)) * scale, cy - (y + at(1)) * scale, z + at(2),
            0.8 * Math.max(1, shape.extent * pixels / FINE), tint, lit);
        }
        continue;
      }
      // Too narrow to show an outline: cover the projected blade area.
      const length = shape.length * growth;
      const steps = Math.ceil(length * scale);
      const projected = shape.width * pixels * Math.abs(face[2]);
      const radius = bloom && !dusk ? 1.1 : Math.sqrt((.28 + .55 * projected) / Math.PI);
      for (let k = 0; k < steps; k++) {
        const along = length * k / steps;
        dab(cx + (x + along * axis[0]) * scale, cy - (y + along * axis[1]) * scale, z + along * axis[2],
          radius, tint, light);
      }
    }
  }
  foliage(tree.foliage, false);
  foliage(tree.organ, true);
  return pixels;
}
