import { createElement } from "react";
import { renderToStaticMarkup as render } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PRESETS } from "telperion";
import { AgeDial, position, years } from "./Dock";
import { Explorer } from "./Explorer";
import { Library } from "./Library";
import { LIGHTING_RIGS, Lighting, LightingRigSwitcher, matchesLightingRig } from "./Lighting";
import { Trees } from "./LookControls";
import { tabs } from "./GrowerDev";
import { Dials, Studio } from "./dials";
import { blend, space } from "./tree-space";
import { groupColorControls } from "./color";
import { controls } from "@telperion/render/panel";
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
  it("uses clear workflow tabs and keeps sculpting separate from species, traits and scene", () => {
    expect(tabs).toEqual(["Trees", "Blend", "Sculpt", "All Traits", "AI Fit", "Scene"]);
    const html = render(createElement(Studio, editor));
    for (const title of ["Crown","Trunk","Branches","Bark","Leaves","Flowers","Fantasy"])
      expect(html).toContain("<summary>" + title + "</summary>");
    for (const path of ["/canopy/size","/traits/form/primaryRadiusM","/supernatural/enabled","/material/furrowStrength"])
      expect(html).toContain('id="gd-' + path + '"');
    expect(html).not.toContain("casterStride");
  });
  it("organizes Trees into Built-in Species, Community Library and Saved Looks", () => {
    const library = createElement(Library, { params: OPENING_PARAMS, select: () => {} });
    const html = render(createElement(Trees, {
      state: { opened: null, error: null, dismiss: () => {} },
      params: OPENING_PARAMS,
      apply: () => {},
      count: 0,
      select: () => {},
      library,
    }));
    expect(html).toContain("Built-in Species");
    expect(html).toContain("Community Library");
    expect(html).toContain("Browse Library");
    expect(html).toContain("Publish to Library");
    expect(html).toContain("Saved Looks");
    expect(html.indexOf("Built-in Species")).toBeLessThan(html.indexOf("Community Library"));
    expect(html.indexOf("Community Library")).toBeLessThan(html.indexOf("Saved Looks"));
  });
  it("labels Blend as Tree-Space Blend and routes transfer into Sculpt", () => {
    const ids = ["oregon-white-oak", "norway-spruce", "silver-birch"];
    const plane = space(ids.slice(0, 2));
    const model = {
      ids,
      select: () => {},
      weights: [0.5, 0.5],
      move: () => {},
      params: blend(plane, [0.5, 0.5], 1),
      traits: plane.traits,
    };
    const html = render(createElement(Explorer, { model, take: () => {} }));
    expect(html).toContain("Tree-Space Blend");
    expect(html).toContain("Edit in Sculpt →");
    expect(html).not.toContain("Take into Dials");
  });
  it("offers exact edits as well as sliders for sun and wind", () => {
    const scene = { sunAzimuth: 34.5, sunElevation: 12.5, windStrength: 0.125 };
    const html = render(createElement(Lighting, { scene, change: () => {} }));
    expect(html.match(/type="number"/g)).toHaveLength(3);
    expect(html).toContain('value="0.125"');
  });
  it("provides the 4 calibrated lighting rigs without touching tree parameters", () => {
    expect(LIGHTING_RIGS.map((r) => r.label)).toEqual([
      "Daylight",
      "Overcast",
      "Backlight",
      "Low sun",
    ]);
    const daylight = LIGHTING_RIGS[0];
    expect(daylight.patch.sunAzimuth).toBe(135);
    expect(daylight.patch.sunElevation).toBe(30);
    expect(daylight.patch.sunRed).toBeCloseTo(3.064, 3);
    expect(daylight.patch.skyGlow).toBeCloseTo(0.6, 3);
    // Every rig patch touches only sun/sky scene keys, never tree trait paths.
    for (const rig of LIGHTING_RIGS) {
      for (const key of Object.keys(rig.patch)) {
        expect(key).toMatch(/^(sun|sky)/);
      }
      expect(matchesLightingRig(rig.patch, rig)).toBe(true);
      for (const other of LIGHTING_RIGS) {
        if (other.id !== rig.id) expect(matchesLightingRig(rig.patch, other)).toBe(false);
      }
    }
    const html = render(
      createElement(LightingRigSwitcher, { scene: LIGHTING_RIGS[1].patch, change: () => {} }),
    );
    expect(html).toContain('aria-label="Lighting rig"');
    expect(html).toContain("Daylight");
    expect(html).toContain("Overcast");
    expect(html).toContain("Backlight");
    expect(html).toContain("Low sun");
    expect(html.match(/aria-pressed="true"/g)).toHaveLength(1);
  });
  it.each(["telperion", "laurelin"])("sculpts the effective rows on %s", id => {
    const params = presetToParams(PRESETS.find(tree => tree.id === id)!);
    const active = render(createElement(Studio, { ...editor, params }));
    params.family.supernatural.enabled = false;
    const natural = render(createElement(Studio, { ...editor, params }));
    for (const path of ["/material/leafFront", "/canopy/size", "/bloom/open"]) {
      expect(active).toContain('id="gd-/supernatural' + path + '"');
      expect(natural).toContain('id="gd-' + path + '"');
    }
  });
  it("renders exactly one control per mature trait or RGB color triple apart from the two dock inputs", () => {
    const html = render(createElement(Dials, editor));
    const ids = [...html.matchAll(/id="gd-([^"]+)"/g)].map(m => m[1]);
    const expected = controls(editor.params.preset).flatMap(g => groupColorControls(g.controls)).map(item => item.id);
    expect(ids.sort()).toEqual(expected.sort());
    const covered = controls(editor.params.preset).flatMap(g => groupColorControls(g.controls))
      .flatMap(item => item.kind === "color" ? [item.red.id, item.green.id, item.blue.id] : [item.id]);
    expect(covered.sort()).toEqual(shownRows().map(p => p.path).filter(p => p !== "/age" && p !== "/skeleton/seed").sort());
  });
});

describe("Saved Looks", () => {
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
