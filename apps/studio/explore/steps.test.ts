import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { PRESETS } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import { wire } from "telperion/internal/wire";
import { presetToParams, toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import type { GrowerParams } from "@telperion/render/params";
import { readRow } from "@telperion/render/rows";
import { newTree } from "./causes";
import { farStep, fromEntry, fromHand, isFindKey, kept, keyNow, keyOf, mask, nearStep, on, walkOf } from "./address";
import { tagsFor } from "../fit/draft";
import { asFound, findOf, sameKind, standing, type Find, type Opening } from "./finds";
import { outward, type Grow } from "./further";
import { MOODS, moodOf } from "./moods";
import { agesAround, inOrder, ofMood, sideBySide } from "./sources";
import { ERA, KIN, partOf, type Part } from "./space";
import { canStep, far, KEEPS, near, STEP } from "./steps";
import { recipe } from "../trees";

let from: GrowerParams;
beforeAll(async () => { await loadModule(); from = newTree(11); });

const text = (params: GrowerParams) => wire(toFamily(params));
const parts = (a: GrowerParams, b: GrowerParams): Set<Part> => new Set(PARAMETERS
  .filter(p => p.path !== "/age" && p.path !== "/skeleton/seed" && readRow(a.family, p.path) !== readRow(b.family, p.path)).map(p => partOf(p.path)));
const HELD = { crown: ["habit", "root"], leaves: ["leaf"], bark: ["bark"], flowers: ["flower"] } as const;

describe("going on from a tree", () => {
  it("changes nothing that is kept, close by or far out", () => {
    for (const keep of KEEPS) for (let n = 0; n < 12; n++) for (const next of [near(from, [keep], n), far(from, [keep], n, 40)])
      for (const part of HELD[keep]) expect(parts(from, next)).not.toContain(part);
    expect(canStep(["crown", "leaves", "bark"])).toBe(true);
    expect(canStep(KEEPS)).toBe(false);
  });

  it("gives other trees close by, each by its number, at the open tree's age and seed", () => {
    const steps = Array.from({ length: 12 }, (_, n) => near(from, [], n));
    expect(new Set(steps.map(text)).size).toBe(12);
    expect(text(near(from, [], 3))).toBe(text(steps[3]));
    for (const { family, seed } of steps) expect([family.age, seed]).toEqual([from.family.age, from.seed]);
    // A number is the same tree whatever else is on the sheet, and what is kept makes another of it.
    expect(text(near(from, ["bark"], 3))).not.toBe(text(steps[3]));
  });

  it("goes on in one direction past the known trees, every row still one the catalogue admits", () => {
    const beyond = far(from, [], 5, 80), outside = PARAMETERS.filter(p => {
      const known = KIN.flat().map(tree => readRow(tree.family, p.path)).filter(v => typeof v === "number") as number[];
      const now = readRow(beyond.family, p.path);
      return typeof now === "number" && known.length && (now > Math.max(...known) || now < Math.min(...known));
    });
    expect(outside.length).toBeGreaterThan(5);
    for (const p of PARAMETERS) {
      const now = readRow(beyond.family, p.path);
      if (typeof now === "number") { expect(now).toBeGreaterThanOrEqual(p.low); expect(now).toBeLessThanOrEqual(p.high); }
    }
    const { material } = beyond.family;
    expect(material.hueRangeLow).toBeLessThanOrEqual(material.hueRangeHigh);
    expect(material.brightnessRangeLow).toBeLessThanOrEqual(material.brightnessRangeHigh);
  });

  it("grows no more lobes than when its first addresses were shared, and takes none from a leaf that has more", async () => {
    const willow = (await findOf(`t_weeping-willow~${ERA}~fd3-4`)).params;
    expect([willow.family.element.lobeCount, willow.family.element.axialSegments]).toEqual([8, 20]);
    const cut = presetToParams(PRESETS.find(tree => tree.id === "weeping-willow")!);
    cut.family.element.lobeCount = 17;
    for (let n = 0; n < 12; n++) expect(far(cut, [], n, STEP).family.element.lobeCount).toBeGreaterThan(8);
  });

  it("changes no known tree by going nowhere", () => {
    for (const tree of PRESETS) { const start = presetToParams(tree); expect(text(far(start, [], 1, 0))).toBe(text(start)); }
  });

  it("never turns a palm into another tree, nor another tree into a palm", () => {
    const made = (params: GrowerParams) => [params.family.canopy.cauline, params.family.canopy.rosetteFronds];
    for (const tree of PRESETS) for (let n = 0; n < 6; n++) {
      const start = presetToParams(tree);
      for (const next of [near(start, [], n), far(start, [], n, 40)]) {
        expect(made(next)).toEqual(made(start));
        expect(text(next)).not.toBe(text(start));
      }
    }
  });
});

describe("a walk's address", () => {
  it("opens the same tree again, by every kind of step from every kind of start", async () => {
    const beech = PRESETS.find(tree => tree.id === "european-beech")!;
    const hand = near(from, [], 1);
    for (const [origin, start] of [[keyOf(11), from], [fromEntry(beech.id), presetToParams(beech)], [fromHand(recipe(hand)), hand]] as const) {
      const one = near(start, ["leaves"], 4), two = far(one, ["crown", "bark"], 1234, 6);
      const key = keyNow(on(on(origin, nearStep(["leaves"], 4)), farStep(["crown", "bark"], 1234, 6)), two,
        { ...two, seed: 77, family: { ...two.family, age: 61 } });
      expect(isFindKey(key)).toBe(true);
      const found = await findOf(key);
      expect(sameKind(found.params, two)).toBe(true);
      expect([found.params.seed, found.params.family.age, found.moved]).toEqual([77, 61, false]);
    }
  });

  it("says when the known trees have changed since, and refuses what means no step", async () => {
    const [origin] = keyOf(11).split("~");
    expect((await findOf(`${origin}~zzzz~n04`)).moved).toBe(true);
    for (const bad of ["~", "~abcd~", "~abcd~x1", "~abcd~nf4", "~abcd~f05", "~abc~n04", "~abcd~n0"]) expect(walkOf("o07" + bad)).toBeNull();
    expect(walkOf("o07~abcd~a0")).not.toBeNull();
    await expect(findOf(keyOf(11) + "~abcd~a0")).rejects.toThrow("There is no tree at this address.");
  });

  it("writes what is kept in one letter", () => {
    for (let bits = 0; bits < 16; bits++) { const letter = bits.toString(16); expect(mask(kept(letter))).toBe(letter); }
  });

  it("starts from the tree as it stands, at another seed or changed by hand", () => {
    const find: Find = { key: keyOf(11), params: from };
    expect(standing(find, from)).toBe(find);
    expect(standing(find, { ...from, seed: 5 }).key).toMatch(/~s5$/);
    // Claimed where it stands, a walk from it begins at its card.
    const library = { id: "0123456789", name: "Lantern", author: "Mira", licence: "CC0 1.0", provenance: { notes: "", sources: [], citations: {} }, found: 1 };
    const claimed = standing(find, { ...from, library });
    expect(claimed.key).toBe("t_0123456789");
    expect(standing({ ...find, params: { ...from, library } }, { ...from, library, seed: 5 }).key).toMatch(/^t_0123456789~\w{4}~s5$/);
    const next = near(claimed.params, [], 2);
    expect([next.library, next.from]).toEqual([undefined, library]);
    const beech = presetToParams(PRESETS.find(tree => tree.id === "european-beech")!);
    expect(standing(null, { ...beech, seed: beech.seed + 1 }).key).toMatch(/^t_european-beech~\w{4}~s/);
    expect(standing(null, near(beech, [], 2)).key).toMatch(/^r_/);
  });

  it("lets the card of a library tree go once somebody shaped it", () => {
    const mine = { ...asFound(from), library: { id: "0123456789", name: "Lantern", author: "Mira", licence: "CC0-1.0", found: 1 } } as GrowerParams;
    expect(standing(null, mine)).toMatchObject({ key: "t_0123456789", params: { library: { author: "Mira" } } });
    const shaped = { ...mine, family: near(mine, [], 2).family }, on = standing(null, shaped);
    expect(on.key).toMatch(/^r_/);
    expect(on.params.library).toBeUndefined();
    expect(on.params.from).toBe(mine.library);
    expect(text(on.params)).toBe(text(shaped));
    expect(tagsFor(["Found-In-Explorer", "found-in-explorer", "Crooked"], shaped)).toEqual(["Crooked"]);
    // Shaped until it is a known tree again, it is that tree.
    const beech = presetToParams(PRESETS.find(tree => tree.id === "european-beech")!);
    const back = standing(null, { ...beech, preset: near(beech, [], 2).family, library: { ...mine.library!, found: undefined } });
    expect(back.key).toBe("t_european-beech");
    expect(back.params.library).toBeUndefined();
    expect(back.params.preset).toEqual(beech.preset);
    expect(tagsFor(["found-in-explorer", "crooked"], from)).toEqual(["found-in-explorer", "crooked"]);
  });
});

describe("further out", () => {
  const tree = { height_m: { value: 9 }, crown_width_m: { value: 7 } }, stub = { height_m: { value: 1 }, crown_width_m: { value: 0.1 } };
  const ground = (answer: (quarters: number) => Awaited<ReturnType<Grow>>): Grow => async params => {
    for (let quarters = 1; quarters < 40; quarters++) if (text(far(from, [], 9, quarters)) === text(params)) return answer(quarters);
    throw Error("a tree of no direction");
  };

  it("goes a whole step where a tree stands", async () => {
    const { next, end } = await outward(from, [], 9, 0, ground(() => tree));
    expect([next?.quarters, end]).toEqual([STEP, null]);
  });

  it("walks a step that ends in no tree back to the last one that stands, and says why it ended", async () => {
    const until = (last: number, over: Awaited<ReturnType<Grow>>) => outward(from, [], 9, 4, ground(q => q <= last ? tree : over));
    expect(await until(6, stub)).toMatchObject({ next: { quarters: 6 }, end: "no tree" });
    expect(await until(7, stub)).toMatchObject({ next: { quarters: 7 }, end: "no tree" });
    expect(await until(5, "a row is out of its bounds")).toMatchObject({ next: { quarters: 5 }, end: "refused" });
    expect(await until(4, stub)).toEqual({ next: null, end: "no tree" });
  });

  it("takes a worker that breaks down for no end of the way", async () => {
    await expect(outward(from, [], 9, 0, async () => { throw Error("crashed"); })).rejects.toThrow("crashed");
  });
});

describe("moods and ages", () => {
  it("puts only trees with red or golden leaves on that sheet, the ones made ahead among them", async () => {
    const { finds } = JSON.parse(readFileSync("apps/site-assets/finds/finds.json", "utf8")) as Opening;
    vi.stubGlobal("fetch", async () => Response.json({ known: [], finds }));
    for (const mood of MOODS) {
      const early = await ofMood(mood, 1).soon!();
      expect(early.length).toBeLessThanOrEqual(6);
      // Use the whole prepared set before waiting on a phone to grow a rare match.
      if (mood.id === "umbrellas") {
        const wide = finds.filter(f => mood.grown(f.glance)).slice(0, 6);
        expect(early.map(tile => tile.key)).toEqual(wide.map(f => f.key));
      }
      for (const { key } of early) expect(mood.rows((await findOf(key)).params.family), `${mood.id} ${key}`).toBe(true);
    }
    vi.unstubAllGlobals();
  });

  it("stands trees with a place in their order, whenever they came", () => {
    const tile = (key: string, place?: number) => ({ key, picture: "", place });
    expect(inOrder([tile("c"), tile("b", 1), tile("d"), tile("a", 0)]).map(one => one.key)).toEqual(["a", "b", "c", "d"]);
  });

  it("names each mood once, and knows no other", () => {
    expect(new Set(MOODS.map(mood => mood.id)).size).toBe(MOODS.length);
    expect(MOODS.map(mood => mood.name)).toEqual(["In blossom", "Umbrellas", "Red and gold", "Small trees"]);
    expect(moodOf("nope")).toBeNull();
    expect(moodOf(null)).toBeNull();
  });

  it("puts the tree's own age among the ages, and the tree itself among its siblings", () => {
    for (const own of [1, 5, 40, 51, 900]) { expect(agesAround(own)).toHaveLength(6); expect(agesAround(own)).toContain(own); }
    for (const params of [from, presetToParams(PRESETS[0])]) {
      const { trees, size } = sideBySide({ key: keyOf(11), params }), all = [...{ [Symbol.iterator]: () => trees }];
      expect(all.map(one => one.place)).toEqual(Array.from({ length: size }, (_, i) => i));
      expect(new Set(all.slice(0, 6).map(one => one.params.family.age)).size).toBe(6);
      expect(new Set(all.map(one => one.params.seed)).size).toBe(7);
      expect(all.filter(one => one.key === keyOf(11))).toHaveLength(1);
      expect(new Set(all.map(one => one.key)).size).toBe(12);
      for (const one of all) expect(sameKind(one.params, params)).toBe(true);
    }
  });
});
