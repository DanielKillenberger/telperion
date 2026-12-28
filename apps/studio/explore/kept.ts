/* The finds a visitor keeps on this device. Nothing is published: each is its
 * whole recipe, so it grows the same tree even after the known trees change. */

import type { GrowerParams } from "@telperion/render/params";
import { entryOf, fromRecipe, recipe } from "../trees";
import { asFound, type Find } from "./finds";

/** `recipe` is the tree as it was found, so its address stays the one it had;
 *  `seed` and `age` are those it was kept at, `library` its card once
 *  claimed, and `from` the card of the one it was gone on from. */
export interface Kept {
  key: string; recipe: string; seed: number; age: number; picture: string; at: number; library?: GrowerParams["library"]; from?: GrowerParams["library"];
}
const STORE = "telperion.finds.v1";

/** This browser's own store, or none where it keeps nothing for a page. */
export function keeper(): Storage | null {
  try { return localStorage; } catch { return null; }
}

export function keptFinds(store: Storage | null): Kept[] {
  try {
    const list: unknown = JSON.parse(store?.getItem(STORE) ?? "[]");
    return Array.isArray(list) ? list.filter((one): one is Kept =>
      ["key", "recipe", "picture"].every(name => typeof one?.[name] === "string") && ["seed", "age", "at"].every(name => Number.isFinite(one[name]))) : [];
  } catch { return []; }
}

/** A kept recipe as it is written today: one from before a row was renamed says the same tree.
 *  One that no longer opens stays as it is. */
const today = (text: string) => {
  try { return recipe(fromRecipe(text)); } catch { return text; }
};

/** The recipe of the tree at this seed, without its age: a tree is the same tree when it is older. */
const self = (text: string, seed: number) => {
  const query = new URLSearchParams(today(text));
  query.delete("age");
  query.set("seed", String(seed));
  return String(query);
};
export const isKept = (list: readonly Kept[], params: GrowerParams) => {
  const own = self(recipe(params), params.seed);
  return list.some(one => self(one.recipe, one.seed) === own);
};

/** Keeps the tree as it stands, newest first, or lets it go where `picture`
 *  is null. Throws in words where the browser has no room. */
export function keep(store: Storage | null, found: Find, params: GrowerParams, picture: string | null): Kept[] {
  const { library, from, seed, family: { age } } = params;
  const text = recipe(library ? entryOf(params) : found.params), own = self(text, seed);
  const others = keptFinds(store).filter(one => self(one.recipe, one.seed) !== own);
  const list = picture === null ? others : [{ key: found.key, recipe: text, seed, age, picture, at: Date.now(), library, from }, ...others];
  if (!store) throw Error("This browser keeps nothing for this page. Claim the tree, or copy its link.");
  try { store.setItem(STORE, JSON.stringify(list)); }
  catch { throw Error("This browser has no room left for another tree. Let one go, or claim this one."); }
  return list;
}

/** The find behind a kept tree; its own seed and age are `Kept`'s. */
export const fromKept = ({ key, recipe, library, from }: Kept): Find => ({ key, kept: true, params: { ...asFound(fromRecipe(recipe)), library, from } });
