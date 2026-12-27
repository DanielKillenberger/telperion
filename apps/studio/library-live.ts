/* What keeps an open Library current while species land: one small summary
 * read on a timer, a same-origin announcement when this browser publishes,
 * and a fetch of only the cards newer than the newest already held. */

export interface Card {
  id: string; common_name: string; scientific_name: string; tags: string[];
  tier: string; author: string; thumb_key?: string; created_at?: number; family_json?: unknown;
}
/** `total` counts the species, `finds` the trees claimed in the explorer. */
export interface Summary { total: number; finds?: number; latestCreatedAt: number | null; revision: string }

export const POLL_MS = 1500;
/** A card is dated in the write that publishes it, later than every card
 *  before it, so nothing newer can hide behind the newest card held. Each
 *  refresh still reads this far back as a margin, and `merge` drops what is
 *  already there. */
export const OVERLAP_MS = 5000;
const CHANNEL = "telperion.library";

/** Tells this origin's other tabs that a tree was just published. */
export function announce() {
  if (typeof BroadcastChannel === "undefined") return;
  const channel = new BroadcastChannel(CHANNEL);
  channel.postMessage("published");
  channel.close();
}

function heard(listener: () => void) {
  if (typeof BroadcastChannel === "undefined") return () => {};
  const channel = new BroadcastChannel(CHANNEL);
  channel.onmessage = listener;
  return () => channel.close();
}

/** The newest creation time among cards, zero for none. */
export const newest = (cards: Card[]) => cards.reduce((at, card) => Math.max(at, card.created_at ?? 0), 0);

const order = (a: Dated, b: Dated) => (b.created_at ?? 0) - (a.created_at ?? 0) || (a.id < b.id ? 1 : -1);
type Dated = { id: string; created_at?: number };

/** Adds the cards not yet held, in the Library's own order (newest first),
 *  and keeps the held ones as they are, so a list drawn from the result
 *  redraws nothing it showed. With `partial`, the held list stops at a page
 *  boundary: a card older than its last belongs to a later page and is left
 *  for it. */
export function merge<T extends Dated>(held: T[], fresh: T[], partial = false): T[] {
  const known = new Set(held.map(card => card.id));
  const floor = partial && held.length ? held[held.length - 1].created_at ?? 0 : -Infinity;
  const added = fresh.filter(card => (card.created_at ?? 0) >= floor && !known.has(card.id) && known.add(card.id));
  return added.length ? [...added, ...held].sort(order) : held;
}

/** A later page after the held cards, without any the list already holds. */
export function append<T extends Dated>(held: T[], page: T[]): T[] {
  const known = new Set(held.map(card => card.id));
  return held.concat(page.filter(card => !known.has(card.id)));
}

/** Every published card created at or after `since` that matches `query`, newest first. */
export async function newer(query: Record<string, string>, since: number, signal: AbortSignal, get: typeof fetch = fetch) {
  const cards: Card[] = [];
  let cursor = "";
  do {
    const search = new URLSearchParams({ ...query, since: String(Math.max(0, since)), limit: "48" });
    if (cursor) search.set("cursor", cursor);
    const response = await get("/api/trees?" + search, { signal });
    if (!response.ok) throw Error("Library HTTP " + response.status);
    const page = await response.json();
    if (!Array.isArray(page.cards)) throw Error("Library offline");
    cards.push(...page.cards);
    cursor = page.cursor || "";
  } while (cursor);
  return cards;
}

interface Page {
  hidden: boolean;
  addEventListener(type: "visibilitychange", listener: () => void): void;
  removeEventListener(type: "visibilitychange", listener: () => void): void;
}

/** Calls `again` every RETRY_MS while the page is visible, until stopped: how
 *  a page read that failed is asked for again when the Library itself has not
 *  changed, so no new revision would bring it back. A tick that finds the last
 *  attempt still `busy` leaves it to finish, however slow the answer. */
export const RETRY_MS = 2 * POLL_MS;
export function retry(again: () => void, busy: () => boolean, page: Pick<Page, "hidden"> = document) {
  const timer = setInterval(() => { if (!page.hidden && !busy()) again(); }, RETRY_MS);
  return () => clearInterval(timer);
}

/** Reads the summary every POLL_MS while the page is visible, at once when it
 *  becomes visible or a publish is announced, and calls `changed` each time
 *  the revision moves. A revision counts as seen only once `changed` has
 *  applied it: while it throws or rejects, every tick offers the same
 *  revision again. A hidden page asks nothing. Returns the stop. */
export function watch(changed: (now: Summary, before: Summary | null) => void | Promise<void>,
  get: typeof fetch = fetch, page: Page = document, listen = heard) {
  const task = new AbortController();
  let last: Summary | null = null;
  let timer: ReturnType<typeof setInterval> | undefined;
  let asking = false, again = false;
  async function check() {
    if (task.signal.aborted || page.hidden) return;
    if (asking) { again = true; return; }
    asking = true;
    try {
      const response = await get("/api/trees/summary", { signal: task.signal });
      const now = response.ok ? await response.json() as Summary : null;
      if (now && !task.signal.aborted && typeof now.revision === "string" && now.revision !== last?.revision) {
        await changed(now, last);
        last = now;
      }
    } catch { /* Offline, stopped or not yet applied: the next tick asks again. */ }
    asking = false;
    if (again) { again = false; void check(); }
  }
  function pace() {
    clearInterval(timer);
    if (page.hidden) return;
    timer = setInterval(check, POLL_MS);
    void check();
  }
  page.addEventListener("visibilitychange", pace);
  const quiet = listen(() => void check());
  pace();
  return () => {
    task.abort();
    clearInterval(timer);
    page.removeEventListener("visibilitychange", pace);
    quiet();
  };
}
