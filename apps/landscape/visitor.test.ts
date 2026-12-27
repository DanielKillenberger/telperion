import { expect, it } from "vitest";
import { PRESETS } from "telperion";
import { wire } from "telperion/internal/wire";
import { presetToParams, toFamily } from "@telperion/render/family";
import { recipe } from "../studio/trees";
import { visitor, placeVisitor } from "./visitor";

it("brings a hand-shaped tree into view and goes back to its exact address", () => {
  const params = presetToParams(PRESETS[0]);
  params.family.age = 11;
  params.seed = 812;
  params.family.material.leafFrontRed = 0.56;
  const from = "/tree/" + PRESETS[0].id + "/sculpt" + recipe(params);
  const query = new URLSearchParams({ grow: recipe(params), from, height: "5" });
  const tree = visitor("#" + query);
  expect(tree?.back).toBe(from);
  const site = { x: 1, y: 2, z: 3, yaw: 0, seed: 0, age: 40, stand: "glade" as const };
  const trees = [{ family: "old", placement: [1, 2, 3, 0] as [number, number, number, number], horizon: 40 }];
  expect(placeVisitor(trees, [site], tree!).target).toEqual([1, 2 + 5 * 0.43, 3]);
  expect(trees[0]).toMatchObject({ family: wire(toFamily(params)), horizon: 11 });
  for (const outside of ["//elsewhere", "/\\elsewhere", "https://elsewhere"]) {
    query.set("from", outside);
    expect(visitor("#" + query)?.back).toBe("/" + recipe(params));
  }
});
