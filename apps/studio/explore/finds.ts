/* A find is one tree of the explorer: where it came from, its parameters, and
 * what is known of it. The opening sheet's finds are pictures and recipes made
 * ahead by `npm run finds:build`; every other one grows from its number. */

import { PRESETS, type Family } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import type { GrowerParams } from "@telperion/render/params";
import { entryOf, fromRecipe, libraryTree, recipe } from "../trees";
import { byHand, fromEntry, fromHand, isFindKey, keyNow, numberOf, walk, walkOf } from "./address";
import { newTree } from "./causes";
import type { Known } from "./likeness";
import type { Glance, Landmark } from "./looks";
import type { Metrics } from "./stands";
import { candidate, ERA } from "./space";

export interface Find {
  /** Its address (`address.ts`), or its id in the library once it is claimed. */
  key: string;
  params: GrowerParams;
  glance?: Glance;
  picture?: string;
  /** The known trees have changed since this address was made, and its number means another tree now. */
  moved?: boolean;
  /** Opened from this device. Its saved recipe takes precedence over its number. */
  kept?: boolean;
}

/** What `finds:build` writes beside the pictures. `shape` is the digest of the
 *  grown tree: git shows it changed where the picture is of another tree now. */
export interface Opening {
  known: Landmark[];
  finds: { key: string; recipe: string; glance: Glance; shape: string }[];
}

/** The digest of a grown tree's measures. */
export async function shapeOf(grown: Metrics): Promise<string> {
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(JSON.stringify(grown)));
  return [...new Uint8Array(hash).slice(0, 8)].map(byte => byte.toString(16).padStart(2, "0")).join("");
}

export const openingPicture = (key: string) => `/finds/${key}.webp`;

/** A file of `finds:build`, read once, and again after it could not be. */
function once<T>(name: string): () => Promise<T> {
  let read: Promise<T> | null = null;
  return () => read ??= fetch("/finds/" + name).then(response => {
    if (!response.ok) throw Error();
    return response.json() as Promise<T>;
  }).catch(() => {
    read = null;
    throw Error("The connection was lost. Check it, then try again.");
  });
}
/** The opening sheet's recipes and the known trees' shapes. */
export const opening = once<Opening>("finds.json");
/** What tells a grown tree from every known one. */
export const knownTrees = once<Known>("likeness.json");

/** A tree as it was found, which is also what a changed control is told from. */
export function asFound({ family, seed, library, from }: GrowerParams): GrowerParams {
  const found: Family = structuredClone(family);
  found.skeleton.seed = seed;
  return { family: found, seed, preset: structuredClone(found), from: library ?? from };
}

/** Whether two trees differ in nothing but their seed and age. */
export function sameKind(a: GrowerParams, b: GrowerParams): boolean {
  const rows = ({ family }: GrowerParams) => JSON.stringify({ ...family, age: 0, skeleton: { ...family.skeleton, seed: 0 } });
  return rows(a) === rows(b);
}

/** The find behind a key: where its walk began, and every step since. */
export async function findOf(key: string): Promise<Find> {
  const way = walkOf(key);
  if (!way) throw Error("There is no tree at this address.");
  await loadModule();
  const find = await originOf(way.origin);
  if (!way.steps.length) return find;
  return { key, params: walk(find.params, way), moved: find.moved || way.era !== ERA };
}

async function originOf(key: string): Promise<Find> {
  const number = numberOf(key);
  if (number) return { key, params: (number.between ? candidate : newTree)(number.n), moved: number.era !== ERA };
  if (key.startsWith("t_")) {
    const id = key.slice(2), known = PRESETS.find(tree => tree.id === id);
    if (known) return { key, params: presetToParams(known), picture: openingPicture(key) };
    return { key, params: (await libraryTree("?tree=" + id, new AbortController().signal)).params };
  }
  if (key.startsWith("r_")) {
    try { return { key, params: asFound(fromRecipe(byHand(key))) }; }
    catch { throw Error("There is no tree at this address."); }
  }
  const entry = (await opening()).finds.find(find => find.key === key);
  if (!entry) throw Error("There is no tree at this address.");
  return { key, params: asFound(fromRecipe(entry.recipe)), glance: entry.glance, picture: openingPicture(key) };
}

/** The known tree this one is, at whatever seed and age. */
export const knownTree = (params: GrowerParams) => PRESETS.find(tree => sameKind(params, presetToParams(tree)));

/** The key of a tree in the Studio, known, from the library or made by hand. */
function originKey(params: GrowerParams): string {
  const known = knownTree(params);
  if (known) return fromEntry(known.id);
  const { library, preset } = params;
  return library && sameKind(params, { ...params, family: preset }) ? fromEntry(library.id) : fromHand(recipe(params));
}

/** A tree as it goes on by itself: a known one or one of the library stays what it is, any other is as it was found. */
export function ownTree(params: GrowerParams): GrowerParams {
  const { library, family, seed } = params;
  if (library && !library.found && sameKind(params, { ...params, family: params.preset })) return params;
  const known = knownTree(params);
  // One shaped until it is a known tree is that one, and no longer the library's.
  return !known ? asFound(params) : library ? { family, seed, preset: presetToParams(known).preset } : params;
}
/** Whether nobody shaped it by hand since it was found, and nobody has named it. */
export const isUnnamed = (params: GrowerParams) => !params.library && sameKind(params, { ...params, family: params.preset }) && !knownTree(params);

/** The open tree as a find of its own, at the seed and age it stands at, to go on from. */
export function standing(find: Find | null, params: GrowerParams): Find {
  // With a card it is the library's, however it was found, and a walk from it begins there.
  if (params.library) find = null;
  if (find && isFindKey(find.key) && params.seed === find.params.seed && params.family.age === find.params.family.age) return find;
  // A tree of the library keeps its card, which says whose it is, until somebody shapes it.
  const own = params.library && sameKind(params, { ...params, family: params.preset }) ? params : ownTree(params);
  if (find && isFindKey(find.key)) return { key: keyNow(find.key, find.params, params), params: own, moved: find.moved };
  const key = originKey(params), known = knownTree(params);
  return { key: keyNow(key, known ? presetToParams(known) : params.library && !key.startsWith("r_") ? entryOf(params) : params, params), params: own };
}
