// Gifts can change every catalogue row except wood physiology, which requires citations.
import { admit } from "../packages/render/rows";
import { PARAMETERS, type Family, type Parameter } from "../src/browser/parameters.generated";
import { CATALOGUE } from "../src/browser/presets.generated";
import { Refusal, validateFamily } from "./schema";

/** A row a design may set, with the window it may set it in. */
export interface DesignRow { parameter: Parameter; window: [number, number] }

export const DESIGN_ROWS: DesignRow[] = PARAMETERS
  .filter(p => !p.path.startsWith("/traits/wood/"))
  .map(parameter => ({ parameter, window: [parameter.low, parameter.high] }));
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

function writeRow(family: Family, path: string, value: number | boolean | null) {
  const keys = path.split("/").slice(1);
  const last = keys.pop()!;
  let at = family as unknown as Node;
  for (const key of keys) at = (at[key] ??= {}) as Node;
  if (value === null) delete at[last];
  else at[last] = value;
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
  // Studio changes the two brief fields only through set_tree_basics.
  if (!row || path === "/age" || path === "/skeleton/seed") return null;
  const p = row.parameter;
  if (p.kind === "switch") return raw === true || raw === 1 ? true : raw === false || raw === 0 ? false : null;
  if (typeof raw !== "number" || !Number.isFinite(raw)) return null;
  const whole = p.kind === "count" ? Math.round(raw) : raw;
  if (p.kind === "count" && !Number.isSafeInteger(whole)) return null;
  return admit(p, whole) === whole ? whole : null;
}

/** What a design asks for, as parsed from words or a model's reply. */
export interface Design {
  species?: string;
  age?: number;
  seed?: number;
  /** A full diff against the preset, including resets of previous edits. */
  fromPreset?: boolean;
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
  const fresh = design.fromPreset || !current.family || species !== current.species;
  const family = fresh ? structuredClone(CATALOGUE.find(e => e.id === species)!.family) : structuredClone(current.family!);
  let applied = 0;
  for (const { path, value } of design.rows ?? []) {
    const admitted = typeof path === "string" ? admitDesign(path, value) : null;
    if (admitted === null && !(value === null && designRows.get(path)?.parameter.optional)) continue;
    writeRow(family, path, admitted);
    applied++;
  }
  // An age outside the range is refused like any row: the tree keeps its own.
  const asked = design.age;
  const age = typeof asked === "number" && asked >= AGE_RANGE[0] && asked <= AGE_RANGE[1] ? asked : family.age;
  family.age = Math.round(Math.min(AGE_RANGE[1], Math.max(AGE_RANGE[0], age)));
  if (design.seed !== undefined && (!Number.isInteger(design.seed) || design.seed < 0 || design.seed > 0xffffffff))
    throw new Refusal("Invalid seed");
  family.skeleton.seed = design.seed ?? (design.newSpecimen ? nextSeed(current.seed) : current.seed);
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
  return DESIGN_ROWS.map(({ parameter: p }) => ({
    path: p.path, value: family ? readRow(family, p.path) ?? null : null,
  }));
}
