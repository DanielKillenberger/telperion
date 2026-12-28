import { PRESETS, presetById, type Family } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import type { View } from "@telperion/render";
import { presetToParams } from "@telperion/render/family";
import { normalizeAge, normalizeSeed, OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { admit, readRow, writeRow } from "@telperion/render/rows";
import { isFindKey } from "./explore/address";
import { moodOf } from "./explore/moods";
import { canStep, KEEPS, type Keep } from "./explore/steps";
import { FEATURED } from "./two-trees";
import { currentNames, sourceTree } from "./trees";

export const STUDIO_TABS = ["Trees", "Blend", "Sculpt", "All Traits", "AI Fit", "Scene"] as const;
export type StudioTab = (typeof STUDIO_TABS)[number];
export type SingleTreeTab = Exclude<StudioTab, "Blend">;
export type PanelSlug = "sculpt" | "traits" | "fit" | "scene";
export type HistoryMode = "push" | "replace";

export const DEFAULT_PRESET_ID = "european-beech";
export const DEFAULT_STUDIO_SEED = OPENING_PARAMS.seed;
export const DEFAULT_BLEND_IDS: readonly [string, string, string] = [
  "oregon-white-oak",
  "norway-spruce",
  "silver-birch",
];
export const DEFAULT_BLEND_WEIGHTS: readonly number[] = [0.5, 0.5];
export const DEFAULT_PAIR_IDS: readonly [string, string] = [FEATURED[0], FEATURED[1]];

const TAB_TO_SLUG: Record<Exclude<SingleTreeTab, "Trees">, PanelSlug> = {
  Sculpt: "sculpt",
  "All Traits": "traits",
  "AI Fit": "fit",
  Scene: "scene",
};

const SLUG_TO_TAB = new Map<string, SingleTreeTab>([
  ["trees", "Trees"],
  ["sculpt", "Sculpt"],
  ["traits", "All Traits"],
  ["fit", "AI Fit"],
  ["scene", "Scene"],
]);

const VALID_VIEWS = new Set<View>(["whole", "bare", "leaf"]);
/** The species a person picks from, in the two-tree and blend views. */
const LISTED_IDS = new Set(PRESETS.map((p) => p.id));
/** What a single-tree link may open: the listed species and the Ordinary
 *  baseline, which older links and saved looks still name. */
const PRESET_IDS = new Set([...LISTED_IDS, "ordinary"]);

const SHORT_NAMES = new Map<string, string>([
  ["oregon-white-oak", "Oak"],
  ["norway-spruce", "Spruce"],
  ["scots-pine", "Pine"],
  ["japanese-maple", "Maple"],
  ["european-beech", "Beech"],
  ["silver-birch", "Birch"],
  ["weeping-willow", "Willow"],
  ["date-palm", "Palm"],
  ["yoshino-cherry", "Cherry"],
  ["telperion", "Telperion"],
  ["laurelin", "Laurelin"],
]);

export interface TreeRoute {
  mode: "tree";
  presetId: string;
  communityId: string | null;
  giftId: string | null;
  look: string | null;
  lookSpecies: string | null;
  tab: SingleTreeTab;
  seed: number;
  age: number;
  view: View;
  wind: number;
  colliders: boolean;
  panelHidden: boolean;
  overrides: Record<string, string>;
}

export interface BlendRoute {
  mode: "blend";
  ids: [string, string, string];
  weights: number[];
  seed: number;
  wind: number;
  colliders: boolean;
  panelHidden: boolean;
}

export interface TwoTreesRoute {
  mode: "two-trees";
  pair: [string, string];
}

/** The explorer: its sheet or one mood of it, one find by its key, at another
 *  age or seed where the address says so, or a sheet around that find. */
export interface ExploreRoute {
  mode: "explore";
  catalogue?: "known" | "new" | "claimed";
  key: string | null;
  seed: number | null;
  age: number | null;
  view: "like" | "beside" | null;
  keep: readonly Keep[];
  mood: string | null;
}
export const SHEET_ROUTE: ExploreRoute = { mode: "explore", key: null, seed: null, age: null, view: null, keep: [], mood: null };
const AROUND = { like: "like", beside: "side-by-side" } as const;

export type StudioRoute = TreeRoute | BlendRoute | TwoTreesRoute | ExploreRoute;

export interface DecodedRoute {
  route: StudioRoute;
  params: GrowerParams;
  warning: string | null;
  hasExplicitSeed: boolean;
  hasExplicitAge: boolean;
}

export interface TreeBaseline {
  seed?: number;
  age?: number;
}

export type BreadcrumbAction =
  | { kind: "studio" }
  | { kind: "preset"; presetId: string }
  | { kind: "trees-tab" }
  | { kind: "href"; href: string };

export interface BreadcrumbSegment {
  id: string;
  label: string;
  action?: BreadcrumbAction;
  current?: boolean;
  emphasize?: boolean;
  speciesTokens?: { id: string; label: string; presetId: string }[];
}

export function isPresetId(id: string | null | undefined): id is string {
  return typeof id === "string" && PRESET_IDS.has(id);
}

function isListedId(id: string | null | undefined): id is string {
  return typeof id === "string" && LISTED_IDS.has(id);
}

/** A Public Tree Library id: the UUID a publication is stored under. */
const LIBRARY_ID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;

/** A species the Explorer can blend: a built-in preset or a Library tree. */
export function isSpeciesId(id: string | null | undefined): id is string {
  return isListedId(id) || typeof id === "string" && LIBRARY_ID.test(id);
}

export function shortSpeciesName(id: string): string {
  const mapped = SHORT_NAMES.get(id);
  if (mapped) return mapped;
  if (LIBRARY_ID.test(id)) return "Library tree";
  const preset = PRESETS.find((p) => p.id === id);
  if (!preset) return id;
  const words = preset.name.trim().split(/\s+/);
  return words[words.length - 1] ?? preset.name;
}

export function defaultAgeForPreset(presetId: string): number {
  return presetById(isPresetId(presetId) ? presetId : DEFAULT_PRESET_ID).age;
}

function parseView(raw: string | null): View {
  return raw !== null && VALID_VIEWS.has(raw as View) ? (raw as View) : "whole";
}

function parseWind(raw: string | null): number {
  if (raw === null || !raw.trim()) return 0;
  const n = Number(raw);
  if (!Number.isFinite(n)) return 0;
  return Math.max(0, Math.min(1, Math.round(n * 100) / 100));
}

function formatWind(wind: number): string | null {
  const rounded = Math.max(0, Math.min(1, Math.round(wind * 100) / 100));
  if (rounded <= 0) return null;
  return String(rounded);
}

function parseWeights(raw: string | null, count: 2 | 3): number[] {
  const fallback = count === 3 ? [1 / 3, 1 / 3, 1 / 3] : [...DEFAULT_BLEND_WEIGHTS];
  if (!raw) return fallback;
  const parts = raw.split(",").map((s) => Number(s.trim()));
  if (parts.length !== count || parts.some((n) => !Number.isFinite(n) || n < 0)) {
    return fallback;
  }
  const sum = parts.reduce((acc, n) => acc + n, 0);
  if (sum <= 0 || !Number.isFinite(sum)) return fallback;
  return parts.map((n) => n / sum);
}

function formatWeightNumber(w: number): string {
  const clamped = Math.max(0, Math.min(1, w));
  return String(clamped);
}

function formatWeights(weights: readonly number[]): string {
  return weights.map(formatWeightNumber).join(",");
}

function isDefaultTwoWeights(weights: readonly number[]): boolean {
  return weights.length === 2 && weights[0] === 0.5 && weights[1] === 0.5;
}

function extractOverrides(query: URLSearchParams): Record<string, string> {
  const overrides: Record<string, string> = {};
  for (const [key, value] of query) {
    if (key.startsWith("/")) overrides[key] = value;
  }
  return overrides;
}

export function applyTraitOverrides(base: GrowerParams, overrides: Record<string, string>): GrowerParams {
  let family = base.family;
  for (const [path, raw] of Object.entries(currentNames(overrides, base.family))) {
    const p = PARAMETERS.find((row) => row.path === path);
    if (!p || path === "/age" || path === "/skeleton/seed") throw Error("Unknown trait " + path);
    if (raw === "" && p.optional) {
      family = writeRow(family, path, undefined);
    } else if (p.kind === "switch" && (raw === "true" || raw === "false")) {
      family = writeRow(family, path, raw === "true");
    } else if (p.kind !== "switch" && raw.trim() && admit(p, Number(raw)) === Number(raw)) {
      family = writeRow(family, path, Number(raw));
    } else {
      throw Error("Invalid value for " + p.label);
    }
  }
  return { ...base, family };
}

export function diffTraitOverrides(
  params: GrowerParams,
  presetId: string,
  baselineFamily?: Family,
): Record<string, string> {
  const baseline = baselineFamily
    ?? (params.library
      ? params.preset
      : presetToParams(presetById(isPresetId(presetId) ? presetId : DEFAULT_PRESET_ID)).family);
  const out: Record<string, string> = {};
  for (const p of PARAMETERS) {
    if (p.path === "/age" || p.path === "/skeleton/seed") continue;
    const value = readRow(params.family, p.path);
    if (value !== readRow(baseline, p.path)) {
      out[p.path] = String(value ?? "");
    }
  }
  return out;
}

export function paramsFromTreeRoute(route: TreeRoute): GrowerParams {
  const preset = presetById(isPresetId(route.presetId) ? route.presetId : DEFAULT_PRESET_ID);
  const base = presetToParams(preset);
  const withCore: GrowerParams = {
    ...base,
    family: { ...base.family, age: route.age },
    seed: route.seed,
  };
  return applyTraitOverrides(withCore, route.overrides);
}

export function applyBaselineRouteOverrides(
  baseline: GrowerParams,
  route: TreeRoute,
  explicit: { seed: boolean; age: boolean },
): { params: GrowerParams; warning: string | null } {
  const withCore: GrowerParams = {
    ...baseline,
    seed: explicit.seed ? route.seed : baseline.seed,
    family: explicit.age ? { ...baseline.family, age: route.age } : structuredClone(baseline.family),
  };
  if (!Object.keys(route.overrides).length) {
    return { params: withCore, warning: null };
  }
  try {
    return { params: applyTraitOverrides(withCore, route.overrides), warning: null };
  } catch (error) {
    return {
      params: withCore,
      warning: error instanceof Error ? error.message : String(error),
    };
  }
}

function sanitizeId(raw: string | null): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  return /^[\w-]+$/.test(trimmed) ? trimmed : null;
}

