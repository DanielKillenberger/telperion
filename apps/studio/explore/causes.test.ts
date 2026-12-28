import { beforeAll, describe, expect, it } from "vitest";
import { wire } from "telperion/internal/wire";
import { WebStudioWorker } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { toFamily } from "@telperion/render/family";
import { keyOf } from "./address";
import { newTree } from "./causes";
import { findOf } from "./finds";
import { known, strangeness, structureOf, type Structure } from "./likeness";
import { MOODS } from "./moods";
import { candidate, ERA } from "./space";

beforeAll(loadModule);
const text = (n: number) => wire(toFamily(newTree(n)));
const some = Array.from({ length: 60 }, (_, n) => n);

describe("the explorer's new trees", () => {
  it("means one tree by one number, and another by the next", () => {
    expect(text(7)).toBe(text(7));
    expect(new Set(some.map(text)).size).toBe(some.length);
  });

  it("shows live colours, never black, under bark that sheds", () => {
    const shed = some.map(n => newTree(n).family.material).filter(material => material.barkShedding > 0);
    expect(shed.length).toBeGreaterThan(5);
    for (const bark of shed) {
      expect(bark.peelLateRed).toBeGreaterThan(bark.barkRed);
      expect(bark.peelRed).toBeGreaterThan(bark.peelEarlyRed);
      expect(bark.peelEarlyRed).toBeGreaterThan(bark.peelLateRed);
    }
  });

  it("draws together what a plant cannot have apart", () => {
    for (const { family } of some.map(newTree)) {
      const { wood, form } = family.traits;
      expect((wood.moeGpa - 3.6) / 13).toBeGreaterThan((wood.rhoDry - 230) / 720 * 0.8 - 0.05);
      expect(wood.pMax).toBeGreaterThan(wood.lmaC * wood.leafDarkRespRate);
      expect(family.canopy.oppositeLeaves).toBe(form.oppositeBranching > 0.15 ? 1 : 0);
      if (wood.storageParenchyma > 0) expect(family.age).toBeLessThanOrEqual(45);
      expect(family.element.axialSegments).toBeGreaterThan(2 * family.element.lobeCount);
    }
  });

  it("has trees for every mood", () => {
    for (const mood of MOODS) expect(some.filter(n => mood.rows(newTree(n).family)).length, mood.id).toBeGreaterThan(3);
  });

  it("opens an old address as the tree it always was, and a new one as another", async () => {
    const old = await findOf(`${(9).toString(36)}-${ERA}`), now = await findOf(keyOf(9));
    expect(wire(toFamily(old.params))).toBe(wire(toFamily(candidate(9))));
    expect(wire(toFamily(now.params))).toBe(text(9));
    expect([old.moved, now.moved]).toEqual([false, false]);
  });

  it("is packed as it was glimpsed, byte for byte what growing it again gives", () => {
    const worker = new WebStudioWorker(), other = new WebStudioWorker();
    expect(structureOf(JSON.parse(worker.glimpse(text(3))))?.map(aspect => aspect.length)).toEqual([3, 7, 10, 6, 13]);
    expect(Buffer.from(worker.build(text(3), false)).equals(Buffer.from(other.build(text(3), false)))).toBe(true);
    // Another tree than the one glimpsed is grown.
    worker.glimpse(text(3));
    expect(Buffer.from(worker.build(text(5), false)).equals(Buffer.from(other.build(text(5), false)))).toBe(true);
    worker.free();
    other.free();
  });
});

it("tells how far a tree is from the nearest known one, in seeds of one kind", () => {
  const tree = (size: number, forks: number, off = 0): Structure => [[size + off], [forks - off]];
  const kinds = [[0, 0.1, 0.2].map(off => tree(1, 5, off)), [0, 0.1, 0.2].map(off => tree(9, 2, off))];
  const all = known(kinds, [tree(4, 5)]);
  expect(strangeness(tree(1, 5), all)).toBe(0);
  expect(strangeness(tree(4, 5), all)).toBe(0);
  expect(strangeness(tree(1.1, 4.9, 0.1), all)).toBeLessThan(1.5);
  expect(strangeness(tree(5, 20), all)).toBeGreaterThan(3);
});
