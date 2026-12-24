/* A grown tree's steps of detail as plain Three.js geometries: the whole tree
 * in one leaf mesh and one wood mesh, from coarse to fine, for a game that
 * draws thousands of trees and instances the meshes itself. The core makes
 * them (`TreeOutput.steps`); this file only hands its arrays to Three.js and
 * gives each vertex its colour and what the crown's light reads (`./light`). */
import { BufferAttribute, BufferGeometry, DoubleSide, MeshStandardMaterial, type MeshStandardMaterialParameters } from "three";
import type { Family, TreeOutput, TreeStep } from "telperion";
import { placementColour, vary, woodColours } from "./colour";
import { applied, KIND, lightTree, rgb, shadeOf } from "./light";
import { outline, rows, type ThreeTreeOptions } from "./three";

/** One whole tree in groups of `error` metres: draw it where `error` times
 * the pixels a metre spans at the tree is at most the pixels a group may be
 * wide, some 6. Both meshes stand in the tree's own space, foot at zero. */
export interface ThreeTreeStep { foliage: BufferGeometry; wood: BufferGeometry; error: number }

/** The steps of one tree, coarsest first, and the two materials that draw
 * them all. They are ordinary meshes and materials: instance them, or draw
 * them with a material that reads vertex colours. */
export interface ThreeTreeSteps {
  steps: ThreeTreeStep[];
  foliage: MeshStandardMaterial;
  wood: MeshStandardMaterial;
  /** Frees every geometry, both materials and the leaf's outline. */
  dispose(): void;
}

/** The steps `output` holds, coloured and lit by the `family` it was built
 * from, as `buildThreeTree` colours and lights the whole of it. */
export function buildThreeSteps(output: TreeOutput, family: Family, { tsl, crownLight = true }: Pick<ThreeTreeOptions, "tsl" | "crownLight"> = {}): ThreeTreeSteps {
  if (!output.steps) throw Error("Tree output has no steps: build it with { steps: true }");
  const { levels, mask } = output.steps, m = applied(family), variation = rows(m);
  const leaf = rgb(m, "leafFront"), petal = rgb(m, "bloomFront");
  const map = mask && outline(mask);
  const material = (parameters: MeshStandardMaterialParameters) => {
    const made = new MeshStandardMaterial({ vertexColors: true, ...parameters });
    if (crownLight) lightTree(made, family, tsl);
    return made;
  };
  const foliage = material({ side: DoubleSide, roughness: 1 - m.cuticleGloss, ...(map && { map, alphaTest: 0.5 }) });
  // Its thinnest twigs are flat strips.
  const wood = material({ side: DoubleSide, roughness: m.barkRoughness });
  const steps = levels.map(({ error, foliage: f, wood: w }) => {
    const count = f.placements.length, isLeaf = (v: number) => v < f.flowers;
    const leaves = plain(f, unorm(count, 3, v => placementColour(f.placements[v], isLeaf(v) ? leaf : petal, variation)));
    leaves.setAttribute("aShade", new BufferAttribute(shades(f), 4, true));
    const seen = output.foliage?.blades, coarse = output.foliage?.levels?.[0].indices;
    if (seen?.some(b => b) && coarse && !(globalThis as { noRound?: boolean }).noRound) {
      const own = [...new Set(coarse)];
      leaves.setAttribute("aAlong", new BufferAttribute(Float32Array.from({ length: 3 * count }, (_, i) => i % 3 < 2 ? f.coords[2 * Math.floor(i / 3) + i % 3] : seen[own[Math.floor(i / 3) % own.length]] / 4), 3));
    } else if (f.flowers < count) leaves.setAttribute("aAlong", new BufferAttribute(Float32Array.from({ length: count }, (_, v) => isLeaf(v) ? 0 : f.coords[2 * v]), 1));
    // A flower has no outline to be cut to: it reads the leaf's opaque middle.
    if (map) leaves.setAttribute("uv", unorm(count, 2, v => isLeaf(v) ? [f.coords[2 * v], 0.5 + 0.5 * f.coords[2 * v + 1]] : [0.5, 0.5]));
    const trunk = plain(w, new BufferAttribute(woodColours(w.barkAges, rgb(m, "bark"), rgb(m, "mature"), rgb(m, "shoot")), 3, true));
    trunk.setAttribute("aShade", shadeOf(w.skyVisibility.length, KIND.wood, w.skyVisibility, BufferAttribute));
    return { error, foliage: leaves, wood: trunk };
  });
  const owned = [foliage, wood, ...(map ? [map] : []), ...steps.flatMap(s => [s.foliage, s.wood])];
  return { steps, foliage, wood, dispose: () => owned.forEach(o => o.dispose()) };
}

/** `shadeOf` where each vertex names the leaf or the flower it stands for:
 * the piece is varied as that one is, in the mean light of its group. */
function shades({ placements, flowers, skyVisibility }: TreeStep["foliage"]): Uint8Array {
  const out = new Uint8Array(4 * placements.length);
  placements.forEach((of, v) => {
    const [hue, brightness] = vary(of);
    out.set([255 - skyVisibility[v], v < flowers ? KIND.leaf : KIND.flower, 255 * hue + 0.5, 255 * brightness + 0.5], 4 * v);
  });
  return out;
}

/** `count` vertices of `size` shares each, two bytes a share. */
function unorm(count: number, size: number, of: (vertex: number) => readonly number[]): BufferAttribute {
  const out = new Uint16Array(count * size);
  for (let v = 0; v < count; v++) out.set(of(v).map(share => 65535 * share + 0.5), v * size);
  return new BufferAttribute(out, size, true);
}

/** The core's arrays as they are, each vertex in its `color`. */
function plain(mesh: Pick<TreeStep["wood"], "positions" | "normals" | "indices">, color: BufferAttribute): BufferGeometry {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(mesh.positions, 3));
  geometry.setAttribute("normal", new BufferAttribute(mesh.normals, 4, true));
  geometry.setAttribute("color", color);
  geometry.setIndex(new BufferAttribute(mesh.indices, 1));
  return geometry;
}
