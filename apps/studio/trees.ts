import { PRESETS, presetById } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import { presetToParams } from "@telperion/render/family";
import { difference } from "@telperion/render/look";
import { normalizeAge, normalizeSeed, OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { admit, readRow, writeRow } from "@telperion/render/rows";

const bases = PRESETS.map(tree => ({ tree, family: presetToParams(tree).preset }));

export function sourceTree(params: GrowerParams) {
  return bases.find(base => difference(base.family, params.preset) === null)?.tree;
}

export function resetTree(params: GrowerParams): GrowerParams {
  return { ...params, family: structuredClone(params.preset) };
}

// A saved tree and a link carry the same recipe. Keep paths, not catalogue
// indices, so changing the order of controls cannot change an existing look.
export function recipe(params: GrowerParams, fallback?: string): string {
  const species = sourceTree(params)?.id ?? fallback;
  if (!species) throw Error("No matching preset for this tree");
  const { family } = presetToParams(presetById(species));
  const query = new URLSearchParams({ species, seed: String(params.seed), age: String(params.family.age) });
  for (const p of PARAMETERS) {
    if (p.path === "/age" || p.path === "/skeleton/seed") continue;
    const value = readRow(params.family, p.path);
    if (value !== readRow(family, p.path)) query.set(p.path, String(value ?? ""));
  }
  return "?" + query;
}

export function fromRecipe(search: string): GrowerParams {
  const query = new URLSearchParams(search);
  const species = query.get("species");
  const base = species ? presetToParams(presetById(species)) : OPENING_PARAMS;
  const seed = normalizeSeed(query.get("seed") ?? "") ?? base.seed;
  const age = normalizeAge(query.get("age") ?? "") ?? base.family.age;
  let family = { ...base.family, age };
  for (const [path, raw] of query) {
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
    throw Error("Cannot read My Trees");
  return list;
}

export function updateTree(store: Storage, name: string, search?: string): SavedTree[] {
  const list = savedTrees(store).filter(tree => tree.name !== name);
  if (search) list.unshift({ name, search });
  store.setItem(key, JSON.stringify(list));
  return list;
}
