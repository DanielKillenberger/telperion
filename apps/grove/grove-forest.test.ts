import { expect, it, vi } from "vitest";
import { GroveForest, type GroveTree } from "./grove-forest";

const tree = (label: string, age: number): GroveTree => ({ family: `{${label}}`, age, label, placement: [age, 0, 0, 1] });
const trees = [tree("birch", 30), tree("oak", 90), tree("beech", 60)];

/** A pool whose trees and details arrive when the test says so. */
function pool() {
  const grown = new Map<number, (bytes: Uint8Array) => void>();
  const refined = new Map<number, PromiseWithResolvers<{ bytes: Uint8Array; age: number }>>();
  return {
    grown, refined, clear: vi.fn(), assign: vi.fn(), admits: vi.fn((_id: number) => true),
    growPacked: vi.fn((id: number, _family: string) => new Promise<Uint8Array>(resolve => grown.set(id, resolve))),
    refineHero: vi.fn((id: number) => {
      const detail = Promise.withResolvers<{ bytes: Uint8Array; age: number }>();
      refined.set(id, detail);
      return detail.promise;
    }),
  };
}

function renderer(wanted: number[] = []) {
  let index = 0;
  return {
    addPackedTree: vi.fn((..._: unknown[]) => index++), leafCount: vi.fn((id: number) => 100 + id),
    wantedHeroes: () => Uint32Array.from(wanted), submitHeroMeshBytes: vi.fn(),
  };
}

const settled = () => new Promise(setImmediate);

it("grows every tree at once, oldest dealt first, and places each once those before it stand", async () => {
  const [work, forest, placed] = [pool(), renderer(), vi.fn()];
  const start = Promise.withResolvers<typeof forest>();
  const all = new GroveForest(work, trees).plant(start.promise, placed);
  expect(work.assign).toHaveBeenCalledWith([1, 2, 0]);
  expect(work.growPacked.mock.calls).toEqual([[0, "{birch}"], [1, "{oak}"], [2, "{beech}"]]);
  // The first tree is grown before the renderer is there to take it.
  work.grown.get(0)!(Uint8Array.of(0));
  await settled();
  expect(forest.addPackedTree).not.toHaveBeenCalled();
  start.resolve(forest);
  await settled();
  expect(forest.addPackedTree.mock.calls).toEqual([[Uint8Array.of(0), "{birch}", 30, 0, 0, 1]]);
  // A tree's index sets its leaves apart, so none takes another's.
  work.grown.get(2)!(Uint8Array.of(2));
  await settled();
  expect(forest.addPackedTree).toHaveBeenCalledTimes(1);
  work.grown.get(1)!(Uint8Array.of(1));
  await all;
  expect(placed.mock.calls).toEqual([[trees[0], 100], [trees[1], 101], [trees[2], 102]]);
});

it("tells of a tree that could not be grown", async () => {
  const work = { ...pool(), growPacked: vi.fn((id: number) => id === 1 ? Promise.reject(new Error("no memory")) : Promise.resolve(Uint8Array.of(id))) };
  const placed = vi.fn();
  await expect(new GroveForest(work, trees).plant(Promise.resolve(renderer()), placed)).rejects.toThrow("no memory");
  expect(placed).toHaveBeenCalledTimes(1);
});

it("asks once for a near tree's detail and hands it over, and never again for one that failed", async () => {
  const [work, forest, failed] = [pool(), renderer([1]), vi.fn()];
  const grove = new GroveForest(work, trees);
  grove.refine(forest, failed);
  grove.refine(forest, failed);
  expect(work.refineHero.mock.calls).toEqual([[1]]);
  work.refined.get(1)!.resolve({ bytes: Uint8Array.of(9), age: 90 });
  await settled();
  expect(forest.submitHeroMeshBytes.mock.calls).toEqual([[1, Uint8Array.of(9)]]);
  grove.refine(forest, failed);
  work.refined.get(1)!.reject(new Error("no memory"));
  await settled();
  expect(failed).toHaveBeenCalledWith(new Error("no memory"));
  grove.refine(forest, failed);
  expect(work.refineHero).toHaveBeenCalledTimes(2);
});

it("asks for near trees' detail in their order, as the workers have room", () => {
  const [work, forest] = [pool(), renderer([2, 0, 1])];
  const grove = new GroveForest(work, trees);
  work.admits.mockImplementation(id => id !== 0);
  grove.refine(forest, vi.fn());
  // The one behind it would fit, but does not overtake it.
  expect(work.refineHero.mock.calls).toEqual([[2]]);
  work.admits.mockImplementation(() => true);
  grove.refine(forest, vi.fn());
  expect(work.refineHero.mock.calls).toEqual([[2], [0], [1]]);
});

it("places nothing and says nothing once another grove took its place", async () => {
  const [work, forest, placed, failed] = [pool(), renderer([0]), vi.fn(), vi.fn()];
  const grove = new GroveForest(work, trees);
  void grove.plant(Promise.resolve(forest), placed);
  work.grown.get(0)!(Uint8Array.of(0));
  await settled();
  grove.refine(forest, failed);
  grove.stop();
  work.grown.get(1)!(Uint8Array.of(1));
  work.refined.get(0)!.reject(new Error("Valley reset"));
  await settled();
  expect(placed).toHaveBeenCalledTimes(1);
  expect(failed).not.toHaveBeenCalled();
});
