/* ------------------------------------------------------------------ *
 * WHAT A GIFT'S WORDS MAY MOVE
 *
 * A gift tree starts from a shipped preset and moves a short list of the
 * catalogue's own rows: colours, crown form, leaf shape, bloom and the
 * supernatural writhe. Each row keeps the catalogue's bounds and admit
 * rule (`packages/render/rows.ts`), and a design window inside them so a
 * worded wish never grows a tree the valley cannot draw. The wood's
 * physiology rows are left alone: they move only with a cited source.
 * ------------------------------------------------------------------ */

import { PARAMETERS, type Family, type Parameter } from "../src/browser/parameters.generated";
import { CATALOGUE } from "../src/browser/presets.generated";
import { Refusal, validateFamily } from "./schema";

/** A row a design may set, with the window it may set it in. */
export interface DesignRow { parameter: Parameter; window: [number, number] }

const WINDOWS: [string, number, number][] = [
  ["/material/barkRed", 0, 1], ["/material/barkGreen", 0, 1], ["/material/barkBlue", 0, 1],
  ["/material/leafFrontRed", 0, 1], ["/material/leafFrontGreen", 0, 1], ["/material/leafFrontBlue", 0, 1],
  ["/material/leafBackRed", 0, 1], ["/material/leafBackGreen", 0, 1], ["/material/leafBackBlue", 0, 1],
  ["/material/bloomFrontRed", 0, 1], ["/material/bloomFrontGreen", 0, 1], ["/material/bloomFrontBlue", 0, 1],
  ["/bloom/flowering", 0, 1],
  ["/traits/form/apicalControl", 0.1, 0.95], ["/traits/form/insertionRad", 0.3, 1.3],
  ["/traits/form/lateralAngleTarget", -0.3, 1.5], ["/traits/form/tropism", 0.2, 1.6],
  ["/traits/form/twigDroopLo", -0.2, 1.6], ["/traits/form/twigDroopHi", 0, 4.6],
  ["/traits/form/wanderRadPerM", 0.05, 1.4], ["/traits/form/crownClearFrac", 0, 0.6],
  ["/traits/form/boughUpturn", -0.5, 1.4], ["/canopy/size", 0.6, 2.5],
  ["/element/lobeCount", 0, 8], ["/element/lobeDepth", 0, 1],
  ["/skeleton/bias/supernatural/enabled", 0, 1],
  ["/skeleton/bias/supernatural/writheAmplitude", 0, 0.165],
  ["/skeleton/bias/supernatural/spiralRate", 0, 3.9],
];

const byPath = new Map(PARAMETERS.map(p => [p.path, p]));
export const DESIGN_ROWS: DesignRow[] = WINDOWS.map(([path, low, high]) => {
  const parameter = byPath.get(path);
  if (!parameter) throw Error("Gift design row left the catalogue: " + path);
  return { parameter, window: [Math.max(low, parameter.low), Math.min(high, parameter.high)] };
});
const designRows = new Map(DESIGN_ROWS.map(row => [row.parameter.path, row]));

/** The species a gift may start from: every shipped preset but the baseline. */
export const SPECIES = CATALOGUE.filter(entry => entry.id !== "ordinary")
  .map(({ id, name, note }) => ({ id, name, note }));
export const DEFAULT_SPECIES = "european-beech";
/** Ages a gift may grow to: old enough to read as a tree, young enough to
 *  grow live on a phone and in the valley beside its neighbours. */
export const AGE_RANGE: [number, number] = [12, 60];

type Node = Record<string, unknown>;

/** The value at a row's pointer. */
export function readRow(family: Family, path: string): number | boolean | undefined {
  let at: unknown = family;
  for (const key of path.split("/").slice(1)) at = (at as Node | undefined)?.[key];
  return typeof at === "number" || typeof at === "boolean" ? at : undefined;
}

function writeRow(family: Family, path: string, value: number | boolean) {
  const keys = path.split("/").slice(1);
  const last = keys.pop()!;
  let at = family as unknown as Node;
  for (const key of keys) at = (at[key] ??= {}) as Node;
  at[last] = value;
}

/** The design window of a row the designer may move, or undefined. */
export function designWindow(path: string): [number, number] | undefined {
  return designRows.get(path)?.window;
}

/** A raw value as the row admits it, or null where it refuses it: a switch
 *  takes a boolean or 0/1, a count rounds, and a number outside the row's
 *  design window, or of the wrong type, is dropped, never moved inside. */
export function admitDesign(path: string, raw: unknown): number | boolean | null {
  const row = designRows.get(path);
  if (!row) return null;
  const p = row.parameter;
  if (p.kind === "switch") return raw === true || raw === 1 ? true : raw === false || raw === 0 ? false : null;
  if (typeof raw !== "number" || !Number.isFinite(raw)) return null;
  const whole = p.kind === "count" ? Math.round(raw) : raw;
  if (p.lowOpen && whole <= p.low) return null;
  return whole < row.window[0] || whole > row.window[1] ? null : whole;
}

/** What a design asks for, as parsed from words or a model's reply. */
export interface Design {
  species?: string;
  age?: number;
  rows?: { path: string; value: unknown }[];
  newSpecimen?: boolean;
}

/** The species id a design names, or null where it names none we ship. */
export function speciesId(raw: unknown): string | null {
  if (typeof raw !== "string") return null;
  const key = raw.trim().toLowerCase();
  const found = SPECIES.find(s => s.id === key || s.name.toLowerCase() === key || s.note.toLowerCase() === key);
  return found?.id ?? null;
}

/** The tree a design grows: the named species' preset, or the current tree
 *  when it names the same one, with every admissible row applied and every
 *  other one dropped. The result passes the Library's family validation. */
export function applyDesign(design: Design, current: { family: Family | null; species: string; seed: number }) {
  const species = speciesId(design.species) ?? current.species;
  const fresh = !current.family || species !== current.species;
  const family = fresh ? structuredClone(CATALOGUE.find(e => e.id === species)!.family) : structuredClone(current.family!);
  let applied = 0;
  for (const { path, value } of design.rows ?? []) {
    const admitted = typeof path === "string" ? admitDesign(path, value) : null;
    if (admitted === null) continue;
    writeRow(family, path, admitted);
    applied++;
  }
  // An age outside the range is refused like any row: the tree keeps its own.
  const asked = design.age;
  const age = typeof asked === "number" && asked >= AGE_RANGE[0] && asked <= AGE_RANGE[1] ? asked : family.age;
  family.age = Math.round(Math.min(AGE_RANGE[1], Math.max(AGE_RANGE[0], age)));
  family.skeleton.seed = design.newSpecimen ? nextSeed(current.seed) : current.seed;
  try { validateFamily(family); }
  catch (error) { throw new Refusal("Designed tree failed validation: " + (error as Error).message, 500); }
  return { family, species, applied };
}

/** Another specimen of the same species: a deterministic step of the seed. */
export function nextSeed(seed: number) {
  return (Math.imul(seed ^ 0x9e3779b9, 0x85ebca6b) >>> 0) || 1;
}

/** The current values of every design row, for a model's context. */
export function designState(family: Family | null) {
  return DESIGN_ROWS.map(({ parameter: p, window }) => ({
    path: p.path, value: family ? readRow(family, p.path) ?? null : null, window, kind: p.kind,
    meaning: p.meaning.split(/(?<=\.)\s/)[0],
  }));
}
