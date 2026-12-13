/* The official presets, listed the same way by the Worker (no session needed)
 * and by the Studio tab, which adds community trees. */

import { CATALOGUE } from "../../../src/browser/presets.generated";

export function listPresets({ query }: { query?: unknown } = {}) {
  if (query !== undefined && typeof query !== "string") throw Error("bad-argument · query must be text");
  const terms = (query ?? "").toLowerCase().split(/\s+/).filter(Boolean);
  const presets = CATALOGUE.filter(({ id, name }) => terms.every(t => (id + " " + name).toLowerCase().includes(t)))
    .map(({ id, name, note }) => ({ id, name, summary: note, tier: "official" }));
  return { presets };
}
