import { PRESETS, presetById } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import { presetToParams } from "@telperion/render/family";
import { difference } from "@telperion/render/look";
import { normalizeAge, normalizeSeed, OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { admit, readRow, writeRow } from "@telperion/render/rows";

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
    const worker = new Worker(new URL("./library-worker.ts", import.meta.url), { type: "module" });
    const stop = () => { worker.terminate(); reject(Error("Cancelled")); };
    signal?.addEventListener("abort", stop, { once: true });
    worker.onmessage = ({ data }) => {
      worker.terminate();
      signal?.removeEventListener("abort", stop);
      if (data.error) reject(Error(data.error));
      else resolve(data);
    };
    worker.onerror = event => { worker.terminate(); reject(Error(event.message || "Cannot open tree")); };
    worker.postMessage({ family, capture });
  });
}

const RETIRED_HABIT_KEYS = [
  "reachProbeSteps", "apicalDominance", "whorlStrength", "leaderInternode", "lateralsPerStation",
  "lateralPitch", "pitchVariation", "pitchByHeight", "raggedReach", "risePrimary", "riseSecondary",
  "crookedness", "lateralSpacing", "lateralLengthRatio", "lateralOrders", "attractorWeight",
  "twigTipTaper", "sheddingThreshold", "codominance", "forkHeight", "forkHeightSpread", "forkWays",
  "forkDivergence", "forkLean", "forkLeanSpread",
] as const;
const RETIRED_ENVELOPE_KEYS = [
  "height", "crownBase", "spread", "fullness", "shoulder", "irregularity", "lobeScale",
] as const;
const RETIRED_GROWTH_KEYS = [
  "influenceRadius", "killDistance", "stepDistance", "trunkHeight", "maxNodes", "maxTurnPerStep",
] as const;
const RETIRED_TWIG_KEYS = [
  "lengthRatio", "ratioPower", "internodeFactor", "maxInternodes", "laterals", "generations",
  "limbRadius", "reach", "angle", "angleVariation", "vigourVariation", "divergence", "hang",
  "pendulousLength", "pendulousRadius", "curtainSeparation", "sag", "pendulousVariation",
  "curtainDrop", "curtainClearance", "maxDroop", "curtainStepClearance",
] as const;
const RETIRED_RADII_KEYS = [
  "forkExponent", "lengthTaper", "maxTaperExponent", "lateralShare", "forkBalance", "girthHold", "girthFall",
] as const;
const RETIRED_SURFACE_MESSAGES = new Map<string, string>([
  ["lobes", "/surface/lobes is retired: rigid periodic trunk lobes were replaced by continuous organic /surface/cambialFluting (0..=1)"],
  ["lobeDepth", "/surface/lobeDepth is retired: periodic trunk lobe depth was replaced by continuous organic /surface/cambialFluting (0..=1)"],
  ["twistRate", "/surface/twistRate is retired: use continuous helical /surface/spiralGrain (-1..=1)"],
]);

function stripRetiredGroup(parent: Record<string, unknown>, group: string, keys: readonly string[]) {
  const child = parent[group];
  if (!child || typeof child !== "object" || Array.isArray(child)) return;
  const record = child as Record<string, unknown>;
  for (const key of keys) delete record[key];
  if (Object.keys(record).length === 0) delete parent[group];
}

/** Frozen library entries can predate added rows or still carry retired legacy
    scaffold/radii/shellDepth rows. Clone and strip only those exact known
    no-op retired keys before validation and editing. Visually active retired
    surface fluting rows are refused by name with their replacements; unknown
    keys (including inside retired groups) and invalid values still fail. */
