import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { PRESETS } from "telperion";
import { loadModule } from "@telperion/render/module";
import { data, family, local } from "../../tests/fixtures/library-env";
import { append, merge, newer, newest, OVERLAP_MS, POLL_MS, retry, RETRY_MS, watch, type Card, type Summary } from "./library-live";
import { admit, BUILTINS, librarySpace } from "./library-space";

beforeAll(loadModule);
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

  it("keeps the Library's order and leaves a later page's cards to that page", () => {
    // Fifty cards inside the overlap, the first 24 held, then one more is published.
    const all = Array.from({ length: 50 }, (_, i) => card("c" + String(i).padStart(2, "0"), 1000 + i)).reverse();
    const held = all.slice(0, 24);
    const next = merge(held, [card("new", 2000), ...all], true);
    expect(next.map(c => c.id)).toEqual(["new", ...held.map(c => c.id)]);
    // "Load more" then brings the rest once, whatever the refresh already saw.
    const whole = append(merge(held, [card("new", 2000), ...all]), all.slice(24));
    expect(whole.map(c => c.id)).toEqual(["new", ...all.map(c => c.id)]);
    expect(new Set(whole.map(c => c.id)).size).toBe(whole.length);
    // A card dated between two held ones takes its place between them.
    expect(merge([card("z", 30), card("x", 10)], [card("y", 20)]).map(c => c.id)).toEqual(["z", "y", "x"]);
  });
});

