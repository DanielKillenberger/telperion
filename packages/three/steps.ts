/* A grown tree's steps of detail as plain Three.js geometries: the whole tree
 * in one leaf mesh and one wood mesh, from coarse to fine, for a game that
 * draws thousands of trees and instances the meshes itself. The core makes
 * them (`TreeOutput.steps`); this file only hands its arrays to Three.js and
 * gives each vertex its colour and what the crown's light reads (`./light`). */
import { BufferAttribute, BufferGeometry, DoubleSide, MeshStandardMaterial, type MeshStandardMaterialParameters } from "three";
import type { Family, TreeOutput, TreeStep } from "telperion";
import { placementColour, vary, woodColours } from "./colour";
import { type Blade } from "./leaf";
import { applied, KIND, lightTree, rgb, shadeOf } from "./light";
import { still } from "./surface";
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
export function buildThreeSteps(output: TreeOutput, family: Family, { tsl, crownLight = true, maps = 512 }: Pick<ThreeTreeOptions, "tsl" | "crownLight" | "maps"> = {}): ThreeTreeSteps {
  if (!output.steps) throw Error("Tree output has no steps: build it with { steps: true }");
  const { levels, mask, leaf: seen } = output.steps, m = applied(family), variation = rows(m);
  const leaf = rgb(m, "leafFront"), petal = rgb(m, "bloomFront");
  const map = mask && outline(mask);
  // The leaf's own mirror, sheen, thickness and colour, which the whole tree
  // takes from its maps: a step's leaf is too small for more than their mean.
  const blade: Blade | undefined = seen && crownLight && maps !== false ? { ...still(seen.mean), margin: output.maps.margin } : undefined;
  const material = (parameters: MeshStandardMaterialParameters, leaf?: Blade) => {
    const made = new MeshStandardMaterial({ vertexColors: true, ...parameters });
    if (crownLight) lightTree(made, family, tsl, { leaf });
    return made;
  };
  const foliage = material({ side: DoubleSide, roughness: 1 - m.cuticleGloss, ...(map && { map, alphaTest: 0.5 }) }, blade);
  // Its thinnest twigs are flat strips.
  const wood = material({ side: DoubleSide, roughness: m.barkRoughness });
  const steps = levels.map(({ error, foliage: f, wood: w }) => {
    const count = f.placements.length, isLeaf = (v: number) => v < f.flowers;
    const leaves = plain(f, unorm(count, 3, v => placementColour(f.placements[v], isLeaf(v) ? leaf : petal, variation)));
    leaves.setAttribute("aWithin", leaves.getAttribute("normal"));
    leaves.setAttribute("aShade", new BufferAttribute(shades(f), 4, true));
    const along = places(f, seen?.sides);
    if (along) leaves.setAttribute("aAlong", along);
    // A flower has no outline to be cut to: it reads the leaf's opaque middle.
    if (map) leaves.setAttribute("uv", unorm(count, 2, v => isLeaf(v) ? [f.coords[2 * v], 0.5 + 0.5 * f.coords[2 * v + 1]] : [0.5, 0.5]));
    const trunk = plain(w, new BufferAttribute(woodColours(w.barkAges, rgb(m, "bark"), rgb(m, "mature"), rgb(m, "shoot")), 3, true));
    trunk.setAttribute("aShade", shadeOf(w.skyVisibility.length, KIND.wood, w.skyVisibility, BufferAttribute));
    return { error, foliage: leaves, wood: trunk };
  });
  const owned = [foliage, wood, ...(map ? [map] : []), ...(blade ? blade.maps.map(m => m.value) : []), ...steps.flatMap(s => [s.foliage, s.wood])];
  return { steps, foliage, wood, dispose: () => owned.forEach(o => o.dispose()) };
}

/** `shadeOf` where each vertex names the leaf or the flower it stands for:
 * the piece is varied as that one is, in the mean light of its group. */
function shades({ placements, flowers, skyVisibility }: TreeStep["foliage"]): Uint8Array {
  const out = new Uint8Array(4 * placements.length);
  placements.forEach((of, v) => {
    const [hue, brightness] = vary(of);
    out[4 * v] = 255 - skyVisibility[v];
    out[4 * v + 1] = v < flowers ? KIND.leaf : KIND.flower;
    out[4 * v + 2] = 255 * hue + 0.5;
    out[4 * v + 3] = 255 * brightness + 0.5;
  });
  return out;
}

/** `aAlong` of a step: how far along its petal a flower's vertex stands, and
 * of a leaf which side of itself it shows (`./leaf`), as many of each as show
 * it (`FarLeaf.sides`), spread evenly over the leaves. None where it says
 * nothing, or tells fewer than one leaf in a hundred from the rest.
 * A flower's place goes past 1 where a fruit begins; without one a byte does. */
function places({ placements, flowers, coords }: TreeStep["foliage"], [upper, under] = [0, 0]): BufferAttribute | undefined {
  if (flowers === placements.length && upper + under < 0.01) return;
  const bytes = flowers === placements.length, size = bytes ? 4 : 3, out = new (bytes ? Uint8Array : Float32Array)(size * placements.length);
  placements.forEach((of, v) => {
    if (v >= flowers) { out[size * v] = coords[2 * v]; return; }
    const drawn = (of * GOLDEN) % 1;
    out[size * v + 2] = (bytes ? 255 : 1) * (drawn < upper ? 0.25 : drawn < upper + under ? 0.5 : 0);
  });
  return new BufferAttribute(out, size, bytes);
}
/** The share whose multiples lie evenly between nought and one. */
const GOLDEN = (Math.sqrt(5) - 1) / 2;

/** `count` vertices of `size` shares each, two bytes a share. */
function unorm(count: number, size: number, of: (vertex: number) => readonly number[]): BufferAttribute {
  const out = new Uint16Array(count * size);
  for (let v = 0; v < count; v++) {
    const shares = of(v);
    for (let k = 0; k < size; k++) out[v * size + k] = 65535 * shares[k] + 0.5;
  }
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
