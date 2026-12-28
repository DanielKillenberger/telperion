import type { Family } from "telperion";
import type { GrowerParams } from "@telperion/render/params";
import { fromEntry, fromHand, walkOf } from "./explore/address";
import { findOf, knownTree, openingPicture, sameKind, standing, type Find } from "./explore/finds";
import { fromKept, type Kept } from "./explore/kept";
import { BUILTINS, type Species } from "./library-space";
import { locate } from "./tree-space";
import { recipe } from "./trees";

/** Ordinary species keep their old, short addresses. Other trees carry
 * Explore's walk or recipe, including any edits made since the find. */
export function ingredient(params: GrowerParams, find?: Find | null): Species {
  const known = knownTree(params);
  const entry = params.library && sameKind(params, { ...params, family: params.preset }) ? params.library : undefined;
  const origin = find && sameKind(params, find.params) ? find : null;
  const stock = known && known.age === params.family.age && known.skeleton.seed === params.seed;
  const id = find?.kept ? "@" + fromHand(recipe(params))
    : entry && params.preset.age === params.family.age ? entry.id
    : stock ? known.id
    : "@" + standing(origin, params).key;
  const original = origin && origin.params.family.age === params.family.age && origin.params.seed === params.seed;
  return {
    id, family: params.family, library: !!entry,
    name: entry?.name ?? known?.name ?? (params.blend ? "Your mix" : origin ? params.family.age + "-year-old find" : "Your tree"),
    picture: (original ? origin.picture : undefined) ?? (stock ? openingPicture(fromEntry(known.id)) : undefined),
  };
}

/** A kept tree's recipe is authoritative even if its walk now leads elsewhere. */
export function keptIngredient(item: Kept): Species {
  const find = fromKept(item);
  const params = { ...find.params, seed: item.seed, family: { ...find.params.family, age: item.age } };
  return { ...ingredient(params, find), picture: item.picture };
}

export async function fromWalk(id: string): Promise<Species> {
  const find = await findOf(id.slice(1));
  return { ...ingredient(find.params, find), id };
}

/** A different age or seed still counts as the same species in the chooser. */
export function heldIds(ids: readonly string[]) {
  return ids.flatMap(id => {
    const key = id.startsWith("@t_") && walkOf(id.slice(1));
    return key && key.steps.every(step => /^[as]/.test(step)) ? [id, key.origin.slice(2)] : [id];
  });
}

/** The shortest and longest straight-line distances on the space map.
 * Catalogue order breaks ties. Only species with prepared pictures compete. */
export function suggestions(current: Family, exclude: readonly string[]) {
  const here = locate(current);
  const ranked = BUILTINS.filter(tree => !exclude.includes(tree.id)).map(tree => {
    const at = locate(tree.family);
    return { tree, distance: Math.hypot(at.x - here.x, at.y - here.y) };
  });
  return {
    close: ranked.slice().sort((a,b) => a.distance - b.distance).slice(0,3).map(x => x.tree.id),
    far: ranked.sort((a,b) => b.distance - a.distance).slice(0,3).map(x => x.tree.id),
  };
}

/** Give one tree a new share and keep the others in the same proportion.
 * If neither had any share, divide the remainder evenly. */
export function portion(weights: number[], index: number, amount: number) {
  const rest = weights.reduce((sum, weight, i) => i === index ? sum : sum + weight, 0);
  return weights.map((weight, i) => i === index ? amount
    : (1 - amount) * (rest ? weight / rest : 1 / (weights.length - 1)));
}