describe("watch", () => {
  it("asks about every 1.5 s, reports only a moved revision, and stops", async () => {
    const { get, asked, publish } = origin();
    const seen: [Summary, Summary | null][] = [];
    const stop = watch((now, before) => seen.push([now, before]), get, tab(), () => () => {});
    await vi.advanceTimersByTimeAsync(0);
    expect(seen).toEqual([[{ total: 0, latestCreatedAt: null, finds: 0, revision: "0+0:" }, null]]);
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

  it("picks up a tree whose portrait took far longer than the overlap to store", async () => {
    const { get, publish } = origin();
    const clock = vi.spyOn(Date, "now");
    clock.mockReturnValue(101_000); await publish("Quick one");
    const signal = new AbortController().signal;
    let held = merge([] as Card[], await newer({}, 0, signal, get));
    expect(held.map(c => c.common_name)).toEqual(["Quick one"]);
    // Reserved before the quick one, published twenty seconds after it: dated at publication.
    clock.mockReturnValueOnce(100_000).mockReturnValue(121_000); await publish("Slow portrait");
    expect(121_000 - 101_000).toBeGreaterThan(OVERLAP_MS);
    held = merge(held, await newer({}, newest(held) - OVERLAP_MS, signal, get));
    expect(held.map(c => c.common_name)).toEqual(["Slow portrait", "Quick one"]);
    expect(newest(held)).toBe(121_000);
  });

  it("dates every publication after the last, whatever the publishing Worker's clock says", async () => {
    const { get, publish, sql } = origin();
    const clock = vi.spyOn(Date, "now");
    clock.mockReturnValue(200_000); await publish("Landed first");
    const signal = new AbortController().signal;
    const held = merge([] as Card[], await newer({}, 0, signal, get));
    // A write that read its clock seven seconds earlier and landed later.
    clock.mockReturnValue(193_000); await publish("Slow write");
    const rows = sql.prepare("SELECT common_name,created_at FROM trees ORDER BY created_at").all();
    expect(rows).toEqual([{ common_name: "Landed first", created_at: 200_000 }, { common_name: "Slow write", created_at: 200_001 }]);
    // Even with no margin at all, the reader that holds the first is handed the second.
    const fresh = await newer({}, newest(held) + 1, signal, get);
    expect(fresh.map(c => c.common_name)).toEqual(["Slow write"]);
  });

  it("asks again for a page that failed while the Library's revision stands still", async () => {
    const { get, publish } = origin();
    await publish("Elm");
    // The revision is seen and applied; then one page read fails and the Library says offline.
    const changes = vi.fn();
    const page = tab();
    const stopWatch = watch(changes, get, page, () => () => {});
    await vi.advanceTimersByTimeAsync(0);
    expect(changes).toHaveBeenCalledTimes(1);
    let down = true, busy = false;
    const read = vi.fn(async () => {
      if (down) throw Error("offline");
      // Back, but slower to answer than the retry's own pace.
      await new Promise(done => setTimeout(done, RETRY_MS * 1.5));
      return (await newer({}, 0, new AbortController().signal, get)).map(c => c.common_name);
    });
    let shown: string[] | null = null;
    let stopRetry = () => {};
    const attempt = () => {
      busy = true;
      return read().then(cards => { shown = cards; stopRetry(); }, () => {}).finally(() => { busy = false; });
    };
    stopRetry = retry(() => void attempt(), () => busy, page);
    // The summary never moves, so the watcher has nothing more to say.
    await vi.advanceTimersByTimeAsync(RETRY_MS * 2);
    expect(changes).toHaveBeenCalledTimes(1);
    expect(read).toHaveBeenCalledTimes(2);
    expect(shown).toBeNull();
    // A hidden page asks nothing; shown again and reachable again, the page arrives and the asking stops.
    page.show(false);
    await vi.advanceTimersByTimeAsync(RETRY_MS * 2);
    expect(read).toHaveBeenCalledTimes(2);
    page.show(true);
    down = false;
    await vi.advanceTimersByTimeAsync(RETRY_MS);
    expect(read).toHaveBeenCalledTimes(3);
    // The next tick finds that read still under way and leaves it alone; it then arrives.
    await vi.advanceTimersByTimeAsync(RETRY_MS);
    expect(read).toHaveBeenCalledTimes(3);
    expect(shown).toBeNull();
    await vi.advanceTimersByTimeAsync(RETRY_MS);
    expect(shown).toEqual(["Elm"]);
    await vi.advanceTimersByTimeAsync(RETRY_MS * 3);
    expect(read).toHaveBeenCalledTimes(3);
    expect(changes).toHaveBeenCalledTimes(1);
    stopWatch();
  });

  it("offers a revision again until its change has been applied", async () => {
    const { get, publish } = origin();
    await publish("Elm");
    let busy = true;
    const applied: number[] = [];
    const stop = watch(async now => {
      if (busy) throw Error("A page is being read");
      applied.push(now.total);
    }, get, tab(), () => () => {});
    await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    expect(applied).toEqual([]);
    busy = false;
    await vi.advanceTimersByTimeAsync(POLL_MS);
    expect(applied).toEqual([1]);
    await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    expect(applied).toEqual([1]);
    stop();
  });
});

describe("the species store", () => {
  it("keeps both variation traits dormant on saved trees that predate them", () => {
    const old = structuredClone(family);
    Reflect.deleteProperty(old.material, "leafFormVariation");
    Reflect.deleteProperty(old.material, "leafChromaVariation");
    expect(admit({ ...card("legacy"), family_json: old })?.family.material)
      .toEqual({ ...family.material, leafFormVariation: 0, leafChromaVariation: 0 });
  });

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
    expect(BUILTINS).toHaveLength(11);
    expect(BUILTINS.map(s => s.id)).not.toContain("ordinary");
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

  it("forgets species removed while nothing followed it, and keeps the ones that stayed", async () => {
    const { get, publish, call, sql } = origin();
    const store = librarySpace(get, tab());
    const clock = vi.spyOn(Date, "now");
    clock.mockReturnValue(1000); await publish("Stays");
    clock.mockReturnValue(2000); await publish("Goes");
    expect(store.ready()).toBe(false);
    let stop = store.follow();
    await vi.advanceTimersByTimeAsync(0);
    await store.settled();
    expect(store.ready()).toBe(true);
    const stays = store.snapshot().find(s => s.name === "Stays");
    expect(store.snapshot()).toHaveLength(BUILTINS.length + 2);
    stop();
    // One removed and one published while the Blend tab was closed: the count alone would not show it.
    sql.exec("DELETE FROM trees WHERE common_name='Goes'");
    clock.mockReturnValue(3000); await publish("Arrives");
    stop = store.follow();
    await vi.advanceTimersByTimeAsync(0);
    await store.settled();
    expect(store.snapshot().filter(s => s.library).map(s => s.name)).toEqual(["Stays", "Arrives"]);
    expect(store.snapshot().find(s => s.name === "Stays")).toBe(stays);
    stop();
    await call("admin/trees", { method: "DELETE" });
    stop = store.follow();
    await vi.advanceTimersByTimeAsync(0);
    await store.settled();
    expect(store.snapshot()).toBe(BUILTINS);
    stop();
  });

  it("holds each built-in once when the Library carries the official rows too", async () => {
    const { get, publish, sql } = origin();
    const clock = vi.spyOn(Date, "now");
    for (const [i, preset] of PRESETS.entries()) {
      clock.mockReturnValue(1000 + i);
      await publish(preset.name);
      sql.prepare("UPDATE trees SET id=?,tier='official' WHERE common_name=?").run(preset.id, preset.name);
    }
    clock.mockReturnValue(5000); await publish("Community elm");
    const store = librarySpace(get, tab());
    let stop = store.follow();
    await vi.advanceTimersByTimeAsync(0);
    await store.settled();
    const first = store.snapshot();
    expect(first.map(s => s.id).slice(0, -1)).toEqual(PRESETS.map(p => p.id));
    expect(first.at(-1)).toMatchObject({ name: "Community elm", library: true });
    expect(first.slice(0, -1)).toEqual([...BUILTINS]);
    // Read again in full after a restart: still one of each.
    stop();
    stop = store.follow();
    await vi.advanceTimersByTimeAsync(0);
    await store.settled();
    expect(store.snapshot()).toBe(first);
    const asked = vi.fn();
    store.subscribe(asked);
    await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    expect(asked).not.toHaveBeenCalled();
    stop();
  });

  it("keeps the built-ins when the Library is offline", async () => {
    const store = librarySpace((async () => { throw Error("offline"); }) as unknown as typeof fetch, tab());
    const stop = store.follow();
    await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    await store.settled();
    expect(store.snapshot()).toBe(BUILTINS);
    // Unreachable is an answer too: a tree asked for is then missing, not loading.
    expect(store.ready()).toBe(true);
    stop();
  });
});
