import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PRESETS } from "telperion";
import { data, family, local } from "../../tests/fixtures/library-env";
import { merge, newer, newest, OVERLAP_MS, POLL_MS, watch, type Card, type Summary } from "./library-live";
import { admit, BUILTINS, librarySpace } from "./library-space";

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); });

const card = (id: string, created_at = 0): Card =>
  ({ id, common_name: id, scientific_name: "", tags: [], tier: "community", author: "a", created_at });

/** A page whose visibility a test turns, as a browser tab's does. */
function tab() {
  const listeners = new Set<() => void>();
  return {
    hidden: false,
    addEventListener: (_: string, listener: () => void) => { listeners.add(listener); },
    removeEventListener: (_: string, listener: () => void) => { listeners.delete(listener); },
    show(visible: boolean) { this.hidden = !visible; for (const listener of listeners) listener(); },
    listeners,
  };
}

/** The in-memory Library as the `fetch` a browser on its origin would make. */
function origin(options = { TELPERION_LOCAL_BATCH_PUBLISH: "1" }) {
  const library = local(options);
  const asked: string[] = [];
  const get = ((path: string, init?: RequestInit) => { asked.push(path); return library.call(path.slice(5), init); }) as typeof fetch;
  const publish = (name: string) => library.post({ ...data, common_name: name });
  return { ...library, asked, get, publish };
}

describe("merge", () => {
  it("prepends only what is new and hands back the held list when nothing is", () => {
    const held = [card("b"), card("a")];
    expect(merge(held, [card("b"), card("a")])).toBe(held);
    expect(merge(held, [])).toBe(held);
    const next = merge(held, [card("d"), card("c"), card("b"), card("d")]);
    expect(next.map(c => c.id)).toEqual(["d", "c", "b", "a"]);
    // The cards already shown are the same objects, so nothing drawn is redrawn.
    expect(next[2]).toBe(held[0]);
    expect(next[3]).toBe(held[1]);
    expect(newest([card("a", 5), card("b", 9), card("c")])).toBe(9);
    expect(newest([])).toBe(0);
  });
});

describe("watch", () => {
  it("asks about every 1.5 s, reports only a moved revision, and stops", async () => {
    const { get, asked, publish } = origin();
    const seen: [Summary, Summary | null][] = [];
    const stop = watch((now, before) => seen.push([now, before]), get, tab(), () => () => {});
    await vi.advanceTimersByTimeAsync(0);
    expect(seen).toEqual([[{ total: 0, latestCreatedAt: null, revision: "0:" }, null]]);
    await vi.advanceTimersByTimeAsync(POLL_MS * 4);
    expect(seen).toHaveLength(1);
    expect(asked).toEqual(Array(5).fill("/api/trees/summary"));
    await publish("Elm");
    await vi.advanceTimersByTimeAsync(POLL_MS);
    expect(seen).toHaveLength(2);
    expect(seen[1][0].total).toBe(1);
    expect(seen[1][1]).toEqual(seen[0][0]);
    stop();
    await publish("Ash");
    await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    expect(seen).toHaveLength(2);
    expect(asked).toHaveLength(6);
  });

  it("asks nothing while the page is hidden and catches up the moment it shows", async () => {
    const { get, asked, publish } = origin();
    const page = tab();
    const seen: Summary[] = [];
    page.hidden = true;
    const stop = watch(now => seen.push(now), get, page, () => () => {});
    await vi.advanceTimersByTimeAsync(POLL_MS * 5);
    expect(asked).toEqual([]);
    page.show(true);
    await vi.advanceTimersByTimeAsync(0);
    expect(seen.map(s => s.total)).toEqual([0]);
    page.show(false);
    await publish("Elm");
    await vi.advanceTimersByTimeAsync(POLL_MS * 5);
    expect(asked).toHaveLength(1);
    page.show(true);
    await vi.advanceTimersByTimeAsync(0);
    expect(seen.map(s => s.total)).toEqual([0, 1]);
    stop();
    expect(page.listeners.size).toBe(0);
  });

  it("checks at once when a publish is announced, and survives an offline Library", async () => {
    const { get, publish } = origin();
    let announce = () => {};
    const quiet = vi.fn();
    const seen: number[] = [];
    let down = true;
    const flaky = ((path: string, init?: RequestInit) => down ? Promise.reject(Error("offline")) : get(path, init)) as typeof fetch;
    const stop = watch(now => seen.push(now.total), flaky, tab(), listener => { announce = listener; return quiet; });
    await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    expect(seen).toEqual([]);
    down = false;
    await publish("Elm");
    announce();
    await vi.advanceTimersByTimeAsync(0);
    expect(seen).toEqual([1]);
    stop();
    expect(quiet).toHaveBeenCalledOnce();
  });
});

