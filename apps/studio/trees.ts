import { suspendJob } from "../site/page-active";
import { PRESETS, presetById, type Family } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import { presetToParams } from "@telperion/render/family";
import { difference } from "@telperion/render/look";
import { normalizeAge, normalizeSeed, OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { admit, readRow, writeRow } from "@telperion/render/rows";
import { loadModule, openTree } from "@telperion/render/module";
import { retiredRow } from "../../library/schema";
import { FIND } from "../../library/claim";

// Ordinary is no listed species, but a tree opened from an older link that names it still keeps its name.
const bases = [...PRESETS, presetById("ordinary")].map(tree => ({ tree, family: presetToParams(tree).preset }));

export function sourceTree(params: GrowerParams) {
  return bases.find(base => difference(base.family, params.preset) === null)?.tree;
}

export function resetTree(params: GrowerParams): GrowerParams {
  return { ...params, family: structuredClone(params.preset) };
}

// A saved tree and a link carry the same recipe. Keep paths, not catalogue
// indices, so changing the order of controls cannot change an existing look.
export function recipe(params: GrowerParams, fallback?: string): string {
  // A tree whose baseline is no built-in, a Library tree or a blend that
  // starts from one, is written against Ordinary: every differing row is in the recipe.
  const species = sourceTree(params)?.id ?? (!params.library && fallback || "ordinary");
  const { family } = presetToParams(presetById(species));
  const query = new URLSearchParams({ species, seed: String(params.seed), age: String(params.family.age) });
  for (const p of PARAMETERS) {
    if (p.path === "/age" || p.path === "/skeleton/seed") continue;
    const value = readRow(params.family, p.path);
    if (value !== readRow(family, p.path)) query.set(p.path, String(value ?? ""));
  }
  return "?" + query;
}

/** A link's or a Saved Look's rows under today's names, each as
 * `params/saved.rs` opens it. */
export const currentNames = (stated: Record<string, string>, family: Family) =>
  neighbourly(plateStretched(stated, family));

/** `plateElongation` shaped only bark that peels, so any other tree goes without
 * it. A value it never took goes on to the new row, which refuses it. Both names
 * at once are refused. */
function plateStretched({ "/material/plateElongation": old, ...stated }: Record<string, string>, family: Family) {
  if (old === undefined) return stated;
  if ("/material/plateStretch" in stated) throw Error(retiredRow("/material/plateElongation"));
  const peels = Number(stated["/material/exfoliation"] ?? readRow(family, "/material/exfoliation")) > 0;
  return within(old, 16) && !peels ? stated : { "/material/plateStretch": old, ...stated };
}

/** A tree once stated how high its trunk was kept bare and how hard, and now how
 * close its neighbours stood; what lifted its limbs is now its wood. A value
 * those rows never took stays, and is refused. */
function neighbourly(rows: Record<string, string>) {
  const {
    "/traits/form/crownClearFrac": bare, "/traits/form/crownClearStrength": strength = "0",
    "/traits/form/limbLift": lift = "0", ...stated
  } = rows;
  if (!within(bare ?? "0", 0.8) || !within(strength, 12) || !within(lift, 0.25)) return rows;
  if (bare === undefined || "/traits/form/neighbourCloseness" in stated) return stated;
  return { "/traits/form/neighbourCloseness": String(Number(bare) ** 2 * (0.6 + 0.07 * Number(strength))), ...stated };
}

const within = (raw: string, high: number) => raw.trim() !== "" && Number(raw) >= 0 && Number(raw) <= high;

export function fromRecipe(search: string): GrowerParams {
  const query = new URLSearchParams(search);
  const species = query.get("species");
  const base = species ? presetToParams(presetById(species)) : OPENING_PARAMS;
  const seed = normalizeSeed(query.get("seed") ?? "") ?? base.seed;
  const age = normalizeAge(query.get("age") ?? "") ?? base.family.age;
  let family = { ...base.family, age };
  for (const [path, raw] of Object.entries(currentNames(Object.fromEntries(query), family))) {
    if (!path.startsWith("/")) continue;
    const p = PARAMETERS.find(row => row.path === path);
    if (!p || path === "/age" || path === "/skeleton/seed") throw Error("Unknown trait " + path);
    if (raw === "" && p.optional) family = writeRow(family, path, undefined);
    else if (p.kind === "switch" && ["true", "false"].includes(raw)) family = writeRow(family, path, raw === "true");
    else if (p.kind !== "switch" && raw.trim() && admit(p, Number(raw)) === Number(raw))
      family = writeRow(family, path, Number(raw));
    else throw Error("Invalid value for " + p.label);
  }
  return { ...base, family, seed };
}

export interface SavedTree { name: string; search: string }
const key = "telperion.studio.v1";

export function savedTrees(store: Storage): SavedTree[] {
  const list: unknown = JSON.parse(store.getItem(key) ?? "[]");
  if (!Array.isArray(list) || !list.every(item => typeof item?.name === "string" && typeof item.search === "string"))
    throw Error("Cannot read Saved Looks");
  return list;
}

export function updateTree(store: Storage, name: string, search?: string): SavedTree[] {
  const list = savedTrees(store).filter(tree => tree.name !== name);
  if (search) list.unshift({ name, search });
  store.setItem(key, JSON.stringify(list));
  return list;
}

export function libraryJob(family: GrowerParams["family"], capture: true, signal?: AbortSignal): Promise<{ blob: Blob; buildMs: number }>;
export function libraryJob(family: GrowerParams["family"], capture: false, signal?: AbortSignal): Promise<{ buildMs: number }>;
export function libraryJob(family: GrowerParams["family"], capture: boolean, signal?: AbortSignal): Promise<{ blob?: Blob; buildMs: number }>;
export function libraryJob(family: GrowerParams["family"], capture: boolean, signal?: AbortSignal) {
  return new Promise<{ blob?: Blob; buildMs: number }>((resolve, reject) => {
    signal?.throwIfAborted();
    let worker: Worker;
    const stop = () => { finish(); reject(Error("Cancelled")); };
    const finish = () => {
      worker.terminate();
      unwatch();
      signal?.removeEventListener("abort", stop);
    };
    const start = () => {
      worker = new Worker(new URL("./library-worker.ts", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }) => {
        finish();
        if (data.error) reject(Error(data.error));
        else resolve(data);
      };
      worker.onerror = event => { finish(); reject(Error(event.message || "Cannot open tree")); };
      worker.postMessage({ family, capture });
    };
    const unwatch = suspendJob(() => worker.terminate(), start);
    signal?.addEventListener("abort", stop, { once: true });
    start();
  });
}

/** The library entry a tree was opened from, as it was published. */
export const entryOf = (tree: GrowerParams): GrowerParams =>
  ({ ...tree, family: structuredClone(tree.preset), seed: tree.preset.skeleton.seed });

/** The address of the library entry a tree was opened from, or nothing. */
export const entryUrl = ({ library }: Pick<GrowerParams, "library">) => library ? new URL("/?tree=" + library.id, location.origin).href : "";

export async function libraryTree(search: string, signal: AbortSignal, check = libraryJob) {
  const id = new URLSearchParams(search).get("tree");
  if (!id || !/^[\w-]+$/.test(id)) throw Error("Invalid tree link");
  let entry;
  try {
    const response = await fetch("/api/trees/" + id, { signal });
    if (!response.ok) throw Error();
    entry = await response.json();
  } catch {
    const preset = bases.find(base => base.tree.id === id)?.tree;
    if (!preset) throw Error("This library tree is unavailable.");
    return { name: preset.name, params: presetToParams(preset) };
  }
  const { family_json, seed, age } = entry;
  let family: GrowerParams["family"];
  try {
    await loadModule();
    family = openTree(family_json);
    await check(family, false, signal);
    if (seed !== family.skeleton.seed || age !== family.age) throw Error("Mismatched seed or age");
    if (entry.status === "stale") throw Error(entry.refusal || "This entry was marked stale.");
  } catch (error) {
    throw Error("Stale tree · " + (error instanceof Error ? error.message : String(error)));
  }
  const library = {
    id, name: String(entry.common_name), author: entry.author, licence: entry.licence, provenance: entry.provenance_json,
    ...(Array.isArray(entry.tags_json) && entry.tags_json.includes(FIND) && { found: Number(entry.created_at) }),
  };
  return { name: library.name, params: { family, seed, library, preset: structuredClone(family) } };
}
