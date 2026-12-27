import { expect, it } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import { asFound, type Find } from "./finds";
import { fromKept, isKept, keep, keptFinds } from "./kept";

function store(room = Infinity) {
  const held = new Map<string, string>();
  return {
    getItem: (key: string) => held.get(key) ?? null,
    setItem(key: string, value: string) {
      if (value.length > room) throw new DOMException("full", "QuotaExceededError");
      held.set(key, value);
    },
  } as unknown as Storage;
}
const found: Find = { key: "o01", params: asFound(OPENING_PARAMS) };
const other: Find = { key: "o02", params: { ...found.params, seed: found.params.seed + 1 } };
const older = { ...found.params, family: { ...found.params.family, age: found.params.family.age + 9 } };

it("keeps a find whole, newest first, and opens the same tree again", () => {
  const box = store();
  keep(box, found, found.params, "data:a");
  keep(box, other, other.params, "data:b");
  const list = keptFinds(box);
  expect(list.map(one => one.key)).toEqual(["o02", "o01"]);
  expect(isKept(list, fromKept(list[1]).params)).toBe(true);
});

it("keeps another seed and age beside the tree as it was found, so its address still says them", () => {
  const box = store(), sibling = { ...older, seed: 77 };
  const [one] = keep(box, found, sibling, "data:a");
  expect(one).toMatchObject({ key: "o01", seed: 77, age: older.family.age });
  expect(fromKept(one).params.seed).toBe(found.params.seed);
  expect(isKept([one], sibling)).toBe(true);
  expect(isKept([one], found.params)).toBe(false);
});

it("keeps a claimed tree with its card", () => {
  const library = { id: "a1", name: "Lantern", author: "Mira", licence: "CC BY 4.0", provenance: { notes: "", sources: [], citations: {} }, found: 5 };
  const [one] = keep(store(), { ...found, key: "a1" }, { ...found.params, library }, "data:a");
  expect(fromKept(one)).toMatchObject({ key: "a1", params: { library } });
});

it("knows a tree again at another age, and lets it go", () => {
  const box = store();
  keep(box, found, found.params, "data:a");
  expect(isKept(keptFinds(box), older)).toBe(true);
  expect(isKept(keptFinds(box), other.params)).toBe(false);
  expect(keep(box, found, older, "data:c")).toHaveLength(1);
  expect(keep(box, found, older, null)).toEqual([]);
});

it("knows a tree kept under a row's old name again, and lets it go", () => {
  const box = store(), text = "?species=ordinary&seed=5&age=56&%2Fmaterial%2FplateElongation=4.2";
  box.setItem("telperion.finds.v1", JSON.stringify([{ key: "o02", recipe: text, seed: 5, age: 56, picture: "data:a", at: 1 }]));
  const [old] = keptFinds(box), again = fromKept(old);
  expect(isKept([old], again.params)).toBe(true);
  expect(keep(box, again, again.params, null)).toEqual([]);
});

it("says so where the browser has no room or keeps nothing, and loses nothing that was kept", () => {
  const box = store(20_000);
  keep(box, found, found.params, "data:a");
  expect(() => keep(box, other, other.params, "x".repeat(20_000))).toThrow("no room");
  expect(keptFinds(box)).toHaveLength(1);
  expect(keptFinds(null)).toEqual([]);
  expect(() => keep(null, found, found.params, "data:a")).toThrow("keeps nothing");
});

it("reads past what it did not write", () => {
  const box = store();
  for (const text of ["{", "{}", "[1,null,{\"key\":\"a\"}]"]) {
    box.setItem("telperion.finds.v1", text);
    expect(keptFinds(box)).toEqual([]);
  }
});
