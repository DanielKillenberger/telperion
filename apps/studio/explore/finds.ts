/* A find is one tree of the explorer: where it came from, its parameters, and
 * what is known of it. The opening sheet's finds are pictures and recipes made
 * ahead by `npm run finds:build`; every other one grows from its number. */

import type { Family } from "telperion";
import { loadModule } from "@telperion/render/module";
import type { GrowerParams } from "@telperion/render/params";
import { fromRecipe } from "../trees";
import type { Glance, Landmark } from "./looks";
import type { Metrics } from "./stands";
import { candidate, ERA } from "./space";

export interface Find {
  /** Its address: `o07` for the opening sheet, else its number and the era it was drawn in. */
  key: string;
  params: GrowerParams;
  glance?: Glance;
  picture?: string;
  /** The known trees have changed since this address was made, and its number means another tree now. */
  moved?: boolean;
}

/** What `finds:build` writes beside the pictures. `shape` is the digest of the
 *  grown tree, by which a test tells that a picture is still of it. */
export interface Opening {
  known: Landmark[];
  finds: { key: string; recipe: string; glance: Glance; shape: string }[];
}

/** The digest of a grown tree's measures. */
export async function shapeOf(grown: Metrics): Promise<string> {
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(JSON.stringify(grown)));
  return [...new Uint8Array(hash).slice(0, 8)].map(byte => byte.toString(16).padStart(2, "0")).join("");
}

export const OPENING_KEYS = Array.from({ length: 24 }, (_, i) => "o" + String(i + 1).padStart(2, "0"));
export const openingPicture = (key: string) => `/finds/${key}.webp`;

let read: Promise<Opening> | null = null;
/** The opening sheet's recipes and the known trees' shapes, read once. */
export function opening(): Promise<Opening> {
  return read ??= fetch("/finds/finds.json").then(response => {
    if (!response.ok) throw Error();
    return response.json() as Promise<Opening>;
  }).catch(() => {
    read = null;
    throw Error("The connection was lost. Check it, then try again.");
  });
}

/** A tree as it was found, which is also what a changed control is told from. */
export function asFound({ family, seed }: GrowerParams): GrowerParams {
  const found: Family = structuredClone(family);
  found.skeleton.seed = seed;
  return { family: found, seed, preset: structuredClone(found) };
}

/** Whether two trees differ in nothing but their seed and age. */
export function sameKind(a: GrowerParams, b: GrowerParams): boolean {
  const rows = ({ family }: GrowerParams) => JSON.stringify({ ...family, age: 0, skeleton: { ...family.skeleton, seed: 0 } });
  return rows(a) === rows(b);
}

export const keyOf = (n: number) => n.toString(36) + "-" + ERA;

/** The number in a find's key and the era it was made in, or nothing for another key. */
export function numberOf(key: string): { n: number; era: string } | null {
  const [, digits, era] = /^([0-9a-z]{1,7})-([0-9a-z]{4})$/.exec(key) ?? [];
  const n = parseInt(digits, 36);
  return digits && n <= 0xffff_ffff ? { n, era } : null;
}

export const isFindKey = (key: string) => OPENING_KEYS.includes(key) || numberOf(key) !== null;

/** The find behind a key. */
export async function findOf(key: string): Promise<Find> {
  const number = numberOf(key);
  if (number) {
    await loadModule();
    return { key, params: candidate(number.n), moved: number.era !== ERA };
  }
  const entry = (await opening()).finds.find(find => find.key === key);
  if (!entry) throw Error("There is no tree at this address.");
  return { key, params: asFound(fromRecipe(entry.recipe)), glance: entry.glance, picture: openingPicture(key) };
}
