/* Every species the Explorer can stand on: the built-in presets and the
 * Library's trees, whose families arrive with their cards and are held to the
 * same checks as a tree opened by link. */

import { PRESETS, type Family } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { loadModule, openTree } from "@telperion/render/module";
import { validateFamily } from "../../library/schema";
import { newer, OVERLAP_MS, watch, type Card, type Summary } from "./library-live";

export interface Species { id: string; name: string; family: Family; library: boolean; picture?: string }

export const BUILTINS: readonly Species[] = PRESETS.map(tree =>
  ({ id: tree.id, name: tree.name, family: presetToParams(tree).family, library: false, picture: "/finds/t_" + tree.id + ".webp" }));

const BUILTIN_IDS = new Set(BUILTINS.map(s => s.id));

/** A Library card as a species, or nothing, and a warning, when this build
 *  refuses its family. The renderer's module has started. */
export function admit(card: Card): Species | null {
  try {
    const family = openTree(card.family_json);
    validateFamily(family);
    return { id: card.id, name: String(card.common_name), family, library: true, picture: card.thumb_key && "/api/thumbs/" + card.thumb_key };
  } catch (error) {
    console.warn(`Library tree ${card.id} could not be opened`, error);
    return null;
  }
}

/** One store of species. `follow` keeps it current while something shows it. */
export function librarySpace(get?: typeof fetch, page?: Parameters<typeof watch>[2]) {
  let species = BUILTINS;
  // Every Library card read, admitted or not, and the newest of them.
  let seen = new Set<string>();
  let latest = 0;
  let ready = false;
  let work = Promise.resolve();
  let followers = 0;
  let stop: (() => void) | undefined;
  const listeners = new Set<() => void>();
  const tell = () => { for (const listener of listeners) listener(); };

  /** Reads the cards since `from`. From zero it replaces what is held, so a
   *  tree removed from the Library leaves the store in the same step. */
  async function load(from: number, signal: AbortSignal) {
    const [cards] = await Promise.all([newer({ families: "1" }, from, signal, get), loadModule()]);
    if (signal.aborted) return;
    const whole = from <= 0;
    const known = whole ? new Set<string>() : seen;
    // A species still in the Library stays the same object, so its dot and any blend on it stand.
    const held = new Map(species.map(s => [s.id, s]));
    const fresh: Species[] = [];
    let newest = whole ? 0 : latest;
    for (const card of cards.reverse()) {
      newest = Math.max(newest, card.created_at ?? 0);
      if (known.has(card.id)) continue;
      known.add(card.id);
      // The Library's official rows are the built-ins under their own ids: counted, never added twice.
      if (BUILTIN_IDS.has(card.id)) continue;
      const one = whole && held.get(card.id) || admit(card);
      if (one) fresh.push(one);
    }
    seen = known;
    latest = newest;
    const next = whole ? fresh.length ? [...BUILTINS, ...fresh] : BUILTINS : fresh.length ? [...species, ...fresh] : species;
    if (next.length === species.length && next.every((s, i) => s === species[i])) return;
    species = next;
    tell();
  }

  /** Brings the store to a summary. What it holds is read again in full when
   *  it was not watching since its last read, when trees were removed, or when
   *  the newer cards alone do not add up to the Library's count. */
  async function reconcile(now: Summary, before: Summary | null, signal: AbortSignal) {
    const whole = before ? now.total < before.total : seen.size > 0;
    await load(whole ? 0 : latest - OVERLAP_MS, signal);
    if (!whole && !signal.aborted && seen.size !== now.total) await load(0, signal);
  }

  function start() {
    const task = new AbortController();
    // The first read is over, arrived or not: what is absent now is not loading.
    const arrived = () => {
      if (ready || task.signal.aborted) return;
      ready = true;
      tell();
    };
    const ask: typeof fetch = async (...request) => {
      try {
        const response = await (get ?? fetch)(...request);
        if (!response.ok) arrived();
        return response;
      } catch (error) {
        arrived();
        throw error;
      }
    };
    const quiet = watch((now, before) => {
      const done = reconcile(now, before, task.signal).finally(arrived);
      work = done.catch(() => { /* The Library is offline: the built-ins remain. */ });
      return done;
    }, ask, page);
    return () => { task.abort(); quiet(); };
  }

  return {
    snapshot: () => species,
    /** True once the Library has been read, or found unreachable, at least once. */
    ready: () => ready,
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
