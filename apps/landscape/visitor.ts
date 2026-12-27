import type { CameraPose } from "@telperion/render/camera";
import { toFamily } from "@telperion/render/family";
import { wire } from "telperion/internal/wire";
import { fromRecipe } from "../studio/trees";
import type { GrowingTree } from "./landscape-growth";
import type { LandscapeTreeSpec } from "./landscape-tour";

/** A visit lasts for this link. Its tree is never published or planted as a gift. */
export function visitor(hash: string) {
  const query = new URLSearchParams(hash.slice(1));
  const from = query.get("from") ?? "";
  const recipe = query.get("grow");
  if (!recipe || !recipe.startsWith("?species=")) return null;
  const family = toFamily(fromRecipe(recipe));
  const height = Number(query.get("height"));
  return {
    back: /^\/(?:tree\/|find\/|blend\?|blend$|\?)/.test(from) && !/[\\\r\n\t]/.test(from) ? from : "/" + recipe,
    height: Number.isFinite(height) && height > 0 ? height : 12,
    family: wire(family), age: family.age,
  };
}

export type Visitor = NonNullable<ReturnType<typeof visitor>>;

/** The stand reserves this open site on the footpath side of the creek at every density.
 * Use its surveyed root position, so both land and growing neighbours agree. */
export function placeVisitor(trees: GrowingTree[], specs: LandscapeTreeSpec[], tree: Visitor, aspect = 1): CameraPose {
  const index = Math.max(0, specs.findIndex(site => site.seed === 9006));
  const { x, y, z } = specs[index];
  trees[index] = { family: tree.family, horizon: tree.age, placement: [x, y, z, 0] };
  const h = Math.max(2, tree.height);
  const distance = h * Math.max(2.35, 1.9 / aspect);
  return { position: [x, y + h * 0.56, z + distance], target: [x, y + h * 0.43, z] };
}
