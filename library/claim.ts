/* What a claim is, for the page and the server alike.
 *
 * A find is a tree somebody came upon in the explorer. Claimed, it stands in
 * the library with two tags: `FIND`, which keeps it on a shelf of its own, and
 * its mark, by which an already claimed tree is known.
 *
 * TWO RECIPES ARE THE SAME TREE when every row is the same and so is the seed,
 * whatever the age: a tree is the same tree when it is older. Rows are compared
 * to six digits, so a value that went through text stays itself. Another seed
 * is another tree, a sibling. A row that stands where Ordinary's does is left
 * out, so a row the catalogue adds later, at its resting value, changes no mark. */

import { PARAMETERS, type Family } from "../src/browser/parameters.generated";
import { CATALOGUE } from "../src/browser/presets.generated";

/** No tag a person would write themselves: trees published before finds existed keep their shelf. */
export const FIND = "found-in-explorer";
const MARK = /^find-[0-9a-f]{24}$/;
/** Whether a stored tree carries the tag bound to it, in SQL. */
export const HAS_TAG = "EXISTS (SELECT 1 FROM json_each(tags_json) WHERE value=?)";
export const isMark = (tag: string) => MARK.test(tag);

const at = (family: Family, path: string) =>
  path.slice(1).split("/").reduce<unknown>((node, key) => (node as Record<string, unknown> | undefined)?.[key], family);
const text = (value: unknown) => typeof value === "number" ? String(Number(value.toPrecision(6))) : String(value ?? "");

/** The tag that knows this tree again: a digest of what makes it itself. */
export async function mark(family: Family): Promise<string> {
  const ordinary = CATALOGUE.find(({ id }) => id === "ordinary")!.family;
  const lines = [`seed=${family.skeleton.seed}`];
  for (const { path } of PARAMETERS) {
    if (path === "/age" || path === "/skeleton/seed") continue;
    const value = text(at(family, path));
    if (value !== text(at(ordinary, path))) lines.push(path + "=" + value);
  }
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(lines.sort().join("\n"))));
  return "find-" + Array.from(hash.subarray(0, 12), byte => byte.toString(16).padStart(2, "0")).join("");
}

/** A find's tags as the library stores them. The mark is always worked out
 *  from the tree itself: one that was sent is not believed. */
export async function claimed(tags: string[], family: Family): Promise<string[]> {
  const own = tags.filter(tag => !isMark(tag));
  return own.includes(FIND) ? [FIND, await mark(family), ...own.filter(tag => tag !== FIND)].slice(0, 12) : own;
}
