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
  for (const [path, value] of Object.entries(changedRows(params.family, family))) query.set(path, value);
  return "?" + query;
}

/** The rows in which a tree differs from its base, as a link states them. One
 * that changed its lobes states its main veins too: by those it is told from a
 * link of before they had a row. */
export function changedRows(family: Family, base: Family): Record<string, string> {
  const differs = (path: string) => readRow(family, path) !== readRow(base, path);
  const lobed = [...LOBES, "/element/lobeBluntness"].some(differs);
  return Object.fromEntries(PARAMETERS.map(p => p.path)
    .filter(path => path !== "/age" && path !== "/skeleton/seed" && (differs(path) || lobed && path === "/element/mainVeins"))
    .map(path => [path, String(readRow(family, path) ?? "")]));
}

/** A link's or a Saved Look's rows on `base` under today's names, each as
 * `params/saved.rs` opens it. */
export const currentNames = (stated: Record<string, string>, base: GrowerParams) =>
  neighbourly(keptRays(barkNames(stated, base.family), base), base.cleared ?? CLEARED[sourceTree(base)?.id ?? ""]);

/** The curl from which bark is shed as paper, as `params/saved.rs` has it. */
const PAPERY = 0.08;

/** `plateElongation` shaped only bark that peels, so any other tree goes without
 * it, and so does one that now sheds without a curl, which none did by the old name. `exfoliation` showed only the share its curl let through, and is read so. A
 * value a row never took goes on to the new one, which refuses it. Both names of
 * a row at once are refused. */
function barkNames(rows: Record<string, string>, family: Family) {
  const { "/material/plateElongation": plates, "/material/exfoliation": sheds, ...stated } = rows;
  const shares = (raw: string | undefined, most: number) => !!raw?.trim() && Number(raw) >= 0 && Number(raw) <= most;
  if (plates !== undefined) {
    if ("/material/plateStretch" in stated) throw Error(retiredRow("/material/plateElongation"));
    const curls = Number(readRow(family, "/material/peelCurl")) >= PAPERY;
    const peels = Number(sheds ?? stated["/material/barkShedding"] ?? (curls ? readRow(family, "/material/barkShedding") : 0)) > 0;
    if (peels || !shares(plates, 16)) stated["/material/plateStretch"] = plates;
  }
  if (sheds !== undefined) {
    if ("/material/barkShedding" in stated) throw Error(retiredRow("/material/exfoliation"));
    const curl = Number(stated["/material/peelCurl"] ?? readRow(family, "/material/peelCurl"));
    stated["/material/barkShedding"] = shares(sheds, 1) ? String(curl < PAPERY ? 0 : Number(sheds) * curl) : sheds;
  }
  return stated;
}

const LOBES = ["/element/palmate", "/element/lobeCount", "/element/lobeDepth"];

/** The two that came later: what states either is no older leaf. */
const LOBES_NOW = ["mainVeins", "lobeBluntness"];

/** The three where a built-in's own have changed since. */
const LOBES_WERE: Record<string, readonly string[]> = { "japanese-maple": ["1", "3", "0.96"] };

/** `keep_the_rays` in `params/saved.rs`: a link that states lobes and none
 * of `LOBES_NOW` is from before `lobeDepth` cut between main veins too. What it leaves unsaid
 * is what its tree had then, and a value a row never took stays, to be refused. */
function keptRays(rows: Record<string, string>, base: GrowerParams) {
  if (LOBES_NOW.some(row => `/element/${row}` in rows) || !LOBES.some(path => path in rows)) return rows;
  const were = base.lobes ?? LOBES_WERE[sourceTree(base)?.id ?? ""];
  const stated = LOBES.map((path, i) => rows[path] ?? were?.[i] ?? String(readRow(base.family, path)));
  const taken = LOBES.every((path, i) => {
    const row = PARAMETERS.find(p => p.path === path)!;
    return stated[i].trim() && admit(row, Number(stated[i])) === Number(stated[i]);
  });
  if (!taken) return rows;
  const [rays, lobes, depth] = stated.map(Number);
  const lobed = lobes > 0 && depth > 0, mostly = Math.max(0, 2 * rays - 1);
  const deeper = depth + (1 - depth) * (mostly * mostly * (3 - 2 * mostly));
  return {
    ...rows,
    "/element/lobeCount": String(rays && !lobed ? 0 : lobes),
    "/element/lobeDepth": String(!rays ? depth : lobed ? deeper : 1),
    "/element/lobeBluntness": lobed && !rays ? "1" : "0",
  };
}

/** How high and how hard each built-in kept its trunk bare while it did: what a
 * link that changed one of the two left unsaid. */
const CLEARED: Record<string, readonly [string, string]> = {
  "date-palm": ["0", "0"], "european-beech": ["0.295", "11"], "japanese-maple": ["0.37", "8"],
  laurelin: ["0.59", "12"], "norway-spruce": ["0.08", "6"], ordinary: ["0.21", "0"],
  "oregon-white-oak": ["0.44", "12"], "scots-pine": ["0.688", "12"], "silver-birch": ["0.55", "0"],
  telperion: ["0.8", "0"], "weeping-willow": ["0.48", "8"], "yoshino-cherry": ["0.675", "12"],
};

/** The same two of a tree as it was published, or nothing where it states
 * neither, and its lobes where it is from before `LOBES_NOW`. */
export function asPublished(saved: unknown): Pick<GrowerParams, "cleared" | "lobes"> {
  const { traits, element } = (saved ?? {}) as { traits?: { form?: Record<string, unknown> }; element?: Record<string, unknown> };
  const form = traits?.form;
  const { crownClearFrac: high, crownClearStrength: hard } = form ?? {};
  return {
    ...(high !== undefined && { cleared: [String(high), String(hard ?? 0)] as const }),
    ...(element && !LOBES_NOW.some(row => row in element) && { lobes: LOBES.map(path => String(element[path.slice(9)])) }),
  };
}

/** A tree once stated how high its trunk was kept bare and how hard, and now how
 * close its neighbours stood; what lifted its limbs is now its wood. A value
 * those rows never took stays, and is refused. */
function neighbourly(rows: Record<string, string>, cleared = ["0", "0"] as readonly [string, string]) {
  const {
    "/traits/form/crownClearFrac": high, "/traits/form/crownClearStrength": hard,
    "/traits/form/limbLift": lift = "0", ...stated
  } = rows;
  const [bare, strength] = [high ?? cleared[0], hard ?? cleared[1]];
  if (!within(bare, 0.8) || !within(strength, 12) || !within(lift, 0.25)) return rows;
  if ((high ?? hard) === undefined || "/traits/form/neighbourCloseness" in stated) return stated;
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
  for (const [path, raw] of Object.entries(currentNames(Object.fromEntries(query), base))) {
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
  return { name: library.name, params: { family, seed, library, preset: structuredClone(family), ...asPublished(family_json) } };
}