function cleanPathSegments(pathname: string): string[] {
  return pathname
    .replace(/\/index\.html$/i, "")
    .split("/")
    .filter(Boolean)
    .map((s) => {
      try {
        return decodeURIComponent(s);
      } catch {
        return s;
      }
    });
}

function defaultFallback(warning: string): DecodedRoute {
  const base = OPENING_PARAMS;
  return {
    route: {
      mode: "tree",
      presetId: DEFAULT_PRESET_ID,
      communityId: null,
      giftId: null,
      look: null,
      lookSpecies: null,
      tab: "Trees",
      seed: base.seed,
      age: base.family.age,
      view: "whole",
      wind: 0,
      colliders: false,
      panelHidden: false,
      overrides: {},
    },
    params: base,
    warning,
    hasExplicitSeed: false,
    hasExplicitAge: false,
  };
}

/** What the root address must carry to mean a tree; bare, or with anything else, it is the sheet. */
const TREE_KEYS = ["tree", "community", "look", "preset", "species", "tab", "seed", "age", "view", "wind", "colliders", "panel"];

/** `/` for the sheet, `/find/<key>` for one find and `/find/<key>/like` for the sheet around it, or nothing for another address. */
function decodeExplore(segments: string[], query: URLSearchParams): DecodedRoute | null {
  const [head, key, around, ...rest] = segments;
  const sheet = segments.length === 0 && ![...query.keys()].some(name => name.startsWith("/") || TREE_KEYS.includes(name));
  if (!sheet && head !== "find") return null;
  const view = (["like", "beside"] as const).find(name => AROUND[name] === around) ?? null;
  const known = head === "find" && rest.length === 0 && (view || !around) && isFindKey(key ?? "") ? key : null;
  const keep = KEEPS.filter(name => view === "like" && query.get("keep")?.split(",").includes(name));
  const catalogue = sheet && (["known", "claimed", "new"] as const).find(key => query.has(key));
  const seed = known && normalizeSeed(query.get("seed") ?? ""), age = known && normalizeAge(query.get("age") ?? "");
  return {
    route: { mode: "explore", ...(catalogue && { catalogue }), key: known, seed: seed || seed === 0 ? seed : null, age: age || null,
      view: known ? view : null, keep: canStep(keep) ? keep : [], mood: sheet ? moodOf(query.get("mood"))?.id ?? null : null },
    params: OPENING_PARAMS,
    warning: sheet || known ? null : "There is no tree at this address",
    hasExplicitSeed: seed !== null && seed !== "",
    hasExplicitAge: !!age,
  };
}

