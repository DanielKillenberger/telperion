import { expect, it } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import { asFound } from "./finds";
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
const found = asFound(OPENING_PARAMS);
const sibling = { ...found, seed: found.seed + 1 };

it("keeps a find whole, newest first, and opens the same tree again", () => {
  const box = store();
  keep(box, "o01", found, "data:a");
  keep(box, "o02", sibling, "data:b");
  const list = keptFinds(box);
  expect(list.map(one => one.key)).toEqual(["o02", "o01"]);
  const { params } = fromKept(list[1]);
  expect(params.seed).toBe(found.seed);
  expect(isKept(list, params)).toBe(true);
});

it("knows a tree again at another age, and lets it go", () => {
  const box = store();
  keep(box, "o01", found, "data:a");
  const older = { ...found, family: { ...found.family, age: found.family.age + 9 } };
  expect(isKept(keptFinds(box), older)).toBe(true);
  expect(isKept(keptFinds(box), sibling)).toBe(false);
  expect(keep(box, "o01", older, "data:c")).toHaveLength(1);
  expect(keep(box, "o01", older, null)).toEqual([]);
});

it("says so where the browser has no room, and loses nothing that was kept", () => {
  const box = store(20_000);
  keep(box, "o01", found, "data:a");
  expect(() => keep(box, "o02", sibling, "x".repeat(20_000))).toThrow("no room");
  expect(keptFinds(box)).toHaveLength(1);
});

it("reads past what it did not write", () => {
  const box = store();
  for (const text of ["{", "{}", "[1,null,{\"key\":\"a\"}]"]) {
    box.setItem("telperion.finds.v1", text);
    expect(keptFinds(box)).toEqual([]);
  }
});
