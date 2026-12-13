/* The two tools the Worker answers itself, from the generated catalogue:
 * the AI finds real row paths before it patches, with no tab round trip. */

import { GROUPS, PARAMETERS, type Group } from "../../../src/browser/parameters.generated";
import { CATALOGUE } from "../../../src/browser/presets.generated";

// Rows a mature build reads, as Studio shows them. Age and seed move
// through telperion_set_view, never a patch.
const rows = PARAMETERS.filter(p => p.reach === "mature" && p.path !== "/age" && p.path !== "/skeleton/seed");
export const groups = GROUPS.map(g => g.id);

const bound = (value: number) => Number.isFinite(value) ? value : null;

export function searchTraits({ query, group, limit }: { query?: unknown; group?: unknown; limit?: unknown }) {
  if (query !== undefined && typeof query !== "string") throw Error("query must be a string");
  if (group !== undefined && !groups.includes(group as Group)) throw Error("group must be one of " + groups.join(", "));
  const count = limit === undefined ? 10 : Number(limit);
  if (!Number.isInteger(count) || count < 1 || count > 40) throw Error("limit must be a whole number from 1 to 40");
  const terms = (query ?? "").toLowerCase().split(/[^a-z0-9]+/).filter(t => t.length > 1);
  if (!terms.length && !group) throw Error("Give a query, a group, or both");
  const scored = rows.filter(p => !group || p.group === group).map(p => {
    const name = (p.path + " " + p.label).toLowerCase();
    const prose = (p.meaning + " " + p.unit).toLowerCase();
    const score = terms.reduce((sum, t) => sum + (name.includes(t) ? 3 : prose.includes(t) ? 1 : 0), 0);
    return { p, score };
  }).filter(({ score }) => score > 0 || !terms.length);
  scored.sort((a, b) => b.score - a.score || a.p.path.localeCompare(b.p.path));
  return {
    matches: scored.length,
    traits: scored.slice(0, count).map(({ p }) => ({
      path: p.path, label: p.label, group: p.group, kind: p.kind, unit: p.unit,
      low: bound(p.low), high: bound(p.high), ...(p.lowOpen && { lowExclusive: true }),
      ...(p.optional && { optional: true }), meaning: p.meaning,
      ...(p.applies && { dormantWhen: p.applies }),
      ...(p.path.startsWith("/traits/wood/") && { citationRequired: true }),
    })),
  };
}

export function listPresets() {
  return { presets: CATALOGUE.map(({ id, name, note }) => ({ slug: id, name, summary: note })) };
}
