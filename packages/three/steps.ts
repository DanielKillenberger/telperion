/* A grown tree's steps of detail as plain Three.js geometries: the whole tree
 * in one leaf mesh and one wood mesh, from coarse to fine, for a game that
 * draws thousands of trees and instances the meshes itself. The core makes
 * them (`TreeOutput.steps`); this file only hands its arrays to Three.js and
 * gives each vertex its colour. */
import { BufferAttribute, BufferGeometry, DoubleSide, MeshStandardMaterial, type MeshStandardMaterialParameters } from "three";
import type { Family, TreeOutput, TreeStep } from "telperion";
import { placementColour, type Rgb } from "./colour";
import { outline, rows } from "./three";

/** One whole tree in groups of `error` metres: draw it where `error` times
 * the pixels a metre spans at the tree is at most the pixels a group may be
 * wide, some 12. Both meshes stand in the tree's own space, foot at zero. */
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

/** The steps `output` holds, coloured by the `family` it was built from. */
export function buildThreeSteps(output: TreeOutput, family: Family): ThreeTreeSteps {
  if (!output.steps) throw Error("Tree output has no steps: build it with { steps: true }");
  const { levels, mask } = output.steps, m = family.material, variation = rows(m);
  const leaf: Rgb = [m.leafFrontRed, m.leafFrontGreen, m.leafFrontBlue], petal: Rgb = [m.bloomFrontRed, m.bloomFrontGreen, m.bloomFrontBlue];
  const map = mask && outline(mask);
  const material = (parameters: MeshStandardMaterialParameters) => new MeshStandardMaterial({ vertexColors: true, ...parameters });
  const foliage = material({ side: DoubleSide, roughness: 1 - m.cuticleGloss, ...(map && { map, alphaTest: 0.5 }) });
  const wood = material({ roughness: m.barkRoughness });
  const steps = levels.map(({ error, foliage: f, wood: w }) => {
    const leaves = plain(f, v => placementColour(f.placements[v], v < f.flowers ? leaf : petal, variation));
    // A flower has no outline to be cut to: it reads the leaf's opaque middle.
    if (map) leaves.setAttribute("uv", unorm(f.placements.length, 2, (v, k) => v < f.flowers ? k ? 0.5 + 0.5 * f.coords[2 * v + 1] : f.coords[2 * v] : 0.5));
    const bark: Rgb = [m.barkRed, m.barkGreen, m.barkBlue];
    return { error, foliage: leaves, wood: plain(w, () => bark) };
  });
  const owned = [foliage, wood, ...(map ? [map] : []), ...steps.flatMap(s => [s.foliage, s.wood])];
  return { steps, foliage, wood, dispose: () => owned.forEach(o => o.dispose()) };
}

/** `count` vertices of `size` shares each, two bytes a share. */
function unorm(count: number, size: number, of: (vertex: number, part: number) => number): BufferAttribute {
  const out = new Uint16Array(count * size);
  for (let i = 0; i < out.length; i++) out[i] = 65535 * of(Math.floor(i / size), i % size) + 0.5;
  return new BufferAttribute(out, size, true);
}

/** The core's arrays as they are, and a linear colour for each vertex. */
function plain(mesh: Pick<TreeStep["wood"], "positions" | "normals" | "indices">, colour: (vertex: number) => Rgb): BufferGeometry {
  const geometry = new BufferGeometry(), count = mesh.positions.length / 3;
  geometry.setAttribute("position", new BufferAttribute(mesh.positions, 3));
  geometry.setAttribute("normal", new BufferAttribute(mesh.normals, 4, true));
  let last = -1, rgb: Rgb = [0, 0, 0];
  geometry.setAttribute("color", unorm(count, 4, (v, k) => {
    if (v !== last) [last, rgb] = [v, colour(v)];
    return k < 3 ? rgb[k] : 1;
  }));
  geometry.setIndex(new BufferAttribute(mesh.indices, 1));
  return geometry;
}
