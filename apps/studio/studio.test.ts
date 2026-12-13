import { createElement } from "react";
import { renderToStaticMarkup as render } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PRESETS } from "telperion";
import { AgeDial, position, years } from "./Dock";
import { Lighting } from "./Lighting";
import { tabs } from "./GrowerDev";
import { Dials, Studio } from "./dials";
import { presetToParams } from "@telperion/render/family";
import { normalizeAge, OPENING_PARAMS } from "@telperion/render/params";
import { shownRows, writeRow } from "@telperion/render/rows";
import { fromRecipe, recipe, resetTree, savedTrees, updateTree } from "./trees";

describe("age on the dock and in links", () => {
  it("gives younger years more travel and every year its own position", () => {
    expect(position(80) - position(79)).toBeGreaterThan(position(81) - position(80));
    for (let age = 1; age <= 500; age++) expect(years(position(age))).toBe(age);
  });
  it.each([1, 80, 100, 150, 250, 300, 450, 1000001])("opens and expands for %i years", age => {
    const params = fromRecipe("?age=" + age);
    expect(params.family.age).toBe(age);
    const html = render(createElement(AgeDial, { age, onChange: () => {} }));
    expect(html).toContain('max="' + position(Math.max(300, age)) + '"');
    expect(html).toContain('aria-valuetext="' + age + ' years"');
    expect(html).toContain("250y");
  });
  it("never rounds a typed age to another year", () => {
    expect(normalizeAge("9007199254740993")).toBeNull();
  });
});

describe("drawer", () => {
  const editor = { params: OPENING_PARAMS, setParams: () => {} };
  it("keeps sculpting separate from species, catalogue and stage", () => {
    expect(tabs).toEqual(["Trees", "Explore", "Studio", "Catalogue", "Fit", "Light & Stage"]);
    const html = render(createElement(Studio, editor));
    for (const title of ["Crown","Trunk","Branches","Bark","Leaves","Flowers","Fantasy"])
      expect(html).toContain("<summary>" + title + "</summary>");
    for (const path of ["/canopy/size","/traits/form/primaryRadiusM","/supernatural/enabled","/material/furrowStrength"])
      expect(html).toContain('id="gd-' + path + '"');
    expect(html).not.toContain("casterStride");
  });
  it("offers exact edits as well as sliders for sun and wind", () => {
    const scene = { sunAzimuth: 34.5, sunElevation: 12.5, windStrength: 0.125 };
    const html = render(createElement(Lighting, { scene, change: () => {} }));
    expect(html.match(/type="number"/g)).toHaveLength(3);
    expect(html).toContain('value="0.125"');
  });
  it.each(["telperion", "laurelin"])("sculpts the effective rows on %s", id => {
    const params = presetToParams(PRESETS.find(tree => tree.id === id)!);
    const active = render(createElement(Studio, { ...editor, params }));
    params.family.supernatural.enabled = false;
    const natural = render(createElement(Studio, { ...editor, params }));
    for (const path of ["/material/leafFrontRed", "/canopy/size", "/bloom/open"]) {
      expect(active).toContain('id="gd-/supernatural' + path + '"');
      expect(natural).toContain('id="gd-' + path + '"');
    }
  });
  it("renders exactly one field per mature trait apart from the two dock inputs", () => {
    const html = render(createElement(Dials, editor));
    const paths = [...html.matchAll(/id="gd-([^"]+)"/g)].map(m => m[1]);
    expect(paths.sort()).toEqual(shownRows().map(p => p.path).filter(p => p !== "/age" && p !== "/skeleton/seed").sort());
  });
});

describe("My Trees", () => {
  it.each(PRESETS)("round trips $name with edited traits, age and seed and resets to its own preset", tree => {
    const base = presetToParams(tree);
    const family = writeRow({ ...base.family, age: 350 }, "/surface/flareRadius", 4.7);
    const edited = { ...base, family: writeRow(family, "/supernatural/enabled", true), seed: 91 };
    const restored = fromRecipe(recipe(edited));
    expect(restored).toEqual(edited);
    expect(resetTree(restored)).toEqual({ ...base, seed: 91 });
  });
  it("saves, replaces and deletes by name", () => {
    let json: string | null = null;
    const store = { getItem: () => json, setItem: (_: string, next: string) => { json = next; } } as Storage;
    updateTree(store, "Autumn", recipe(OPENING_PARAMS));
    updateTree(store, "Winter", recipe(OPENING_PARAMS));
    updateTree(store, "Autumn", recipe({ ...OPENING_PARAMS, seed: 27 }));
    expect(savedTrees(store)).toHaveLength(2);
    expect(fromRecipe(savedTrees(store)[0].search).seed).toBe(27);
    updateTree(store, "Autumn");
    expect(savedTrees(store).map(tree => tree.name)).toEqual(["Winter"]);
  });
  it("rejects unknown paths and values outside the catalogue", () => {
    expect(() => fromRecipe("?/missing=4")).toThrow();
    expect(() => fromRecipe("?/surface/flareRadius=99")).toThrow();
    expect(() => fromRecipe("?/supernatural/enabled=3")).toThrow();
  });
});
