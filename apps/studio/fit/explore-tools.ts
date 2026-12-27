/* The explorer for an AI client: a tree nobody has named, small steps around
 * the open one, further out in one direction, and the claim. The rules are the
 * page's own (`explore/`): the same trees, the same parts to keep, the same
 * word on what is a tree. Every step ends as one of the Fit timeline. */

import { glance } from "../explore/looks";
import { moodOf, MOODS } from "../explore/moods";
import { candidate } from "../explore/space";
import { stands, type Metrics } from "../explore/stands";
import { canStep, KEEPS, near, type Keep } from "../explore/steps";
import { newWay, outward, type Grow } from "../explore/further";
import { toFamily } from "@telperion/render/family";
import { randomSeed, SEED_MAX, type GrowerParams } from "@telperion/render/params";
import type { LiveTool } from "../../../workers/mcp/src/protocol";
import { FIND } from "../../../library/claim";
import { sourceTree } from "../trees";
import { LICENCE } from "../add-tree";
import { setMetadata, type Draft } from "./draft";
import { changes } from "./tools";

/** The tools that put another tree on the canvas, each as a step of the timeline. */
export const EXPLORES: readonly LiveTool[] = ["find_new_tree", "more_like_this", "go_further_out"];
export type Explores = "find_new_tree" | "more_like_this" | "go_further_out";

/** A tree to put on the canvas, and what the timeline says of it; or what to answer instead. */
export type Found = { params: GrowerParams; note: string; say: object } | { say: object };

/** So long, in milliseconds, one call may look before it answers "running": the page still has to draw. */
const PATIENCE = 12_000;
const LATE = Symbol("late");

function inTime<T>(work: Promise<T>, most: number): Promise<T | typeof LATE> {
  let bell: ReturnType<typeof setTimeout> | undefined;
  return Promise.race([work, new Promise<typeof LATE>(resolve => { bell = setTimeout(() => resolve(LATE), most); })])
    .finally(() => clearTimeout(bell));
}

function keeping(keep: unknown): Keep[] {
  if (keep === undefined) return [];
  if (!Array.isArray(keep) || !keep.every(part => KEEPS.includes(part))) throw Error("bad-argument · keep is a list of " + KEEPS.join(", "));
  if (!canStep(keep)) throw Error("nothing-left · Every part is kept, so nothing can change; leave one out of keep");
  return keep;
}

/** The first tree of `trees` that grows, is one and fits, looked for no longer than a call may take. */
async function first(trees: Iterable<GrowerParams>, grow: Grow, fits: (params: GrowerParams, grown: Metrics) => boolean, patience: number) {
  const until = Date.now() + patience;
  for (const params of trees) {
    const grown = await inTime(grow(params), until - Date.now());
    if (grown === LATE) return null;
    if (grown && stands(grown).stands && fits(params, grown as Metrics)) return params;
  }
  return null;
}
const AGAIN = { status: "running", next: "None found yet. Call this tool again with the same input to go on looking." };

/** A tree of the endless sheet, of a mood where one is asked for. */
export async function findTree(grow: Grow, { mood: id }: Record<string, unknown>, patience = PATIENCE): Promise<Found> {
  const mood = typeof id === "string" ? moodOf(id) : null;
  if (id !== undefined && !mood) throw Error("bad-argument · mood is " + MOODS.map(m => m.id).join(", "));
  function* trees() {
    for (let n = randomSeed(); ; n = n + 1 >>> 0) {
      const params = candidate(n);
      if (!mood || mood.rows(params.family)) yield params;
    }
  }
  const params = await first(trees(), grow, (now, grown) => !mood || mood.grown(glance(toFamily(now), grown)), patience);
  return params ? { params, note: mood ? `a new tree: ${mood.name.toLowerCase()}` : "a new tree", say: {} } : { say: AGAIN };
}

/** One small step from the open tree, another one at every call. */
export async function moreLikeThis(grow: Grow, from: GrowerParams, args: Record<string, unknown>, patience = PATIENCE): Promise<Found> {
  const keep = keeping(args.keep);
  function* trees() { for (let n = randomSeed(); ; n = n + 1 >>> 0) yield near(from, keep, n); }
  const params = await first(trees(), grow, () => true, patience);
  return params ? { params, note: "more like this" + kept(keep), say: { kept: keep } } : { say: AGAIN };
}
const kept = (keep: readonly Keep[]) => keep.length ? `, keeping ${keep.join(" and ")}` : "";

/** One step on from the open tree in a direction, walked back where it ends in no tree. */
export async function goFurther(grow: Grow, from: GrowerParams, args: Record<string, unknown>, patience = PATIENCE): Promise<Found> {
  const keep = keeping(args.keep), { direction = newWay() } = args;
  if (!Number.isInteger(direction) || (direction as number) < 0 || (direction as number) > SEED_MAX) throw Error("bad-argument · direction is the number a step further out gave");
  const way = direction as number;
  const step = await inTime(outward(from, keep, way, 0, grow), patience);
  if (step === LATE) return { say: { status: "running", direction, kept: keep, next: "Still growing. Call go_further_out again with this direction and the same keep." } };
  const { next, end } = step;
  const ends = end && { ended: end, next: "This direction ends here. Leave direction out to go on in another one." };
  if (!next) return { say: { status: "ended", direction, kept: keep, ...ends } };
  return { params: next.params, note: "further out" + kept(keep), say: { direction, kept: keep,
    ...(ends ?? { next: "Pass this direction to go on the same way, or leave it out for another." }) } };
}

/** What an explorer's tool finds from the tree on the canvas. */
export function explore(tool: Explores, grow: Grow, from: GrowerParams, args: Record<string, unknown>): Promise<Found> {
  return tool === "find_new_tree" ? findTree(grow, args) : tool === "more_like_this" ? moreLikeThis(grow, from, args) : goFurther(grow, from, args);
}

/** The draft of a claim: a name and a finder, on the shelf of trees people found. */
export function claiming(draft: Draft, params: GrowerParams, { name, finder }: Record<string, unknown>): Draft {
  if (params.library || sourceTree(params) || Object.keys(changes({ ...params, family: params.preset }, params)).some(path => path !== "/age" && path !== "/skeleton/seed"))
    throw Error("not-a-find · Only a tree as it was found can be claimed: start with find_new_tree or take a step from this one. A tree shaped by hand is published with publish_to_library");
  const { published: _, ...rest } = draft;
  return setMetadata({ ...rest, scientific_name: "", summary: "", notes: "Found in the explorer.", sources: [], citations: {}, licence: LICENCE },
    { common_name: name ?? "", author: finder ?? draft.author, tags: [FIND] });
}