export function decodeRoute(pathname: string, search: string): DecodedRoute {
  const segments = cleanPathSegments(pathname);
  const query = new URLSearchParams(search);
  const warnings: string[] = [];

  // Mode: /two-trees (exact 1 segment)
  if (segments[0] === "two-trees") {
    if (segments.length !== 1) {
      return defaultFallback(`Unknown route: /${segments.join("/")}`);
    }
    const rawLeft = query.get("left");
    const rawRight = query.get("right");
    const left = isListedId(rawLeft) ? rawLeft : DEFAULT_PAIR_IDS[0];
    const right = isListedId(rawRight) ? rawRight : DEFAULT_PAIR_IDS[1];
    if (rawLeft && !isListedId(rawLeft)) warnings.push(`Unknown tree preset: ${rawLeft}`);
    if (rawRight && !isListedId(rawRight)) warnings.push(`Unknown tree preset: ${rawRight}`);
    return {
      route: { mode: "two-trees", pair: [left, right] },
      params: OPENING_PARAMS,
      warning: warnings.length ? warnings.join(" · ") : null,
      hasExplicitSeed: false,
      hasExplicitAge: false,
    };
  }

  const explored = decodeExplore(segments, query);
  if (explored) return explored;

  const giftPath = segments[0] === "tree" && segments[1] === "gift";
  const giftId = giftPath && segments.length === 3 ? sanitizeId(segments[2]) : null;
  if (giftPath && !giftId) return defaultFallback("Invalid gift tree link");

  // Mode: /blend (exact 1 segment) or /tree/<preset-id>/blend (exact 3 segments)
  const isRootBlend = segments[0] === "blend" && segments.length === 1;
  const isTreeBlend = !giftPath && segments[0] === "tree" && segments.length === 3 && segments[2].toLowerCase() === "blend";
  if (isRootBlend || isTreeBlend) {
    const pathPreset = isTreeBlend ? segments[1] : null;
    const rawA = query.get("a") ?? pathPreset;
    const rawB = query.get("b");
    const rawC = query.get("c");
    const valid = (id: string | null): id is string => !!id?.startsWith("@") && isFindKey(id.slice(1)) || isSpeciesId(id);
    const a = valid(rawA) ? rawA : DEFAULT_BLEND_IDS[0];
    const b = valid(rawB) ? rawB : DEFAULT_BLEND_IDS[1];
    const c = valid(rawC) ? rawC : DEFAULT_BLEND_IDS[2];
    if (rawA && !valid(rawA)) warnings.push(`Unknown tree preset: ${rawA}`);
    if (rawB && !valid(rawB)) warnings.push(`Unknown tree preset: ${rawB}`);
    if (rawC && !valid(rawC)) warnings.push(`Unknown tree preset: ${rawC}`);
    const rawW = query.get("w");
    const weightParts = rawW ? rawW.split(",").length : 0;
    const isThree = rawC !== null || weightParts === 3;
    const weights = parseWeights(rawW, isThree ? 3 : 2);
    const parsedSeed = normalizeSeed(query.get("seed") ?? "");
    const seed = parsedSeed ?? DEFAULT_STUDIO_SEED;
    const wind = parseWind(query.get("wind"));
    const colliders = query.get("colliders") === "1";
    const panelHidden = query.get("panel") === "hidden";
    return {
      route: { mode: "blend", ids: [a, b, c], weights, seed, wind, colliders, panelHidden },
      params: { ...OPENING_PARAMS, seed },
      warning: warnings.length ? warnings.join(" · ") : null,
      hasExplicitSeed: parsedSeed !== null,
      hasExplicitAge: false,
    };
  }

  // Reject malformed /blend/* or /tree/* shapes outside valid single-tree routes
  if (segments[0] === "blend") {
    return defaultFallback(`Unknown route: /${segments.join("/")}`);
  }
  if (segments[0] === "tree") {
    if (segments.length < 2 || segments.length > 3) {
      return defaultFallback(`Unknown route: /${segments.join("/")}`);
    }
    if (!giftId && segments.length === 3 && !SLUG_TO_TAB.has(segments[2].toLowerCase())) {
      return defaultFallback(`Unknown route: /${segments.join("/")}`);
    }
  } else if (segments.length > 0 && segments.join("/") !== "studio") {
    return defaultFallback(`Unknown route: /${segments.join("/")}`);
  }

  // Single-tree mode: /studio, /, /tree/<preset-id>, /tree/<preset-id>/<panel>, or legacy query params
  const communityRaw = giftId ? null : query.get("tree") ?? query.get("community");
  const communityId = sanitizeId(communityRaw);
  if (communityRaw !== null && communityId === null) {
    warnings.push("Invalid tree link");
  }
  const look = giftId ? null : query.get("look");
  let lookSpecies: string | null = null;

  let presetId = DEFAULT_PRESET_ID;
  let tab: SingleTreeTab = "Trees";
  let fromLegacySpecies = false;

  if (!giftId && segments[0] === "tree") {
    if (isPresetId(segments[1])) {
      presetId = segments[1];
      if (look) lookSpecies = segments[1];
    } else {
      warnings.push(`Unknown tree preset: ${segments[1]}`);
    }
    if (segments[2]) {
      tab = SLUG_TO_TAB.get(segments[2].toLowerCase())!;
    }
  } else if (!giftId) {
    const queryPreset = query.get("preset");
    const querySpecies = query.get("species");
    if (queryPreset) {
      if (isPresetId(queryPreset)) {
        presetId = queryPreset;
        if (look) lookSpecies = queryPreset;
      } else {
        warnings.push(`Unknown tree preset: ${queryPreset}`);
      }
    } else if (querySpecies) {
      if (isPresetId(querySpecies)) {
        presetId = querySpecies;
        fromLegacySpecies = true;
        if (look) lookSpecies = querySpecies;
      } else {
        warnings.push(`Unknown tree preset: ${querySpecies}`);
      }
    }
  }

  const queryTab = query.get("tab");
  if (queryTab && tab === "Trees") {
    const mapped = SLUG_TO_TAB.get(queryTab.toLowerCase());
    if (mapped) tab = mapped;
  }

  const preset = presetById(presetId);
  const base = presetToParams(preset);
  const defaultSeed = fromLegacySpecies ? base.seed : DEFAULT_STUDIO_SEED;
  const parsedSeed = normalizeSeed(query.get("seed") ?? "");
  const parsedAge = normalizeAge(query.get("age") ?? "");
  const seed = parsedSeed ?? defaultSeed;
  const age = parsedAge ?? base.family.age;
  const view = parseView(query.get("view"));
  const wind = parseWind(query.get("wind"));
  const colliders = query.get("colliders") === "1";
  const panelHidden = query.get("panel") === "hidden";
  const overrides = extractOverrides(query);

  const route: TreeRoute = {
    mode: "tree",
    presetId,
    communityId,
    giftId,
    look,
    lookSpecies,
    tab,
    seed,
    age,
    view,
    wind,
    colliders,
    panelHidden,
    overrides,
  };

  let params: GrowerParams;
  try {
    params = paramsFromTreeRoute(route);
  } catch (error) {
    warnings.push(error instanceof Error ? error.message : String(error));
    route.overrides = {};
    params = { ...base, family: { ...base.family, age }, seed };
  }

  return {
    route,
    params,
    warning: warnings.length ? warnings.join(" · ") : null,
    hasExplicitSeed: parsedSeed !== null,
    hasExplicitAge: parsedAge !== null,
  };
}