export function hydrate<T extends GrowerParams["family"]>(family: T): T {
  const copy = structuredClone(family);
  const raw = copy as unknown as Record<string, unknown>;
  delete raw.shellDepth;
  const sk = raw.skeleton;
  if (sk && typeof sk === "object" && !Array.isArray(sk)) {
    const skeleton = sk as Record<string, unknown>;
    for (const k of ["attractors", "samplingAttemptsPerAttractor", "step"]) delete skeleton[k];
    stripRetiredGroup(skeleton, "habit", RETIRED_HABIT_KEYS);
    stripRetiredGroup(skeleton, "envelope", RETIRED_ENVELOPE_KEYS);
    stripRetiredGroup(skeleton, "growth", RETIRED_GROWTH_KEYS);
    const bias = skeleton.bias;
    if (bias && typeof bias === "object" && !Array.isArray(bias)) {
      const b = bias as Record<string, unknown>;
      delete b.gravitropism;
      delete b.lean;
    }
    const twigs = skeleton.twigs;
    if (twigs && typeof twigs === "object" && !Array.isArray(twigs)) {
      const tw = twigs as Record<string, unknown>;
      for (const k of RETIRED_TWIG_KEYS) delete tw[k];
      const twig = tw.twig;
      if (twig && typeof twig === "object" && !Array.isArray(twig)) {
        const t = twig as Record<string, unknown>;
        delete t.length;
        delete t.bearingDiameter;
      }
    }
  }
  const radii = raw.radii;
  if (radii && typeof radii === "object" && !Array.isArray(radii)) {
    const r = radii as Record<string, unknown>;
    for (const k of RETIRED_RADII_KEYS) delete r[k];
  }
  const surf = raw.surface;
  if (surf && typeof surf === "object" && !Array.isArray(surf)) {
    const s = surf as Record<string, unknown>;
    for (const [k, message] of RETIRED_SURFACE_MESSAGES)
      if (Object.hasOwn(s, k)) throw Error(message);
  }
  const { form, wood } = copy.traits;
  const { light } = copy.supernatural;
  const { element, canopy, surface, material, bloom } = copy;
  if (bloom.flowering === undefined) bloom.flowering = 0;
  if (bloom.axillaryShare === undefined) bloom.axillaryShare = 0;
  if (bloom.corollaFusion === undefined) bloom.corollaFusion = 0;
  if (bloom.bilateralSymmetry === undefined) bloom.bilateralSymmetry = 0;
  if (bloom.lowerLipScale === undefined) bloom.lowerLipScale = 0;
  if (bloom.oldWoodFlowering === undefined) bloom.oldWoodFlowering = 0;
  bloom.lateralFlowering ??= 0;
  // A stalk was as thick as the stamens drawn before it had a width of its own.
  const { enabled, bloom: glow } = copy.supernatural;
  bloom.pedicelWidth ??= (enabled ? glow?.stamenWidth : undefined) ?? bloom.stamenWidth ?? 0.0004;
  bloom.pedicelVariation ??= 0;
  bloom.spreadVariation ??= 0;
  if (bloom.fruitSet === undefined) bloom.fruitSet = 0;
  if (bloom.ovaryExpansion === undefined) bloom.ovaryExpansion = 1;
  if (bloom.axialExpansion === undefined) bloom.axialExpansion = 1;
  bloom.displayPhase ??= 0.5;
  bloom.budburst ??= 0.26;
  bloom.senescence ??= 0.63;
  bloom.senescenceDuration ??= 0.2;
  bloom.anthocyanin ??= 0;
  if (bloom.seasonAdvance === undefined) bloom.seasonAdvance = 0;
  if (material.fruitRed === undefined) material.fruitRed = 0.55;
  if (material.fruitGreen === undefined) material.fruitGreen = 0.06;
  if (material.fruitBlue === undefined) material.fruitBlue = 0.02;
  if (material.fruitRoughness === undefined) material.fruitRoughness = 0.45;
  // An older family's stalks keep the shoot's colour.
  for (const [row, value] of [
    ["stalkRed", 0.24], ["stalkGreen", 0.27], ["stalkBlue", 0.09],
    ["cupRed", 0.26], ["cupGreen", 0.07], ["cupBlue", 0.05], ["stalkShare", 0],
  ] as const) if (material[row] === undefined) material[row] = value;
  if (surface.cambialFluting === undefined) surface.cambialFluting = 0;
  if (surface.spiralGrain === undefined) surface.spiralGrain = 0;
  if (material.leafFormVariation === undefined) material.leafFormVariation = 0;
  if (material.leafChromaVariation === undefined) material.leafChromaVariation = 0;
  if (form.limbLift === undefined) form.limbLift = 0;
  if (form.apicalRelax === undefined) form.apicalRelax = 0;
  if (form.apicalRelaxHeightM === undefined) form.apicalRelaxHeightM = 0;
  if (form.sympodialOrderDecay === undefined) form.sympodialOrderDecay = 0;
  if (form.crownClearStrength === undefined) form.crownClearStrength = 0;
  if (form.oppositeBranching === undefined) form.oppositeBranching = 0;
  if (form.basitony === undefined) form.basitony = 0;
  if (form.basalStoolSpread === undefined) form.basalStoolSpread = 0;
  if (form.basalBudRelease === undefined) form.basalBudRelease = 0;
  if (form.basalDecumbency === undefined) form.basalDecumbency = 0;
  if (form.crownArrest === undefined) form.crownArrest = 0;
  if (wood.storageParenchyma === undefined) wood.storageParenchyma = 0;
  if (wood.storageFocus === undefined) wood.storageFocus = 0.5;
  if (canopy.oppositeLeaves === undefined) canopy.oppositeLeaves = 0;
  if (canopy.axillaryFlush === undefined) canopy.axillaryFlush = 0;
  if (canopy.apicalTuft === undefined) canopy.apicalTuft = 0;
  if (canopy.basalShedding === undefined) canopy.basalShedding = 0;
  if (canopy.caulineStemShare === undefined) canopy.caulineStemShare = 0;
  if (canopy.leafSplay === undefined) canopy.leafSplay = 0;
  if (form.shootOrthotropy === undefined) form.shootOrthotropy = 0;
  if (canopy.branchRosette === undefined) canopy.branchRosette = 0;
  if (canopy.leafletFanSpread === undefined) canopy.leafletFanSpread = 0;
  if (canopy.leafletFanArc === undefined) canopy.leafletFanArc = 180;
  if (canopy.pinnaContinuation === undefined) canopy.pinnaContinuation = 0;
  if (canopy.leafletTaper === undefined) canopy.leafletTaper = 0;
  if (light.lustre === undefined) light.lustre = 0;
  if (light.throat === undefined) light.throat = 0;
  if (element.marginRoll === undefined) element.marginRoll = 0;
  if (material.leafBackPubescence === undefined) material.leafBackPubescence = 0;
  if (element.scaleAppress === undefined) element.scaleAppress = 0;
  if (canopy.sprayFlatten === undefined) canopy.sprayFlatten = 0;
  return copy;
}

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
    family = hydrate(family_json);
    await check(family, false, signal);
    if (seed !== family.skeleton.seed || age !== family.age) throw Error("Mismatched seed or age");
    if (entry.status === "stale") throw Error(entry.refusal || "This entry was marked stale.");
  } catch (error) {
    throw Error("Stale tree · " + (error instanceof Error ? error.message : String(error)));
  }
  const library = {
    name: String(entry.common_name), author: entry.author, licence: entry.licence, provenance: entry.provenance_json,
  };
  return { name: library.name, params: { family, seed, library, preset: structuredClone(family) } };
}
