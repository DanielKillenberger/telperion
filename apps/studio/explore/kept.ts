/* The finds a visitor keeps on this device. Nothing is published: each is its
 * whole recipe, so it grows the same tree even after the known trees change. */

import type { GrowerParams } from "@telperion/render/params";
import { fromRecipe, recipe } from "../trees";
import { asFound, type Find } from "./finds";

export interface Kept { key: string; recipe: string; picture: string; at: number }
const STORE = "telperion.finds.v1";

export function keptFinds(store: Storage): Kept[] {
  try {
    const list: unknown = JSON.parse(store.getItem(STORE) ?? "[]");
    return Array.isArray(list) ? list.filter((one): one is Kept =>
      ["key", "recipe", "picture"].every(name => typeof one?.[name] === "string") && Number.isFinite(one.at)) : [];
  } catch { return []; }
}

/** The recipe without the age: a tree is the same tree when it is older. */
const self = (text: string) => {
  const query = new URLSearchParams(text);
  query.delete("age");
  return String(query);
};
export const isKept = (list: readonly Kept[], params: GrowerParams) => {
  const own = self(recipe(params));
  return list.some(one => self(one.recipe) === own);
};

/** Keeps the tree, newest first, or lets it go where `picture` is null. Throws
 *  in words where the browser has no room. */
export function keep(store: Storage, key: string, params: GrowerParams, picture: string | null): Kept[] {
  const text = recipe(params), own = self(text);
  const others = keptFinds(store).filter(one => self(one.recipe) !== own);
  const list = picture === null ? others : [{ key, recipe: text, picture, at: Date.now() }, ...others];
  try { store.setItem(STORE, JSON.stringify(list)); }
  catch { throw Error("This browser has no room left for another tree. Let one go, or claim this one."); }
  return list;
}

export const fromKept = ({ key, recipe, picture }: Kept): Find => ({ key, params: asFound(fromRecipe(recipe)), picture });