export function encodeRoute(route: StudioRoute, baseline?: TreeBaseline): string {
  const query = new URLSearchParams();

  if (route.mode === "explore") {
    if (route.catalogue) return "/?" + route.catalogue + (route.mood ? "&mood=" + route.mood : "");
    if (route.key === null) return route.mood ? "/?mood=" + route.mood : "/";
    if (route.view) return `/find/${route.key}/${AROUND[route.view]}${route.keep.length ? "?keep=" + route.keep.join() : ""}`;
    if (route.seed !== null) query.set("seed", String(route.seed));
    if (route.age !== null) query.set("age", String(route.age));
    return `/find/${route.key}${query.size ? "?" + query : ""}`;
  }

  if (route.mode === "two-trees") {
    if (route.pair[0] !== DEFAULT_PAIR_IDS[0]) query.set("left", route.pair[0]);
    if (route.pair[1] !== DEFAULT_PAIR_IDS[1]) query.set("right", route.pair[1]);
    const qs = query.toString();
    return qs ? `/two-trees?${qs}` : "/two-trees";
  }

  if (route.mode === "blend") {
    const isThree = route.weights.length === 3;
    if (route.ids[0] !== DEFAULT_BLEND_IDS[0]) query.set("a", route.ids[0]);
    if (route.ids[1] !== DEFAULT_BLEND_IDS[1]) query.set("b", route.ids[1]);
    if (isThree) query.set("c", route.ids[2]);
    if (isThree || !isDefaultTwoWeights(route.weights)) {
      query.set("w", formatWeights(route.weights));
    }
    if (route.seed !== DEFAULT_STUDIO_SEED) query.set("seed", String(route.seed));
    const windStr = formatWind(route.wind);
    if (windStr) query.set("wind", windStr);
    if (route.colliders) query.set("colliders", "1");
    if (route.panelHidden) query.set("panel", "hidden");
    const qs = query.toString();
    return qs ? `/blend?${qs}` : "/blend";
  }

  // Single-tree mode
  const presetId = isPresetId(route.presetId) ? route.presetId : DEFAULT_PRESET_ID;
  const defaultAge = baseline?.age ?? defaultAgeForPreset(presetId);
  const defaultSeed = baseline?.seed ?? DEFAULT_STUDIO_SEED;

  let pathname: string;
  if (route.giftId) {
    pathname = `/tree/gift/${encodeURIComponent(route.giftId)}`;
    if (route.tab !== "Trees") query.set("tab", TAB_TO_SLUG[route.tab]);
  } else if (route.communityId) {
    pathname = "/";
    query.set("tree", route.communityId);
    if (route.tab !== "Trees") query.set("tab", TAB_TO_SLUG[route.tab]);
  } else if (route.look) {
    pathname = "/";
    query.set("look", route.look);
    if (route.lookSpecies) query.set("species", route.lookSpecies);
    if (route.tab !== "Trees") query.set("tab", TAB_TO_SLUG[route.tab]);
  } else {
    pathname = route.tab === "Trees" ? `/tree/${presetId}` : `/tree/${presetId}/${TAB_TO_SLUG[route.tab]}`;
  }

  if (route.age !== defaultAge) query.set("age", String(route.age));
  if (route.seed !== defaultSeed) {
    query.set("seed", String(route.seed));
  }
  if (route.view !== "whole") query.set("view", route.view);
  const windStr = formatWind(route.wind);
  if (windStr) query.set("wind", windStr);
  if (route.colliders) query.set("colliders", "1");
  if (route.panelHidden) query.set("panel", "hidden");

  for (const [path, value] of Object.entries(route.overrides)) {
    query.set(path, value);
  }

  const qs = query.toString();
  return qs ? `${pathname}?${qs}` : pathname;
}

