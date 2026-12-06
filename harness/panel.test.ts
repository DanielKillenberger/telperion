import { describe, expect, it } from "vitest";

import { presetById } from "../src/browser/core";
import { GROUPS } from "../src/browser/parameters.generated";

import { presetToParams } from "./family";
import { changed, controls, matches, reset, resetAll, type Control } from "./panel";
import { writeRow } from "./rows";

const palm = presetToParams(presetById("date-palm"));
const groups = controls(palm.preset);

function control(id: string): Control {
  const found = groups.flatMap(g => g.controls).find(c => c.id === id);
  if (found === undefined) throw Error(`no control ${id}`);
  return found;
}

describe("the panel's groups", () => {
  it("come in the catalogue's order, size first and advanced last", () => {
    expect(groups.map(g => g.group)).toEqual(GROUPS.map(g => g.id));
    expect(groups[0].title).toBe("size and age");
    expect(groups.at(-1)?.group).toBe("advanced");
  });

  it("place traits in form/branching, leaves in leaves, and budgets in advanced", () => {
    expect(control("/traits/wood/moeGpa").group).toBe("form");
    expect(control("/traits/form/apicalControl").group).toBe("branching");
    expect(control("/canopy/maxInstances").group).toBe("advanced");
    expect(control("/canopy/rosetteFronds").group).toBe("leaves");
  });

  it("leave the seed and the age to their own controls", () => {
    const ids = groups.flatMap(g => g.controls).map(c => c.id);
    expect(ids).not.toContain("/age");
    expect(ids).not.toContain("/skeleton/seed");
  });
});

describe("the filter", () => {
  it("finds a control by every word of its label, unit, meaning or path", () => {
    expect(matches(control("/traits/wood/moeGpa"), "moe")).toBe(true);
    expect(matches(control("/canopy/rosetteFronds"), "rosette")).toBe(true);
    expect(matches(control("/canopy/rosetteFronds"), "rosette bark")).toBe(false);
    expect(matches(control("/canopy/rosetteFronds"), "")).toBe(true);
  });
});

describe("a change from the preset", () => {
  const fronds = control("/canopy/rosetteFronds");
  const moe = control("/traits/wood/moeGpa");

  it("is marked on the control that moved and no other", () => {
    const family = writeRow(palm.family, "/canopy/rosetteFronds", 30);
    expect(changed(fronds, family, palm.preset)).toBe(true);
    expect(changed(moe, family, palm.preset)).toBe(false);
  });

  it("goes back by its own reset, and a group's", () => {
    const moved = writeRow(writeRow(palm.family, "/canopy/rosetteFronds", 30), "/traits/wood/moeGpa", 15.0);
    expect(changed(moe, moved, palm.preset)).toBe(true);
    const back = reset(moe, moved, palm.preset);
    expect(changed(moe, back, palm.preset)).toBe(false);
    expect(changed(fronds, back, palm.preset)).toBe(true);
    const all = groups.flatMap(g => g.controls);
    expect(resetAll(all, moved, palm.preset)).toEqual(palm.family);
  });
});
