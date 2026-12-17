/* Parameter search: ranks the catalogue's live rows against a few words, so a
 * caller finds a row from what it does instead of paging the whole table.
 * It reads only what the catalogue says of a row (path, group, meaning,
 * unit, dormancy); no species and no row is named here. */

import type { GrowerParams } from "@telperion/render/params";
import { toFamily } from "@telperion/render/family";
import { readRow, shownRows } from "@telperion/render/rows";
import { PARAMETERS, type Parameter } from "telperion/internal/parameters";
import type { Family } from "telperion";
import { changes, getParameters, groupCounts } from "./tools";

export const QUERY_MAX = 200;
export const TERMS_MAX = 12;
export const LIMIT_DEFAULT = 25;
export const LIMIT_MAX = 60;

interface Word { raw: string; stem: string }

/** Lower-case words of a path, a key or a sentence: `storageParenchyma` is `storage`, `parenchyma`. */
export function words(text: string): string[] {
  return text.replace(/([a-z0-9])([A-Z])/g, "$1 $2").toLowerCase().split(/[^a-z0-9]+/).filter(Boolean);
}

/** A word without its plural or participle ending: `buttresses` is `buttress`, `peeling` is `peel`. */
export function stem(word: string): string {
  const cut = (ending: string, put = "") => word.slice(0, -ending.length) + put;
  if (word.length > 4 && word.endsWith("ies")) return cut("ies", "y");
  if (word.endsWith("sses")) return cut("es");
  if (word.length > 4 && word.endsWith("ves")) return cut("ves", "f");
  if (word.length > 4 && word.endsWith("es")) return cut("es");
  if (word.length > 3 && word.endsWith("s") && !word.endsWith("ss")) return cut("s");
  if (word.length > 5 && word.endsWith("ing")) return cut("ing");
  if (word.length > 4 && word.endsWith("ed")) return cut("ed");
  return word;
}

const word = (raw: string): Word => ({ raw, stem: stem(raw) });
const prefixed = (a: string, b: string) => {
  const [short, long] = a.length <= b.length ? [a, b] : [b, a];
  return short.length >= 4 && long.startsWith(short);
};

/** How well two words agree: 1 the same word or stem, 0.6 one begins the other, 0 neither. */
function closeness(a: Word, b: Word): number {
  if (a.raw === b.raw || a.stem === b.stem) return 1;
  return prefixed(a.raw, b.raw) || prefixed(a.stem, b.stem) ? 0.6 : 0;
}

/* Growth-habit words a botanist uses that the catalogue words otherwise; a
 * query word beginning with the key also searches for the catalogue's words. */
export const ALIASES: Readonly<Record<string, readonly string[]>> = {
  weep: ["droop", "hang"],
  pendul: ["droop", "hang"],
  transluc: ["transmission"],
};
const ALIAS_GAIN = 0.8;

const WEIGHTS = { key: 8, path: 5, group: 4, meaning: 2, unit: 1, dormant: 1 };

/** Every word a row answers to, with the weight of the best place it stands. */
function vocabulary(p: Parameter): Map<string, { word: Word; weight: number }> {
  const segments = p.path.split("/").slice(1);
  const key = segments.pop() ?? "";
  const fields: [string, number][] = [[key + " " + p.label, WEIGHTS.key], [segments.join(" "), WEIGHTS.path],
    [p.group, WEIGHTS.group], [p.meaning, WEIGHTS.meaning], [p.unit, WEIGHTS.unit], [p.applies, WEIGHTS.dormant]];
  const seen = new Map<string, { word: Word; weight: number }>();
  for (const [text, weight] of fields) for (const raw of words(text))
    if ((seen.get(raw)?.weight ?? 0) < weight) seen.set(raw, { word: word(raw), weight });
  return seen;
}

/* A dormancy clause the row's values can settle: `a` zero, `a` off,
 * `a` or `b` zero, `a` and `b` both zero. Any other wording is left unjudged. */