export function routeFromStudioState(input: {
  params: GrowerParams;
  tab: StudioTab;
  view: View;
  wind: number;
  colliders: boolean;
  panelHidden: boolean;
  communityId: string | null;
  giftId: string | null;
  look: string | null;
  lookSpecies?: string | null;
  baselineFamily?: Family;
  explorerIds: string[];
  explorerWeights: number[];
  twoTreesPair: readonly [string, string] | null;
}): StudioRoute {
  if (input.twoTreesPair) {
    return {
      mode: "two-trees",
      pair: [input.twoTreesPair[0], input.twoTreesPair[1]],
    };
  }
  if (input.tab === "Blend") {
    const ids: [string, string, string] = [
      input.explorerIds[0] ?? DEFAULT_BLEND_IDS[0],
      input.explorerIds[1] ?? DEFAULT_BLEND_IDS[1],
      input.explorerIds[2] ?? DEFAULT_BLEND_IDS[2],
    ];
    return {
      mode: "blend",
      ids,
      weights: input.explorerWeights,
      seed: input.params.seed,
      wind: input.wind,
      colliders: input.colliders,
      panelHidden: input.panelHidden,
    };
  }
  const presetId = sourceTree(input.params)?.id ?? DEFAULT_PRESET_ID;
  return {
    mode: "tree",
    presetId,
    communityId: input.communityId,
    giftId: input.giftId,
    look: input.look,
    lookSpecies: input.look ? (input.lookSpecies ?? null) : null,
    tab: input.tab,
    seed: input.params.seed,
    age: input.params.family.age,
    view: input.view,
    wind: input.wind,
    colliders: input.colliders,
    panelHidden: input.panelHidden,
    overrides: diffTraitOverrides(input.params, presetId, input.baselineFamily),
  };
}

