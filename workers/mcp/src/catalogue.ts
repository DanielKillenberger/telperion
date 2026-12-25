/* The official presets, listed the same way by the Worker (no session needed)
 * and by the Studio tab, which adds community trees. The Ordinary baseline
 * is not a species and is not listed (remove-ordinary-from-ui). Also a
 * parameter's row as the tree check's rules read it. */

import { PARAMETERS } from "../../../src/browser/parameters.generated";
import { PRESETS } from "../../../src/browser/presets";
import type { Row } from "./rules";

export function listPresets({ query }: { query?: unknown } = {}) {
  if (query !== undefined && typeof query !== "string") throw Error("bad-argument · query must be text");
  const terms = (query ?? "").toLowerCase().split(/\s+/).filter(Boolean);
  const presets = PRESETS.filter(({ id, name }) => terms.every(t => (id + " " + name).toLowerCase().includes(t)))
    .map(({ id, name, note }) => ({ id, name, summary: note, tier: "official" }));
  return { presets };
}

const ROWS = new Map(PARAMETERS.filter(p => p.reach === "mature").map(p => [p.path, p]));

/** Every row a grown tree reads. */
export const PATHS: readonly string[] = [...ROWS.keys()];

/** A catalogue row as the rules read it; none for a switch, which has no bounds to try. */
export function row(path: string): Row | null {
  const p = ROWS.get(path);
  return p && p.kind !== "switch" ? { bounds: [p.low, Number.isFinite(p.high) ? p.high : null], count: p.kind === "count",
    drawn: !!p.drawn, dormant: p.applies || null } : null;
}
