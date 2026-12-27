import { beforeAll, describe, expect, it } from "vitest";
import { PARAMETERS } from "telperion/internal/parameters";
import { wire } from "telperion/internal/wire";
import { WebStudioWorker } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { toFamily } from "@telperion/render/family";
import { presetById } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { isFindKey, keyOf, numberOf } from "./address";
import { candidate, ERA, KIN, leafOf, partOf, PARTS } from "./space";

beforeAll(loadModule);
const text = (n: number) => wire(toFamily(candidate(n)));

describe("the explorer's candidates", () => {
  it("means one tree by one number, and another by the next", () => {
    expect(text(7)).toBe(text(7));
    expect(new Set(Array.from({ length: 50 }, (_, n) => text(n))).size).toBe(50);
  });

  it("gives every part rows, and walks among trees of one kin only", () => {
    expect(new Set(PARAMETERS.map(row => partOf(row.path)))).toEqual(new Set(PARTS));
    expect(KIN.length).toBeGreaterThan(0);
    for (const kin of KIN) {
      expect(kin.length).toBeGreaterThan(1);
      expect(new Set(kin.map(tree => tree.family.canopy.cauline > 0)).size).toBe(1);
      expect(kin.some(tree => tree.family.supernatural.enabled)).toBe(false);
    }
  });

  it("makes trees the generator takes, their dark leaves never lighter than their light ones", () => {
    const worker = new WebStudioWorker();
    let grown = 0;
    for (let n = 1; n <= 6; n++) {
      const { family } = candidate(n);
      expect(family.material.brightnessRangeLow).toBeLessThanOrEqual(family.material.brightnessRangeHigh);
      // A refusal for now, such as the root plate's, is passed by; a row out of its bounds is a fault here.
      try { JSON.parse(worker.measure(wire(toFamily(candidate(n))))); grown++; }
      catch (error) { expect(String(error)).toMatch(/root/i); }
    }
    expect(grown).toBeGreaterThanOrEqual(4);
  }, 60_000);

  it("knows a known tree by its own leaf", () => {
    for (const { id, family } of KIN.flat()) expect(leafOf(family).id).toBe(id);
    expect(leafOf(presetToParams(presetById("european-beech")!).family).id).toBe("european-beech");
  });
});

describe("a find's key", () => {
  it("holds its number and the era of the known trees", () => {
    for (const n of [0, 41, 0xffff_ffff]) expect(numberOf(keyOf(n))).toEqual({ n, era: ERA, between: false });
    expect(numberOf("9-" + ERA)).toEqual({ n: 9, era: ERA, between: true });
    expect(["o01", "o48", keyOf(9)].every(isFindKey)).toBe(true);
    expect(["o00", "o49", "", "9", "9-abc", "zzzzzzz-abcd"].some(isFindKey)).toBe(false);
  });
});
