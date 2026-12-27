import { createElement } from "react";
import { renderToStaticMarkup as render } from "react-dom/server";
import { beforeAll, describe, expect, it } from "vitest";
import { loadModule } from "@telperion/render/module";
import { PRESETS } from "telperion";
import { AgeDial, position, years } from "./Dock";
import { Explorer } from "./Explorer";
import { placeTip } from "./SpaceMap";
import { LibraryCard } from "./Library";
import { BUILTINS } from "./library-space";
import { LIGHTING_RIGS, Lighting, LightingRigSwitcher, matchesLightingRig } from "./Lighting";
import { TWILIGHT } from "./two-trees";
import { LookControls, Trees } from "./LookControls";
import { tabs } from "./GrowerDev";
import { Dials, Studio } from "./dials";
import { blend, locate, nearest, space, spaceOf } from "./tree-space";
import { groupColorControls } from "./color";
import { controls } from "@telperion/render/panel";
import { presetToParams } from "@telperion/render/family";
import { normalizeAge, OPENING_PARAMS } from "@telperion/render/params";
import { shownRows, writeRow } from "@telperion/render/rows";
import { fromRecipe, recipe, resetTree, savedTrees, updateTree } from "./trees";

// The core blends, in the renderer's module.
beforeAll(loadModule);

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
    const library = createElement(LibraryCard, { params: OPENING_PARAMS, open: () => {}, add: false });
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
    expect(html).not.toContain("Add to library");
    expect(html).toContain("Saved Looks");
    expect(html.indexOf("Built-in Species")).toBeLessThan(html.indexOf("Community Library"));
    expect(html.indexOf("Community Library")).toBeLessThan(html.indexOf("Saved Looks"));
    // The eleven species are the cards; Ordinary, the engine's baseline, is not one.
    expect(html).toContain(">11 presets<");
    expect(html.match(/aria-label="[a-z ]+" aria-pressed/g)).toHaveLength(11);
    expect(html).not.toContain('aria-label="ordinary"');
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
      restore: () => {}, species: BUILTINS, names: ["Oregon white oak", "Norway spruce"],
      status: "ready" as const, mapping: false, chart: () => {}, dots: [], spot: { x: 0, y: 0 }, place: () => {},
    };
    const html = render(createElement(Explorer, { model, take: () => {} }));
    expect(html).toContain("Tree-Space Blend");
    expect(html).toContain("Space Map");
    expect(html).toContain("Edit in Studio →");
    expect(html).not.toContain("Take into Dials");
  });
  it("keeps a blended value that leaves its corners' range on its track", () => {
    // The birch's height of 0 is the tree's own, so halfway to the oak lies above both.
    const ids = ["silver-birch", "oregon-white-oak"], plane = space(ids);
    const params = blend(plane, [0.5, 0.5], 1), path = "/traits/form/apicalRelaxHeightM";
    expect(params.family.traits.form.apicalRelaxHeightM)
      .toBeGreaterThan(Math.max(...plane.traits.find(t => t.row.path === path)!.values.map(Number)));
    const html = render(createElement(Explorer, { take: () => {}, model: {
      ids: [...ids, ids[0]], select: () => {}, weights: [0.5, 0.5], move: () => {}, restore: () => {}, params, traits: plane.traits,
      species: BUILTINS, names: ["Silver birch", "Oregon white oak"], status: "ready" as const, mapping: false, chart: () => {}, dots: [], spot: { x: 0, y: 0 }, place: () => {},
    } }));
    const lefts = [...html.matchAll(/left:([-\d.e]+)%/g)].map(m => Number(m[1]));
    expect(lefts.length).toBeGreaterThan(plane.traits.length);
    expect(lefts.filter(left => left < 0 || Math.round(left) > 100)).toEqual([]);
  });
  it("draws the Space Map with every species and offers Library trees at the corners", () => {
    const elm = { id: "3f2b9c1e-7a4d-4e8b-9c0f-5d6a7b8c9d0e", name: "Wych elm", family: BUILTINS[1].family, library: true };
    const species = [...BUILTINS, elm];
    const dots = species.map(s => ({ ...locate(s.family), id: s.id, name: s.name, library: s.library }));
    const near = nearest(dots, .4, .5);
    const ids = near.map(n => dots[n.index].id), weights = near.map(n => n.weight);
    const plane = spaceOf(near.map(n => species[n.index].family));
    const model = {
      ids, select: () => {}, weights, move: () => {}, restore: () => {}, params: blend(plane, weights, 1), traits: plane.traits,
      species, names: near.map(n => species[n.index].name), status: "ready" as "ready" | "loading" | "missing", mapping: true, chart: () => {}, dots, spot: { x: .4, y: .5 }, place: () => {},
    };
    const map = render(createElement(Explorer, { model, take: () => {} }));
    expect(map).toContain(`Tree-space map of ${species.length} species`);
    expect(map).toContain("Crown habit");
    expect(map).toContain("Apical control");
    expect(map).toContain("1 from the Library");
    expect(map.match(/<circle class="dot/g)).toHaveLength(species.length);
    expect(map).toContain(model.names[0]);
    expect(map).toContain('aria-pressed="true">Space Map');
    expect(map).not.toContain("<select");
    const picker = render(createElement(Explorer, { model: { ...model, mapping: false }, take: () => {} }));
    expect(picker).toContain('<optgroup label="Library"><option value="' + elm.id + '">Wych elm</option>');
    expect(picker.match(/<optgroup label="Built-in">/g)).toHaveLength(3);
    // A corner whose Library tree has not arrived says so. Nothing is blended, so
    // there is no tree to read, compare or take to an editor, only another to pick.
    const absent = { ...model, ids: [elm.id, ids[1], ids[2]], mapping: false, species: BUILTINS, params: null, traits: [] };
    const waiting = render(createElement(Explorer, { model: { ...absent, status: "loading" }, take: () => {} }));
    expect(waiting).toContain("Library tree (loading)");
    expect(waiting).toContain('role="status">Loading a tree from the Library');
    expect(waiting).toContain("<select");
    expect(waiting).not.toContain("Edit in Studio");
    expect(waiting).not.toContain("differing");
    // One the Library does not hold is named as missing, and no built-in is grown in its place.
    const missing = render(createElement(Explorer, { model: { ...absent, status: "missing" }, take: () => {} }));
    expect(missing).toContain("Unavailable Library tree");
    expect(missing).toContain('role="alert">A tree in this blend is not in the Library, so nothing is blended');
    expect(missing).not.toContain("Edit in Studio");
    const lost = render(createElement(Explorer, { model: { ...absent, status: "missing", mapping: true }, take: () => {} }));
    expect(lost).toContain("Tree-space map of");
    expect(lost).not.toContain("Crown habit <b>");
  });
  it("offers exact edits as well as sliders for sun and wind", () => {
    const scene = { sunAzimuth: 34.5, sunElevation: 12.5, windStrength: 0.125 };
    const wind = { enabled: true, toggle: () => {}, gust: () => {} };
    const html = render(createElement(Lighting, { scene, change: () => {}, wind }));
    expect(html).toContain('aria-pressed="true">Wind field</button>');
    expect(html).toContain('>Send gust</button>');
    expect(html.match(/type="number"/g)).toHaveLength(3);
    expect(html).toContain('value="0.125"');
  });
  it("leaves the Two Trees at clear twilight whichever rig was up", () => {
    for (const rig of LIGHTING_RIGS) {
      expect({ ...rig.patch, ...TWILIGHT }.volumetricFog).toBe(0);
    }
  });
  it("provides the 5 calibrated lighting rigs without touching tree parameters", () => {
    expect(LIGHTING_RIGS.map((r) => r.label)).toEqual([
      "Daylight",
      "Overcast",
      "Backlight",
      "Low sun",
      "Dusk",
    ]);
    const daylight = LIGHTING_RIGS[0];
    expect(LIGHTING_RIGS.map(rig => rig.patch.volumetricFog)).toEqual([0, 0, 0.82, 0.76, 0]);
    const controls = render(createElement(Lighting, { scene: daylight.patch, change: () => {} }));
    for (const text of ["Volumetric sunlight", "Fog density", "Fog height (m)", "Forward scattering"]) {
      expect(controls).toContain(text);
    }
    expect(daylight.patch.sunAzimuth).toBe(135);
    expect(daylight.patch.sunElevation).toBe(30);
    expect(daylight.patch.sunRed).toBeCloseTo(3.064, 3);
    expect(daylight.patch.skyGlow).toBeCloseTo(0.6, 3);
    // Every rig patch touches only lighting and ground scene keys, never tree trait paths.
    for (const rig of LIGHTING_RIGS) {
      for (const key of Object.keys(rig.patch)) {
        expect(key).toMatch(/^(sun|sky|volumetric|ground|haze)/);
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
    for (const path of ["/bloom/flowering", "/bloom/axillaryShare"]) {
      expect(natural).toContain('id="gd-' + path + '"');
    }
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
  it("calls the edited values parameters when the tree is neither the look nor its preset", () => {
    const aged = (age: number) => ({ ...OPENING_PARAMS, family: { ...OPENING_PARAMS.family, age } });
    const age = OPENING_PARAMS.family.age;
    const opened = { name: "test", preset: "oak", source: null, look: aged(age + 1), shipped: aged(age + 2) };
    const state = { opened, error: null, dismiss: () => {} };
    const html = render(createElement(LookControls, { state, params: OPENING_PARAMS, apply: () => {} }));
    expect(html).toContain("drawn: neither; the parameters have moved off the look and the preset");
    expect(html).not.toMatch(/\bdials?\b/i);
  });
});

describe("Space Map hover tooltip", () => {
  it("keeps wide Latin, CJK and shared-spot tooltips strictly inside the plot", () => {
    // Plot spans [28, 328]; inner dots span [38, 318].
    const cases = [
      // "Norway spruce +1 here" (~132 units) at normalized x = 0.60 (dotX = 206)
      { dotX: 38 + 0.60 * 280, width: 132 },
      // 12-char full-width CJK name (~144 units) at normalized x = 0.65 (dotX = 220)
      { dotX: 38 + 0.65 * 280, width: 144 },
      // Very wide name (~220 units) near center (x = 0.50) and edges
      { dotX: 38 + 0.50 * 280, width: 220 },
      { dotX: 38 + 0.05 * 280, width: 180 },
      { dotX: 38 + 0.98 * 280, width: 180 },
    ];
    for (const { dotX, width } of cases) {
      const { x, end } = placeTip(dotX, width);
      const left = end ? x - width : x;
      const right = end ? x : x + width;
      expect(left).toBeGreaterThanOrEqual(28);
      expect(right).toBeLessThanOrEqual(328);
    }
  });
});