export function buildBreadcrumbs(input: {
  route: StudioRoute;
  treeName: string;
  /** The names of a blend's species, corner by corner, for those that are not presets. */
  blendNames?: readonly string[];
}): BreadcrumbSegment[] {
  const { route, treeName } = input;
  if (route.mode === "explore") return [];
  if (route.mode === "two-trees") {
    return [
      { id: "studio", label: "Studio", action: { kind: "studio" } },
      { id: "two-trees", label: "Two Trees", current: true },
    ];
  }
  if (route.mode === "blend") {
    const activeIds = route.ids.slice(0, route.weights.length);
    return [
      { id: "studio", label: "Studio", action: { kind: "studio" } },
      { id: "blend", label: "Blend" },
      {
        id: "blend-species",
        label: activeIds.map((id, i) => isPresetId(id) ? shortSpeciesName(id) : input.blendNames?.[i] ?? shortSpeciesName(id)).join(" · "),
        current: true,
        // A token opens its preset; a Library tree at a corner leaves the label plain.
        ...(activeIds.every(id => isPresetId(id)) && { speciesTokens: activeIds.map((id, i) => ({
          id: `${id}-${i}`,
          label: shortSpeciesName(id),
          presetId: id,
        })) }),
      },
    ];
  }
  if (route.tab === "Trees") {
    return [
      { id: "studio", label: "Studio", action: { kind: "studio" } },
      { id: "species", label: treeName, current: true, emphasize: true },
    ];
  }
  return [
    { id: "studio", label: "Studio", action: { kind: "studio" } },
    { id: "species", label: treeName, action: { kind: "trees-tab" }, emphasize: true },
    { id: "panel", label: route.tab, current: true },
  ];
}

