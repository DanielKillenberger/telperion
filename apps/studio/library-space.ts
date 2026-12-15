/* Every species the Explorer can stand on: the built-in presets and the
 * Library's trees, whose families arrive with their cards and are held to the
 * same checks as a tree opened by link. */

import { PRESETS, type Family } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { validateFamily } from "../../library/schema";
import { newer, OVERLAP_MS, watch, type Card, type Summary } from "./library-live";
import { hydrate } from "./trees";

export interface Species { id: string; name: string; family: Family; library: boolean }

export const BUILTINS: readonly Species[] = PRESETS.map(tree =>
  ({ id: tree.id, name: tree.name, family: presetToParams(tree).family, library: false }));

/** A Library card as a species, or nothing when this build would refuse its family. */
export function admit(card: Card): Species | null {
  try {
    const family = hydrate(structuredClone(card.family_json) as Family);
    validateFamily(family);
    return { id: card.id, name: String(card.common_name), family, library: true };
  } catch { return null; }
}

/** One store of species. `follow` keeps it current while something shows it. */
export function librarySpace(get?: typeof fetch, page?: Parameters<typeof watch>[2]) {
  let species = BUILTINS;
  let seen = new Set(species.map(s => s.id));
  let latest = 0;
  let work = Promise.resolve();
  let followers = 0;
  let stop: (() => void) | undefined;
  const listeners = new Set<() => void>();

  async function load(signal: AbortSignal) {
    const cards = await newer({ families: "1" }, latest - OVERLAP_MS, signal, get);
    const fresh: Species[] = [];
    for (const card of cards.reverse()) {
      latest = Math.max(latest, card.created_at ?? 0);
      if (seen.has(card.id)) continue;
      seen.add(card.id);
      const one = admit(card);
      if (one) fresh.push(one);
    }
    if (!fresh.length || signal.aborted) return;
    species = [...species, ...fresh];
    for (const listener of listeners) listener();
  }

  function start() {
    const task = new AbortController();
    const quiet = watch((now: Summary, before: Summary | null) => {
      work = work.then(() => {
        if (before && now.total < before.total) {
          // Trees were removed: forget the Library's and read it again.
          species = BUILTINS;
          seen = new Set(species.map(s => s.id));
          latest = 0;
          for (const listener of listeners) listener();
        }
        return load(task.signal);
      }).catch(() => { /* The Library is offline: the built-ins remain. */ });
    }, get, page);
    return () => { task.abort(); quiet(); };
  }

  return {
    snapshot: () => species,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    /** Watches the Library until the returned stop; nested calls share one watch. */
    follow() {
      if (!followers++) stop = start();
      return () => { if (!--followers) stop?.(); };
    },
    /** Resolves once every refresh asked for so far has landed. */
    settled: () => work,
  };
}

export const library = librarySpace();
