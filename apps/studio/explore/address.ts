/* A find's address says how its tree is reached: where the walk began, and
 * every step since. It holds a tree in a few characters, and whoever opens it
 * goes the same way to the same tree.
 *
 *   o07                       one of the trees drawn ahead
 *   c_1k9x2-ab3d              a number of the endless sheet, and its era
 *   1k9x2-ab3d                one of the sheet as it was before, between known trees
 *   t_beech                   a known tree, or one of the library by its id
 *   r_c3BlY2llcz…             a tree made by hand, by its recipe
 *   o07~ab3d~n02t~s1f~f41c-8  a small step, another seed, then two steps out
 *
 * What stands behind the era of a walk is read among the known trees of that
 * era; a link made before they changed says so. */

import { normalizeAge, SEED_MAX, type GrowerParams } from "@telperion/render/params";
import { ERA } from "./space";
import { far, KEEPS, near, type Keep } from "./steps";

/** The trees drawn ahead (`npm run finds:build`). */
export const DRAWN_KEYS = Array.from({ length: 48 }, (_, i) => "o" + String(i + 1).padStart(2, "0"));
/** The prepared gallery. Every other address still opens its original tree. */
export const OPENING_KEYS = [
  "o01", "o26", "o19", "o25", "o32", "o17", "o38", "o06", "o28", "o13", "o46", "o23",
  "o09", "o07", "o39", "o03", "o20", "o37", "o43", "o18", "o24", "o42", "o08", "o48",
];
export const keyOf = (n: number) => "c_" + n.toString(36) + "-" + ERA;

/** The number in an endless sheet's key, the era it was made in, and whether it
 *  stands for a tree between known ones, as every number once did; nothing for another key. */
export function numberOf(key: string): { n: number; era: string; between: boolean } | null {
  const [, causes, digits, era] = /^(c_)?([0-9a-z]{1,7})-([0-9a-z]{4})$/.exec(key) ?? [];
  const n = parseInt(digits, 36);
  return digits && n <= 0xffff_ffff ? { n, era, between: !causes } : null;
}

const isOrigin = (key: string) => DRAWN_KEYS.includes(key) || numberOf(key) !== null || /^[tr]_[\w-]+$/.test(key);
const base64 = (text: string) => btoa(text).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
/** Where a tree of the library, a known one or one made by hand starts a walk. */
export const fromEntry = (id: string) => "t_" + id;
export const fromHand = (recipe: string) => "r_" + base64(recipe);
/** The recipe in a tree made by hand's key. */
export const byHand = (origin: string) => atob(origin.slice(2).replaceAll("-", "+").replaceAll("_", "/"));

/** What is kept, as one letter: a bit for each of `KEEPS`. */
export const mask = (keep: readonly Keep[]) => KEEPS.reduce((sum, name, i) => sum + (keep.includes(name) ? 1 << i : 0), 0).toString(16);
export const kept = (letter: string) => KEEPS.filter((_, i) => parseInt(letter, 16) >> i & 1);

export const nearStep = (keep: readonly Keep[], n: number) => "n" + mask(keep) + n.toString(36);
export const farStep = (keep: readonly Keep[], way: number, quarters: number) => `f${mask(keep)}${way.toString(36)}-${quarters.toString(36)}`;

const STEP = /^(?:n([0-9a-e])([0-9a-z]{1,7})|f([0-9a-e])([0-9a-z]{1,7})-([0-9a-z]{1,4})|s([0-9a-z]{1,7})|a([0-9a-z]{1,4}))$/;

/** The tree one step on from another, by the step's own words; nothing where they mean none. */
function step(params: GrowerParams, text: string): GrowerParams | null {
  const [, nearKept, n, farKept, way, quarters, seed, age] = STEP.exec(text) ?? [];
  const at = (digits: string) => parseInt(digits, 36);
  if (n) return near(params, kept(nearKept), at(n));
  if (way) return far(params, kept(farKept), at(way), at(quarters));
  if (seed && at(seed) <= SEED_MAX) return { ...params, seed: at(seed) };
  const years = age ? normalizeAge(String(at(age))) : null;
  return years ? { ...params, family: { ...params.family, age: years } } : null;
}

export interface Walk { origin: string; era: string; steps: string[] }

export function walkOf(key: string): Walk | null {
  const [origin, era = "", ...steps] = key.split("~");
  if (!isOrigin(origin) || (key.includes("~") && !/^[0-9a-z]{4}$/.test(era))) return null;
  return steps.every(text => STEP.test(text)) ? { origin, era, steps } : null;
}
export const isFindKey = (key: string) => walkOf(key) !== null;

/** The tree at the end of a walk that began at `params`. */
export function walk(params: GrowerParams, { steps }: Walk): GrowerParams {
  return steps.reduce((at, text) => {
    const next = step(at, text);
    if (!next) throw Error("There is no tree at this address.");
    return next;
  }, params);
}

/** A key one step longer. */
export const on = (key: string, step: string) => (key.includes("~") ? key : key + "~" + ERA) + "~" + step;

/** The key of a found tree as it stands now, at another seed or age than it was found at. */
export function keyNow(key: string, found: GrowerParams, now: GrowerParams): string {
  if (now.seed !== found.seed) key = on(key, "s" + now.seed.toString(36));
  if (now.family.age !== found.family.age) key = on(key, "a" + now.family.age.toString(36));
  return key;
}
