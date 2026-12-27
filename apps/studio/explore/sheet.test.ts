import { beforeAll, describe, expect, it, vi } from "vitest";
import type { Stage } from "@telperion/render/rust-stage";
import { toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import { wire } from "telperion/internal/wire";
import { GrowthRefused } from "../growth-client";
import { DRAWN_KEYS, OPENING_KEYS } from "./address";
import { createSheets, hands } from "./sheet";
import { anywhere, SHEET, type Source } from "./sources";

vi.mock("./picture", () => ({
  square: () => {}, snap: async () => ({}), cut: async () => ({}), encoded: async () => { await encoding; return new Blob(["x"]); },
}));
let encoding: Promise<void> | null = null;
beforeAll(loadModule);

const stage = { setFigure() {}, submitStudio() {}, frame() {}, shown: async () => {} } as unknown as Stage;
let size = 0;
/** Every tree differs from the last, so the sheet takes what stands. */
const metrics = () => {
  const height = 4 + (size++ * 7) % 30, width = height * (0.3 + (size * 5 % 11) / 6);
  return { height_m: { value: height }, crown_width_m: { value: width }, crown_base_m: { value: height / 5 }, leaf_area_m2: { value: width * width } };
};
function setup(answer: (text: string) => Promise<Record<string, unknown>> = async () => metrics(), source: Source = anywhere(5), count = 2, prefetch = true) {
  const made = { workers: 0, ended: 0, asked: 0 };
  const sheets = createSheets(source, {
    stage: () => stage, canvas: () => ({}) as HTMLCanvasElement, hands: count, prefetch,
    worker: () => {
      made.workers++;
      let over = false, end!: (error: Error) => void;
      // A worker that is ended fails what was still asked of it, as the real one does.
      const ended = new Promise<never>((_, reject) => { end = reject; });
      ended.catch(() => {});
      return {
        glimpse: text => { made.asked++; return Promise.race([answer(text), ended]) as never; },
        build: async () => new ArrayBuffer(0),
        warm: () => {},
        dispose: () => { if (!over) made.ended++; over = true; end(Error("disposed")); },
      };
    },
  });
  return { sheets, made };
}
const full = (sheets: ReturnType<typeof setup>["sheets"], count = SHEET) =>
  vi.waitFor(() => expect(sheets.state().tiles).toHaveLength(count), { timeout: 20_000 });

describe("the sheet that never runs out", () => {
  it("opens on the hand-picked finds and grows a next one behind them", async () => {
    const { sheets, made } = setup();
    expect(sheets.state().tiles.map(tile => tile.key)).toEqual(OPENING_KEYS);
    sheets.resume();
    await vi.waitFor(() => { expect(made.ended).toBeGreaterThan(0); expect(made.ended).toBe(made.workers); }, { timeout: 20_000 });
    sheets.turn();
    expect(sheets.state().tiles).toHaveLength(SHEET);
    sheets.dispose();
  }, 30_000);

  it("grows only the requested phone sheet and releases the last worker", async () => {
    const { sheets, made } = setup(undefined, anywhere(5, true), 1, false);
    sheets.resume();
    await Promise.resolve();
    const seen = [...OPENING_KEYS];
    for (let i = 0; i < 2; i++) {
      sheets.turn();
      expect(sheets.state().tiles).toHaveLength(SHEET);
      seen.push(...sheets.state().tiles.map(tile => tile.key));
    }
    expect(seen.sort()).toEqual([...DRAWN_KEYS].sort());
    expect(made.workers).toBe(0);
    sheets.turn();
    await full(sheets);
    const requests = made.asked;
    expect(made.ended).toBe(made.workers);
    sheets.resume();
    await Promise.resolve();
    expect(made.asked).toBe(requests);
    sheets.turn();
    expect(sheets.state().tiles).toHaveLength(0);
    sheets.dispose();
  });

  it("ends a refused phone worker and takes the next candidate without retrying", async () => {
    const tried: string[] = [];
    let disposed = 0;
    const { sheets, made } = setup(async text => {
      tried.push(text);
      if (tried.length === 1) throw new GrowthRefused("the machine did not give the requested bytes");
      if (tried.length === 2) disposed = made.ended;
      return metrics();
    }, anywhere(1707934002), 1, false);
    sheets.turn();
    await full(sheets);
    expect(disposed).toBe(1);
    expect(new Set(tried).size).toBe(tried.length);
    expect(sheets.state().tiles.every(tile => !tile.note && tile.key !== "c_s8uyb6-c7ph")).toBe(true);
    sheets.dispose();
  });

  it("also replaces the worker when a successful glimpse fails selection", async () => {
    let seen = 0, ended = 0;
    const { sheets, made } = setup(async () => {
      if (++seen === 2) ended = made.ended;
      return metrics();
    }, { ...anywhere(5), fits: () => seen > 1 }, 1, false);
    sheets.turn();
    await full(sheets);
    expect(ended).toBe(1);
    sheets.dispose();
  });

  it("shows no tree twice in a visit, and gives back the pictures it leaves", async () => {
    const gone = vi.spyOn(URL, "revokeObjectURL");
    const { sheets } = setup();
    const seen: string[] = [];
    for (let i = 0; i < 6; i++) {
      sheets.turn();
      await full(sheets);
      seen.push(...sheets.state().tiles.map(tile => tile.key));
    }
    expect(new Set(seen).size).toBe(6 * SHEET);
    expect(gone).toHaveBeenCalledTimes(5 * SHEET);
    sheets.dispose();
    gone.mockRestore();
  }, 60_000);

  it("ends its workers the moment it is left, and goes on where it was", async () => {
    let answer = () => new Promise<Record<string, unknown>>(() => {});
    const { sheets, made } = setup(() => answer());
    sheets.turn();
    await vi.waitFor(() => expect(made.asked).toBe(2));
    sheets.pause();
    expect(made.ended).toBe(made.workers);
    answer = async () => metrics();
    sheets.resume();
    await full(sheets);
    sheets.dispose();
  }, 30_000);

  it("stops asking after one failure upon another, says so, and tries again when asked", async () => {
    let answer = async (): Promise<Record<string, unknown>> => metrics();
    const { sheets } = setup(() => answer());
    const submit = vi.spyOn(stage, "submitStudio").mockImplementation(() => { throw Error("no room"); });
    sheets.turn();
    await vi.waitFor(() => expect(sheets.state().stopped).toBe(true), { timeout: 20_000 });
    submit.mockRestore();
    const { number } = sheets.state();
    sheets.turn();
    expect(sheets.state()).toMatchObject({ number, stopped: false });
    await full(sheets);
    sheets.dispose();
  }, 30_000);

  it("lets a slow tree go on the sheet looked at, and stands it on a later one", async () => {
    let n = 0;
    const slow = () => new Promise<Record<string, unknown>>(resolve => setTimeout(() => resolve(metrics()), 2_600));
    const { sheets, made } = setup(async () => {
      if (n++ === 0) return slow();
      await new Promise(done => setTimeout(done, 250));
      return metrics();
    });
    sheets.turn();
    const { key } = anywhere(5).trees.next().value!;
    await full(sheets);
    expect(sheets.state().tiles.map(tile => tile.key)).not.toContain(key);
    await vi.waitFor(() => { expect(made.ended).toBe(made.workers); }, { timeout: 20_000 });
    sheets.turn();
    expect(sheets.state().tiles).toHaveLength(SHEET);
    expect(sheets.state().tiles.map(tile => tile.key)).toContain(key);
    expect(sheets.state().stopped).toBe(false);
    sheets.dispose();
  }, 30_000);

  it("stands a slow tree it let go even where it is bare, and where the sheet was left while it grew again", async () => {
    const { key, params } = anywhere(5).trees.next().value!, own = wire(toFamily(params));
    const bare = () => ({ ...metrics(), crown_fills: { value: 0.01 } });
    let tries = 0;
    const { sheets } = setup(async asked => {
      if (asked === own) {
        tries++;
        await new Promise(done => setTimeout(done, 2_600));
        return bare();
      }
      await new Promise(done => setTimeout(done, 400));
      return metrics();
    });
    sheets.turn();
    await vi.waitFor(() => expect(tries).toBe(2), { timeout: 20_000 });
    sheets.pause();
    sheets.resume();
    await vi.waitFor(() => expect(tries).toBe(3), { timeout: 20_000 });
    // Turned at once: it grows on for the sheet now looked at, and is not let go again.
    await full(sheets);
    sheets.turn();
    await vi.waitFor(() => expect(sheets.state().tiles.map(tile => tile.key)).toContain(key), { timeout: 20_000 });
    expect(tries).toBe(3);
    sheets.dispose();
  }, 40_000);

  it("keeps a place for a slow tree while the others fill two sheets, and lets it take its time", async () => {
    const { key, params } = anywhere(5).trees.next().value!, own = wire(toFamily(params));
    let tries = 0, done!: () => void;
    const { sheets, made } = setup(async asked => {
      if (asked !== own) { await new Promise(next => setTimeout(next, 250)); return metrics(); }
      if (++tries === 2) await new Promise<void>(end => { done = end; }); else await new Promise(end => setTimeout(end, 2_600));
      return metrics();
    });
    sheets.turn();
    await full(sheets);
    await vi.waitFor(() => expect(tries).toBe(2), { timeout: 20_000 });
    // Every other hand has filled what it may, and ended.
    await vi.waitFor(() => expect(made.workers - made.ended).toBe(1), { timeout: 20_000 });
    // Turned meanwhile, the sheet does not wait for it.
    sheets.turn();
    expect(sheets.state().tiles).toHaveLength(SHEET - 1);
    await full(sheets);
    await vi.waitFor(() => expect(made.workers - made.ended).toBe(1), { timeout: 20_000 });
    done();
    await vi.waitFor(() => expect(made.ended).toBe(made.workers), { timeout: 20_000 });
    sheets.turn();
    expect(sheets.state().tiles.map(tile => tile.key)).toContain(key);
    expect(sheets.state().tiles).toHaveLength(SHEET);
    expect(tries).toBe(2);
    sheets.dispose();
  }, 60_000);

  it("leaves a slow tree for the sheet looked at where one hand is all there is, and stands it later", async () => {
    const { key, params } = anywhere(5).trees.next().value!, own = wire(toFamily(params));
    let tries = 0;
    const { sheets, made } = setup(async asked => {
      if (asked !== own) return metrics();
      if (++tries === 2) return new Promise(() => {});
      await new Promise(end => setTimeout(end, tries === 1 ? 2_600 : 50));
      return metrics();
    }, anywhere(5), 1);
    sheets.turn();
    await vi.waitFor(() => expect(tries).toBe(2), { timeout: 20_000 });
    sheets.turn();
    await full(sheets);
    // Looked at for long enough, the sheet after it is grown whole, the slow tree with it.
    await vi.waitFor(() => { expect(tries).toBe(3); expect(made.ended).toBe(made.workers); }, { timeout: 20_000 });
    sheets.turn();
    expect(sheets.state().tiles.map(tile => tile.key)).toContain(key);
    sheets.dispose();
  }, 60_000);

  it("passes a refused point by without a word", async () => {
    let n = 0;
    const { sheets } = setup(async () => { if (n++ % 2) throw new GrowthRefused("root plate"); return metrics(); });
    sheets.turn();
    await full(sheets);
    expect(sheets.state().stopped).toBe(false);
    sheets.dispose();
  }, 30_000);
});

describe("a sheet that is turned away or cannot grow", () => {
  it("lets go of the trees still growing for the sheet that goes", async () => {
    const { sheets, made } = setup(() => new Promise(() => {}));
    sheets.turn();
    await vi.waitFor(() => expect(made.asked).toBe(2));
    const before = made.workers;
    sheets.turn();
    expect(made.ended).toBe(before);
    sheets.dispose();
  });

  it("drops a picture that was still being written when it paused, and fills to twelve all the same", async () => {
    const { sheets, made } = setup();
    sheets.turn();
    let write!: () => void;
    encoding = new Promise(done => { write = done; });
    await vi.waitFor(() => expect(made.asked).toBeGreaterThan(1));
    await new Promise(done => setTimeout(done, 30));
    sheets.pause();
    encoding = null;
    write();
    sheets.resume();
    await full(sheets);
    await new Promise(done => setTimeout(done, 50));
    expect(sheets.state().tiles).toHaveLength(SHEET);
    sheets.dispose();
  }, 30_000);

  it("stops where no worker starts, and where every point is refused", async () => {
    for (const fault of [() => { throw Error("no worker"); }, async () => { throw Error("crashed"); }, async () => { throw new GrowthRefused("no module"); }]) {
      const { sheets, made } = setup(fault as never);
      sheets.turn();
      await vi.waitFor(() => expect(sheets.state().stopped).toBe(true), { timeout: 20_000 });
      const asked = made.asked;
      await new Promise(done => setTimeout(done, 50));
      expect(made.asked).toBe(asked);
      sheets.dispose();
    }
  }, 30_000);
});

describe("a sheet of trees that each have their place", () => {
  const some = (count: number): Source => ({ ...anywhere(5), first: [], size: count, goesOn: false, bar: -Infinity,
    trees: Array.from({ length: count }, (_, i) => ({ ...anywhere(i).trees.next().value!, place: count - 1 - i, label: `tree ${i}` })).values() });

  it("stands each in its own, and says where one cannot grow or is no tree", async () => {
    let n = 0;
    const { sheets } = setup(async () => {
      if (n++ === 1) throw new GrowthRefused("too much");
      return n === 3 ? { height_m: { value: 1 }, crown_width_m: { value: 0.1 } } : metrics();
    }, some(4));
    sheets.resume();
    await full(sheets, 4);
    expect(sheets.state().tiles.map(tile => tile.place).sort()).toEqual([0, 1, 2, 3]);
    expect(sheets.state().tiles.flatMap(tile => tile.note ?? []).sort()).toEqual(["It cannot be grown like this.", "What grows here is no tree yet."]);
    expect(sheets.goesOn).toBe(false);
    sheets.dispose();
  }, 30_000);

  it("grows the ones it let go of when it was left", async () => {
    let answer = () => new Promise<Record<string, unknown>>(() => {});
    const { sheets, made } = setup(() => answer(), some(4));
    sheets.resume();
    await vi.waitFor(() => expect(made.asked).toBe(2));
    sheets.pause();
    await new Promise(done => setTimeout(done, 20));
    answer = async () => metrics();
    sheets.resume();
    await full(sheets, 4);
    expect(new Set(sheets.state().tiles.map(tile => tile.label)).size).toBe(4);
    sheets.dispose();
  }, 30_000);
});

it("asks no more of a small device than it has", () => {
  expect(hands(16, false)).toBe(6);
  expect(hands(8, false)).toBe(4);
  expect(hands(4, false)).toBe(2);
  expect(hands(8, true)).toBe(2);
  expect(hands(1, true)).toBe(1);
});