export function documentTitleForRoute(route: StudioRoute, treeName: string): string {
  if (route.mode === "explore") return route.view === "like" ? "More like this · Telperion" : route.view ? "Side by side · Telperion"
    : route.key ? "A find · Telperion" : route.mood ? `${moodOf(route.mood)?.title} · Telperion` : "Telperion · Trees waiting to be found";
  if (route.mode === "two-trees") return "Two Trees · Telperion";
  if (route.mode === "blend") return "Mix trees · Telperion";
  if (route.tab === "Trees") return `${treeName} · Telperion Tree Studio`;
  return `${treeName} · ${route.tab} · Telperion`;
}

export interface HistoryLike {
  pushState(data: unknown, unused: string, url?: string | URL | null): void;
  replaceState(data: unknown, unused: string, url?: string | URL | null): void;
}

export function commitHistory(
  history: HistoryLike,
  currentUrl: string,
  targetUrl: string,
  mode: HistoryMode,
  state?: unknown,
): boolean {
  if (currentUrl === targetUrl) {
    if (state !== undefined) history.replaceState(state, "", targetUrl);
    return false;
  }
  if (mode === "push") history.pushState(state ?? null, "", targetUrl);
  else history.replaceState(state ?? null, "", targetUrl);
  return true;
}

export interface HistorySync {
  commit(targetUrl: string, mode: HistoryMode, state?: unknown): void;
  flush(): void;
  cancel(): void;
}

export function createHistorySync(
  history: HistoryLike,
  getCurrentUrl: () => string,
  debounceMs = 180,
): HistorySync {
  let timer: ReturnType<typeof setTimeout> | null = null;
  let pendingUrl: string | null = null;
  let pendingState: unknown;

  const cancel = () => {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    pendingUrl = null;
    pendingState = undefined;
  };

  const flush = () => {
    if (pendingUrl === null) return;
    const url = pendingUrl, state = pendingState;
    cancel();
    commitHistory(history, getCurrentUrl(), url, "replace", state);
  };

  const commit = (targetUrl: string, mode: HistoryMode, state?: unknown) => {
    if (mode === "push") {
      flush();
      commitHistory(history, getCurrentUrl(), targetUrl, "push", state);
      return;
    }
    if (debounceMs <= 0) {
      cancel();
      commitHistory(history, getCurrentUrl(), targetUrl, "replace", state);
      return;
    }
    pendingUrl = targetUrl;
    pendingState = state;
    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(() => {
      flush();
    }, debounceMs);
  };

  return { commit, flush, cancel };
}
