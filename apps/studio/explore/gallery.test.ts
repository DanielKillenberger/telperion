import { expect, it } from "vitest";
import { PRESETS } from "telperion";
import { mix, species } from "./gallery";

it("finds common and botanical names in a large gallery, combined with a mood", () => {
  const trees = Array.from({ length: 240 }, (_, i) => ({
    ...PRESETS[i % PRESETS.length], id: String(i), name: "Example " + i, note: "Arbor " + (i % 4),
  }));
  expect(species(trees, "")).toHaveLength(240);
  expect(species(trees, "EXAMPLE 239")).toMatchObject([{ key: "t_239" }]);
  expect(species(trees, "arbor 2", new Set(["21", "22"]))).toMatchObject([{ key: "t_22" }]);
  expect(species(PRESETS, "Fagus sylvatica")).toMatchObject([{ key: "t_european-beech" }]);
});

it("keeps every unknown card, including places for those still growing", () => {
  const known = species(PRESETS, ""), fresh = [{ key: "o25", picture: "oak" }];
  const all = mix(known, fresh, 12);
  expect(all).toHaveLength(12 + known.length);
  expect(all[0]).toBe(fresh[0]);
  expect(all[1]).toBeUndefined();
  expect(all.filter(tile => tile.species)).toEqual(known);
});
