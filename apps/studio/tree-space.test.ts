import { describe, expect, it } from "vitest";
import { PRESETS, presetById } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { readRow } from "@telperion/render/rows";
import { blend, differences, point, space, triangle } from "./tree-space";
import { fromRecipe, recipe } from "./trees";

const ids = ["oregon-white-oak", "norway-spruce", "silver-birch"];

describe("simplex", () => {
  it("projects outside points to the closest edge and recovers corners", () => {
    expect(triangle(-2, 0)).toEqual([1,0,0]);
    expect(triangle(2, 0)).toEqual([0,1,0]);
    expect(triangle(.5, 2)).toEqual([0,0,1]);
    expect(triangle(.2, -1)).toEqual([.8,.2,0]);
    expect(triangle(0, .5)).toEqual([.625,0,.375]);
    expect(triangle(1, .5)).toEqual([0,.625,.375]);
  });

  it("always sums to one and round trips the point", () => {
    for (let i = -5; i <= 15; i++) for (let j = -5; j <= 15; j++) {
      const weights = triangle(i / 10, j / 10);
      expect(Math.min(...weights)).toBeGreaterThanOrEqual(0);
      expect(weights.reduce((a,b) => a+b)).toBeCloseTo(1, 14);
      const {x,y} = point(weights);
      triangle(x,y).forEach((v,k) => expect(v).toBeCloseTo(weights[k], 14));
    }
  });
});

describe("tree space", () => {
  it.each(PRESETS)("recovers every row of $name at any vertex", tree => {
    for (const i of [0,1,2]) {
      const plane = space(ids.map((id,j) => i === j ? tree.id : id));
      const result = blend(plane, [0,1,2].map(j => Number(i === j)), 7);
      expect(result.family).toEqual(presetToParams(tree).family);
      expect(toFamily(result).skeleton.seed).toBe(7);
    }
  });

  it("removes identical and seed rows and ranks by normalized movement", () => {
    const oak = presetById(ids[0]);
    const other = structuredClone(oak);
    other.skeleton.seed++;
    other.material.leafFrontRed += .1;
    other.material.leafFrontBlue += .5;
    expect(differences([oak,oak,other]).map(t => t.row.path))
      .toEqual(["/material/leafFrontBlue","/material/leafFrontRed"]);
    expect(space([ids[1],ids[1]]).traits).toEqual([]);
  });

  it("mixes linear channels and chooses the first strongest switch on a tie", () => {
    const plane = space([ids[0], "telperion", "laurelin"]);
    const weights = [.2,.3,.5];
    const { family } = blend(plane, weights, 91);
    expect(family.supernatural.enabled).toBe(true);
    expect(blend(plane, [.5,.5,0], 91).family.supernatural.enabled).toBe(false);
    const red = plane.traits.find(t => t.row.path === "/material/leafFrontRed")!;
    expect(family.material.leafFrontRed).toBeCloseTo(
      weights.reduce((sum, w, i) => sum + w * Number(red.values[i]), 0), 12);
  });

  it.each(PRESETS)("keeps a blend from $name editable and shareable", tree => {
    const plane = space([tree.id,"telperion","date-palm"]);
    const edited = blend(plane, [.27,.52,.21], 1234);
    for (const {row} of plane.traits) {
      if (row.kind !== "count" && row.path !== "/age") continue;
      const v = readRow(edited.family, row.path);
      if (v !== undefined) expect(Number.isInteger(v)).toBe(true);
    }
    expect(fromRecipe(recipe(edited))).toEqual(edited);
  });
});
