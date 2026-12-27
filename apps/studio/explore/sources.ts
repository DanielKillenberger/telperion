/* What a sheet is filled with: the endless trees, the ones of a mood, small
 * steps around one tree, or one tree at several ages and seeds. A sheet asks
 * its source for one tree after another and never knows which it is. */

import type { Family } from "telperion";
import type { GrowerParams } from "@telperion/render/params";
import { DRAWN_KEYS, keyNow, keyOf, nearStep, on, OPENING_KEYS } from "./address";
import { loadModule } from "@telperion/render/module";
import { fromRecipe } from "../trees";
import { newTree } from "./causes";
import { opening, openingPicture, ownTree, type Find } from "./finds";
import type { Glance } from "./looks";
import type { Mood } from "./moods";
import { sequence } from "./space";
import { near, type Keep } from "./steps";

export const SHEET = 12;

/** A tree on a sheet. One without a picture says in `note` why it has none. */
export interface Tile { dimensions?: string; undo?(): void; species?: { name: string; note: string }; key: string; picture: string; find?: Find; glance?: Glance; place?: number; label?: string; note?: string }
/** A tree still to be grown. One with a `place` is wanted there and nowhere else. */
export interface Wanted { key: string; params: GrowerParams; place?: number; label?: string }

/** A sheet's trees in the order they stand on it: those with a place by it, the rest as they came. */
export const inOrder = (tiles: readonly Tile[]) => [...tiles].sort((a, b) => a.place === undefined && b.place === undefined ? 0 : (a.place ?? Infinity) - (b.place ?? Infinity));

export interface Source {
  trees: Iterator<Wanted, void>;
  /** What stands on the sheet at once, and how many there will be. */
  first: Tile[];
  /** Remaining photographed trees, in sheets of twelve. */
  prepared?: Tile[];
  size: number;
  /** More of them, once they are read. */
  soon?(): Promise<Tile[]>;
  /** Whether another sheet follows this one. */
  goesOn: boolean;
  /** Whether a grown tree belongs here at all. */
  fits(at: Glance): boolean;
  /** Whether its trees are to be unlike any known one. */
  strange?: boolean;
  /** What a tree must be worth to the sheet, and how far that falls with each
   *  one passed over since the last was taken: a sheet always fills. */
  bar: number;
  yields: number;
}

const picture = (key: string): Tile => ({ key, picture: openingPicture(key) });

function* numbers(from: number, rows: (family: Family) => boolean): Generator<Wanted, void> {
  for (let n = from >>> 0; ; n = n + 1 >>> 0) {
    const params = newTree(n);
    if (rows(params.family)) yield { key: keyOf(n), params };
  }
}

/** The endless sheet, from this visit's own number. */
export const anywhere = (from: number, phone = false): Source => ({
  prepared: phone ? DRAWN_KEYS.filter(key => !OPENING_KEYS.includes(key)).map(picture) : undefined,
  trees: numbers(from, () => true), first: OPENING_KEYS.map(picture), size: OPENING_KEYS.length,
  goesOn: true, fits: () => true, strange: true, bar: 0.6, yields: 0.15,
});

/** The trees of one mood, the opening sheet's among them first. */
export const ofMood = (mood: Mood, from: number): Source => ({
  trees: numbers(from, mood.rows), first: [], size: SHEET, goesOn: true, fits: mood.grown, strange: true, bar: 0.45, yields: 0.15,
  async soon() {
    const [{ finds }] = await Promise.all([opening(), loadModule()]);
    return finds.filter(find => OPENING_KEYS.includes(find.key) && mood.grown(find.glance) && mood.rows(fromRecipe(find.recipe).family)).slice(0, SHEET / 2)
      .map(({ key, glance }) => ({ ...picture(key), glance }));
  },
});

/** Small steps around a tree, the same ones each time it is asked, and the tree itself in the first place. */
export function around(find: Find, keep: readonly Keep[]): Source {
  function* steps(): Generator<Wanted, void> {
    for (let n = 0; ; n++) yield { key: on(find.key, nearStep(keep, n)), params: near(find.params, keep, n) };
  }
  return { trees: steps(), first: [{ key: find.key, picture: find.picture ?? "", find, glance: find.glance, place: 0, label: "You are here" }],
    size: SHEET, goesOn: true, fits: () => true, bar: 0.3, yields: 0.06 };
}

/** The ages shown side by side: these, with the tree's own in place of the nearest. */
const AGES = [5, 12, 25, 50, 100, 200];
export function agesAround(own: number): number[] {
  const near = AGES.reduce((best, age) => Math.abs(Math.log(age / own)) < Math.abs(Math.log(best / own)) ? age : best);
  return AGES.map(age => age === near ? own : age);
}
export const sizeOf = (age: number, height?: number | null) =>
  years(age) + " old" + (height ? ", " + height.toFixed(1) + " m tall" : "");
export const years = (age: number) => `${age} ${age === 1 ? "year" : "years"}`;

/** One tree at six ages, its own among them, and six others of its kind at its own age, each from a seed of its own. */
export function sideBySide(find: Find): Source {
  const { params } = find, own = params.family.age, next = sequence(params.seed);
  const at = (place: number, now: GrowerParams, label: string): Wanted =>
    ({ key: keyNow(find.key, params, now), params: ownTree(now), place, label });
  const ages = agesAround(own).map((age, i) => at(i, { ...params, family: { ...params.family, age } }, age === own ? `${years(age)}, this one` : years(age)));
  const seeds = Array.from({ length: SHEET / 2 }, (_, i) =>
    at(SHEET / 2 + i, { ...params, seed: Math.floor(next() * 0x1_0000_0000) }, "Another seed"));
  return { trees: [...ages, ...seeds].values(), first: [], size: SHEET, goesOn: false, fits: () => true, bar: -Infinity, yields: 0 };
}
