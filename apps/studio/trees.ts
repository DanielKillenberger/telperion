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

/** The curl from which bark is shed as paper, as `params/saved.rs` has it. */
const PAPERY = 0.08;

/** A link's or a Saved Look's rows under today's names. `plateElongation` shaped
 * only bark that peels, so any other tree goes without it, as `params/saved.rs`
 * opens one. `exfoliation` showed
 * only the share its curl let through, and is read so. A value a
 * row never took goes on to the new one, which refuses it. Both names of a row
 * at once are refused, there as here. */
export function currentNames(rows: Record<string, string>, family: Family) {
  const { "/material/plateElongation": plates, "/material/exfoliation": sheds, ...stated } = rows;
  const shares = (raw: string | undefined, most: number) => !!raw?.trim() && Number(raw) >= 0 && Number(raw) <= most;
  if (plates !== undefined) {
    if ("/material/plateStretch" in stated) throw Error(retiredRow("/material/plateElongation"));
    const peels = Number(sheds ?? stated["/material/barkShedding"] ?? readRow(family, "/material/barkShedding")) > 0;
    if (peels || !shares(plates, 16)) stated["/material/plateStretch"] = plates;
  }
  if (sheds !== undefined) {
    if ("/material/barkShedding" in stated) throw Error(retiredRow("/material/exfoliation"));
    const curl = Number(stated["/material/peelCurl"] ?? readRow(family, "/material/peelCurl"));
    stated["/material/barkShedding"] = shares(sheds, 1) ? String(curl < PAPERY ? 0 : Number(sheds) * curl) : sheds;
  }
  return stated;
}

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