describe("live refresh against the Library", () => {
  it("fetches only the cards newer than those held, across pages, under the open filters", async () => {
    const { get, asked, publish } = origin();
    const clock = vi.spyOn(Date, "now");
    for (let i = 1; i <= 30; i++) { clock.mockReturnValue(i * 10_000); await publish(i % 2 ? "Oak " + i : "Elm " + i); }
    const signal = new AbortController().signal;
    let held = (await (await get("/api/trees?limit=24")).json()).cards as Card[];
    expect(held).toHaveLength(24);
    // Sixty more land while the Library is open: more than one page.
    for (let i = 31; i <= 90; i++) { clock.mockReturnValue(i * 10_000); await publish(i % 2 ? "Oak " + i : "Elm " + i); }
    asked.length = 0;
    const fresh = await newer({ q: "", tag: "", tier: "" }, newest(held) - OVERLAP_MS, signal, get);
    expect(asked).toHaveLength(2);
    expect(asked[0]).toContain("since=" + (300_000 - OVERLAP_MS));
    // The newest card held comes back inside the overlap and is dropped by the merge.
    expect(fresh).toHaveLength(61);
    const before = held;
    held = merge(held, fresh);
    expect(held.map(c => c.common_name).slice(0, 3)).toEqual(["Oak 89", "Elm 90", "Elm 88"].sort((a, b) => Number(b.slice(4)) - Number(a.slice(4))));
    expect(held).toHaveLength(84);
    expect(held.slice(60)).toEqual(before);
    expect(held[60]).toBe(before[0]);
    expect(new Set(held.map(c => c.id)).size).toBe(84);
    // A search open in the Library narrows what arrives.
    const elms = await newer({ q: "elm", tag: "", tier: "community" }, 0, signal, get);
    expect(elms).toHaveLength(45);
    expect(elms.every(c => c.common_name.startsWith("Elm"))).toBe(true);
    await expect(newer({}, 0, signal, (async () => new Response("", { status: 503 })) as typeof fetch)).rejects.toThrow("Library HTTP 503");
  });

  it("picks up a tree published late with an earlier creation time", async () => {
    const { get, publish, sql } = origin();
    const clock = vi.spyOn(Date, "now");
    clock.mockReturnValue(100_000); await publish("Slow portrait");
    sql.exec("UPDATE trees SET status='reserved'");
    clock.mockReturnValue(101_000); await publish("Quick one");
    const signal = new AbortController().signal;
    let held = merge([] as Card[], await newer({}, 0, signal, get));
    expect(held.map(c => c.common_name)).toEqual(["Quick one"]);
    sql.exec("UPDATE trees SET status='published'");
    held = merge(held, await newer({}, newest(held) - OVERLAP_MS, signal, get));
    expect(held.map(c => c.common_name)).toEqual(["Slow portrait", "Quick one"]);
  });
});

describe("the species store", () => {
  it("admits a Library family as this build reads it and leaves a refused one out", () => {
    const old = structuredClone(family) as unknown as { traits: { form: Record<string, unknown> } };
    delete old.traits.form.oppositeBranching;
    expect(admit({ ...card("legacy"), common_name: "Legacy oak", family_json: old }))
      .toEqual({ id: "legacy", name: "Legacy oak", family, library: true });
    expect(admit({ ...card("bad"), family_json: { ...family, age: -1 } })).toBeNull();
    expect(admit({ ...card("alien"), family_json: { ...family, unknownRow: 1 } })).toBeNull();
    expect(admit({ ...card("empty"), family_json: null })).toBeNull();
    expect(admit(card("none"))).toBeNull();
    expect(BUILTINS.map(s => s.id)).toEqual(PRESETS.map(p => p.id));
  });

  it.each([8, 50, 500])("follows %i species landing live, then an emptied Library", async count => {
    const { get, publish, call, sql } = origin();
    const store = librarySpace(get, tab());
    const changes = vi.fn();
    store.subscribe(changes);
    expect(store.snapshot()).toBe(BUILTINS);
    const stop = store.follow();
    const again = store.follow();
    await vi.advanceTimersByTimeAsync(0);
    await store.settled();
    expect(store.snapshot()).toBe(BUILTINS);
    const clock = vi.spyOn(Date, "now");
    const half = count / 2;
    for (let i = 0; i < half; i++) { clock.mockReturnValue(1000 + i * 40); await publish("First " + i); }
    // One the current build refuses must not reach the map.
    sql.prepare("UPDATE trees SET family_json=? WHERE common_name='First 0'").run(JSON.stringify({ ...family, age: -1 }));
    await vi.advanceTimersByTimeAsync(POLL_MS);
    await store.settled();
    expect(store.snapshot()).toHaveLength(BUILTINS.length + half - 1);
    const first = store.snapshot();
    for (let i = 0; i < half; i++) { clock.mockReturnValue(900_000 + i * 40); await publish("Second " + i); }
    await vi.advanceTimersByTimeAsync(POLL_MS);
    await store.settled();
    const all = store.snapshot();
    expect(all).toHaveLength(BUILTINS.length + count - 1);
    // Species already known keep their identity and order: their dots do not move.
    expect(all.slice(0, first.length)).toEqual(first);
    expect(all[3]).toBe(first[3]);
    expect(new Set(all.map(s => s.id)).size).toBe(all.length);
    expect(all.at(-1)).toMatchObject({ name: "Second " + (half - 1), library: true });
    const calls = changes.mock.calls.length;
    await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    expect(changes).toHaveBeenCalledTimes(calls);
    await call("admin/trees", { method: "DELETE" });
    await vi.advanceTimersByTimeAsync(POLL_MS);
    await store.settled();
    expect(store.snapshot()).toBe(BUILTINS);
    again();
    stop();
  });

  it("keeps the built-ins when the Library is offline", async () => {
    const store = librarySpace((async () => { throw Error("offline"); }) as unknown as typeof fetch, tab());
    const stop = store.follow();
    await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    await store.settled();
    expect(store.snapshot()).toBe(BUILTINS);
    stop();
  });
});