const CLAUSE = /^`([^`]+)`(?: (and|or) `([^`]+)`)?(?: both)? (zero|off)$/;
const ALL = new Set(PARAMETERS.map(p => p.path));
const BY_KEY = new Map<string, string[]>();
for (const { path } of PARAMETERS) {
  const key = path.slice(path.lastIndexOf("/") + 1);
  BY_KEY.set(key, [...BY_KEY.get(key) ?? [], path]);
}

/** The row a dormancy clause names: a pointer, written with slashes or dots, the nearest row of that key above, or the only one. */
function named(from: string, key: string): string | null {
  if (key.startsWith("/")) return ALL.has(key) ? key : null;
  if (key.includes(".")) return named(from, "/" + key.replaceAll(".", "/"));
  for (let dir = from; dir; ) {
    dir = dir.slice(0, dir.lastIndexOf("/"));
    if (ALL.has(dir + "/" + key)) return dir + "/" + key;
  }
  const same = BY_KEY.get(key) ?? [];
  return same.length === 1 ? same[0] : null;
}

type Rule = { all: boolean; paths: string[] }[];

function rule(p: Parameter): Rule {
  const clauses: Rule = [];
  for (const clause of p.applies.split(", or ")) {
    const [, first, join, second] = CLAUSE.exec(clause.trim()) ?? [];
    if (!first) continue;
    const paths = [first, second].filter(Boolean).map(key => named(p.path, key));
    if (paths.every(path => path !== null)) clauses.push({ all: join === "and", paths: paths as string[] });
  }
  return clauses;
}

const INDEX = new Map(shownRows().map(p => [p.path, { vocabulary: vocabulary(p), rule: rule(p) }]));

/** Whether the catalogue's own condition shows the row dormant on this tree; false where it cannot be read from values. */
export function dormantNow(family: Family, path: string): boolean {
  const idle = (at: string) => { const value = readRow(family, at); return value === 0 || value === false; };
  return (INDEX.get(path)?.rule ?? []).some(({ all, paths }) => all ? paths.every(idle) : paths.some(idle));
}

/** The words of a query, refused past its limits. */
function terms(query: unknown): Word[] {
  if (query === undefined) return [];
  if (typeof query !== "string" || query.length > QUERY_MAX) throw Error(`bad-argument · query is text of at most ${QUERY_MAX} characters`);
  const found = words(query);
  if (found.length > TERMS_MAX) throw Error(`bad-argument · query has at most ${TERMS_MAX} words`);
  if (!found.length) throw Error("bad-argument · query has no letters or digits");
  return [...new Set(found)].map(word);
}

/** A term's best weight in a row, through the word itself or an alias of it. */
function weigh(term: Word, row: Map<string, { word: Word; weight: number }>): number {
  const senses: [Word, number][] = [[term, 1]];
  for (const [key, also] of Object.entries(ALIASES))
    if (term.raw.startsWith(key)) for (const raw of also) senses.push([word(raw), ALIAS_GAIN]);
  let best = 0;
  for (const [sense, gain] of senses) for (const { word: w, weight } of row.values())
    best = Math.max(best, gain * weight * closeness(sense, w));
  return best;
}

const ARGS = ["query", "group", "changed_only", "active_only", "limit"];
const GROUPS = [...new Set(shownRows().map(p => p.group))];

function flag(args: Record<string, unknown>, name: string): boolean {
  const value = args[name];
  if (value !== undefined && typeof value !== "boolean") throw Error(`bad-argument · ${name} is true or false`);
  return value === true;
}

/** The rows matching a search, best first, with how the matches spread over the groups. */
export function searchParameters(params: GrowerParams, args: Record<string, unknown>) {
  const unknown = Object.keys(args).find(name => !ARGS.includes(name));
  if (unknown !== undefined) throw Error("bad-argument · unknown field " + unknown.slice(0, 40) + "; use " + ARGS.join(", "));
  const asked = terms(args.query);
  const { limit = LIMIT_DEFAULT } = args;
  if (!Number.isInteger(limit) || (limit as number) < 1 || (limit as number) > LIMIT_MAX)
    throw Error(`bad-argument · limit is a whole number from 1 to ${LIMIT_MAX}`);
  const group = args.group === undefined ? null : typeof args.group === "string" ? args.group.trim().toLowerCase() : "";
  if (group !== null && !GROUPS.includes(group as Parameter["group"])) throw Error("bad-argument · group is one of " + GROUPS.join(", "));
  const [edited, awake] = [flag(args, "changed_only"), flag(args, "active_only")];
  const start = { ...params, family: params.preset, seed: params.preset.skeleton.seed };
  const changed = edited ? changes(start, params) : null;
  const family = awake ? toFamily(params) : null;

  // A word few rows answer to says more than one many do.
  const live = getParameters(params);
  const weights = live.map(row => asked.map(term => weigh(term, INDEX.get(row.path)!.vocabulary)));
  const rarity = asked.map((_, t) => Math.log(1 + live.length / (weights.filter(w => w[t] > 0).length || 1)));

  const hits = [];
  for (const [i, row] of live.entries()) {
    if (group !== null && row.group !== group) continue;
    if (changed && !(row.path in changed)) continue;
    if (family && dormantNow(family, row.path)) continue;
    const matched = weights[i].filter(Boolean).length;
    if (asked.length && !matched) continue;
    hits.push({ row, matched, score: Math.round(weights[i].reduce((sum, weight, t) => sum + weight * rarity[t], 0) * 10) / 10 });
  }
  // Rows answering to more of the words come first, then the higher score; the sort is stable, so equal rows keep the catalogue's order.
  hits.sort((a, b) => b.matched - a.matched || b.score - a.score);
  const rows = hits.slice(0, limit as number).map(({ row, score }) => ({ ...row, ...(asked.length > 0 && { score }) }));
  return { total_matches: hits.length, returned: rows.length, groups: groupCounts(hits.map(hit => hit.row)), rows };
}
