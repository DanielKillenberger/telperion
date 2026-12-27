import { createElement } from "react";
import { renderToStaticMarkup as render } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PRESETS } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { controls, type Control } from "@telperion/render/panel";
import { OPENING_PARAMS } from "@telperion/render/params";
import { readRow, writeRow } from "@telperion/render/rows";
import type { SceneRow } from "@telperion/render";
import {
  applyHdrHex,
  applyOffsetHex,
  decomposeHdr,
  decomposeOffset,
  groupColorControls,
  groupSceneKeys,
  hexToLinearRgb,
  invertOffset,
  linearRgbToHex,
  linearToSrgb,
  matchesItem,
  parseHexBytes,
  readInheritedTriple,
  readTriple,
  resetTriple,
  scaleHdrIntensity,
  scaleOffsetStrength,
  srgbToLinear,
  tripleChanged,
  writeTriple,
  type ColorTriple,
  type Rgb,
} from "./color";
import { Dials, Studio } from "./dials";
import { Lighting } from "./Lighting";

const FULL_SCENE: SceneRow = {
  sunAzimuth: 135,
  sunElevation: 30,
  sunRed: 3.064,
  sunGreen: 2.854,
  sunBlue: 2.374,
  skyZenithRed: 0.11,
  skyZenithGreen: 0.22,
  skyZenithBlue: 0.56,
  skyHorizonRed: 0.6,
  skyHorizonGreen: 0.7,
  skyHorizonBlue: 0.84,
  skyGlow: 0.6,
  groundRed: 0.1,
  groundGreen: 0.12,
  groundBlue: 0.065,
  groundDryRed: 0.145,
  groundDryGreen: 0.15,
  groundDryBlue: 0.075,
  groundVariation: 0.5,
  hazeDistance: 500,
  casterStride: 1,
  shadowFilterTexels: 2,
  shadowNormalOffset: 1,
  windStrength: 0,
  windDirection: 45,
  windGust: 0.35,
};

function allTriples(): ColorTriple[] {
  return controls(OPENING_PARAMS.preset)
    .flatMap(g => groupColorControls(g.controls))
    .filter((item): item is ColorTriple => item.kind === "color");
}

function tripleById(id: string): ColorTriple {
  const found = allTriples().find(t => t.id === id);
  if (!found) throw new Error(`Missing color triple ${id}`);
  return found;
}

describe("linear <-> sRGB conversion (IEC 61966-2-1)", () => {
  it("matches IEC 61966-2-1 endpoints, threshold, and midtones", () => {
    expect(linearToSrgb(0)).toBe(0);
    expect(linearToSrgb(1)).toBe(1);
    expect(srgbToLinear(0)).toBe(0);
    expect(srgbToLinear(1)).toBe(1);
    expect(linearToSrgb(0.0031308)).toBeCloseTo(0.04045, 4);
    expect(srgbToLinear(0.04045)).toBeCloseTo(0.0031308, 6);
    expect(srgbToLinear(0.5)).toBeCloseTo(0.214041, 5);
    expect(linearToSrgb(0.5)).toBeCloseTo(0.735357, 5);
  });

  it("round-trips every 8-bit sRGB byte cleanly through linear", () => {
    for (let byte = 0; byte <= 255; byte++) {
      const linear = srgbToLinear(byte / 255);
      const back = Math.round(linearToSrgb(linear) * 255);
      expect(back).toBe(byte);
    }
  });

  it("formats real linear presets into faithful display hex and parses shorthand/full hex", () => {
    // European beech leaf front: (0.042, 0.074, 0.018) -> forest green #3a4d24
    expect(linearRgbToHex([0.042, 0.074, 0.018])).toBe("#3a4d24");
    // Silver birch bark: (0.78, 0.75, 0.71) -> pale bark white #e5e1db
    expect(linearRgbToHex([0.78, 0.75, 0.71])).toBe("#e5e1db");

    expect(parseHexBytes("#3a4d24")).toEqual([0x3a, 0x4d, 0x24]);
    expect(parseHexBytes("3A4D24")).toEqual([0x3a, 0x4d, 0x24]);
    expect(parseHexBytes("#f80")).toEqual([0xff, 0x88, 0x00]);
    expect(parseHexBytes("not-hex")).toBeNull();
    expect(parseHexBytes("#12345")).toBeNull();

    const linear = hexToLinearRgb("#3a4d24")!;
    expect(linearRgbToHex(linear)).toBe("#3a4d24");
    expect(linear[0]).toBeCloseTo(0.042, 2);
    expect(linear[1]).toBeCloseTo(0.074, 2);
    expect(linear[2]).toBeCloseTo(0.018, 2);
  });

  it("never mutates untouched preset floats when rendering", () => {
    const before = structuredClone(OPENING_PARAMS.family);
    render(createElement(Dials, { params: OPENING_PARAMS, setParams: () => {} }));
    render(createElement(Studio, { params: OPENING_PARAMS, setParams: () => {} }));
    expect(OPENING_PARAMS.family).toEqual(before);
  });
});

describe("catalogue RGB triple discovery", () => {
  it("groups all 31 RGB triples and never groups /traits/wood/rhoGreen", () => {
    const items = controls(OPENING_PARAMS.preset).flatMap(g => groupColorControls(g.controls));
    const triples = items.filter((item): item is ColorTriple => item.kind === "color");
    expect(triples).toHaveLength(31);

    const ids = triples.map(t => t.id).sort();
    expect(ids).toEqual([
      "/material/bark",
      "/material/bast",
      "/material/bloomBack",
      "/material/bloomEye",
      "/material/bloomFront",
      "/material/crest",
      "/material/cup",
      "/material/fissure",
      "/material/fruit",
      "/material/heartwood",
      "/material/innerBark",
      "/material/leafBack",
      "/material/leafDead",
      "/material/leafFront",
      "/material/lichen",
      "/material/margin",
      "/material/mature",
      "/material/orientation",
      "/material/peel",
      "/material/peelEarly",
      "/material/peelLate",
      "/material/sapwood",
      "/material/shoot",
      "/material/stalk",
      "/material/transmission",
      "/material/weathering",
      "/supernatural/back",
      "/supernatural/light",
      "/supernatural/material/leafBack",
      "/supernatural/material/leafFront",
      "/supernatural/material/margin",
    ]);

    const rhoGreen = items.find(item => item.id === "/traits/wood/rhoGreen");
    expect(rhoGreen?.kind).toBe("row");
    expect(triples.some(t => t.id.includes("rho"))).toBe(false);

    expect(triples.filter(t => t.mode === "offset").map(t => t.id).sort()).toEqual([
      "/material/crest",
      "/material/fissure",
      "/material/margin",
      "/material/orientation",
      "/material/weathering",
      "/supernatural/material/margin",
    ]);
    expect(triples.filter(t => t.optional).map(t => t.id).sort()).toEqual([
      "/supernatural/material/leafBack",
      "/supernatural/material/leafFront",
      "/supernatural/material/margin",
    ]);
    expect(tripleById("/supernatural/light").label).toBe("light");
  });

  it("refuses incomplete, mismatched, mixed-convention, or open-bound triples", () => {
    const bark = tripleById("/material/bark");
    // Missing blue channel stays ungrouped
    expect(groupColorControls([bark.red, bark.green]).every(i => i.kind === "row")).toBe(true);
    // Mismatched units stay ungrouped
    const badBlue: Control = { ...bark.blue, row: { ...bark.blue.row, unit: "kg/m3" } };
    expect(groupColorControls([bark.red, bark.green, badBlue]).every(i => i.kind === "row")).toBe(true);
    // Non-color bounds stay ungrouped
    const outOfRange: Control[] = [bark.red, bark.green, bark.blue].map(c => ({
      ...c,
      row: { ...c.row, low: 100, high: 2000, unit: "kg/m3" },
    }));
    expect(groupColorControls(outOfRange).every(i => i.kind === "row")).toBe(true);
    // Mixed camelCase + nested segment paths are not siblings and must never group
    const mixed: Control[] = [
      { ...bark.red, id: "/material/fooRed", row: { ...bark.red.row, path: "/material/fooRed" } },
      { ...bark.green, id: "/material/foo/green", row: { ...bark.green.row, path: "/material/foo/green" } },
      { ...bark.blue, id: "/material/fooBlue", row: { ...bark.blue.row, path: "/material/fooBlue" } },
    ];
    expect(groupColorControls(mixed)).toHaveLength(3);
    expect(groupColorControls(mixed).every(i => i.kind === "row")).toBe(true);
    // Open lower bound (lowOpen: true) refuses 0 and must not group into a color picker
    const openLow: Control[] = [bark.red, bark.green, bark.blue].map(c => ({
      ...c,
      row: { ...c.row, lowOpen: true },
    }));
    expect(groupColorControls(openLow).every(i => i.kind === "row")).toBe(true);
  });
});

describe("HDR scene lighting decomposition & discovery", () => {
  it("groups all SceneRow color triples with HDR on sun/sky/haze and SDR on ground", () => {
    const items = groupSceneKeys(Object.keys(FULL_SCENE), FULL_SCENE);
    const colors = items.filter(i => i.kind === "color");
    expect(colors.map(c => [c.id, c.hdr, c.max])).toEqual([
      ["sun", true, 10],
      ["skyZenith", true, 10],
      ["skyHorizon", true, 10],
      ["ground", false, 1],
      ["groundDry", false, 1],
    ]);

    const withHaze = groupSceneKeys(["hazeRed", "hazeGreen", "hazeBlue", "hazeDistance"], {
      hazeRed: 0.7,
      hazeGreen: 0.75,
      hazeBlue: 0.85,
      hazeDistance: 500,
    });
    expect(withHaze[0]).toMatchObject({ kind: "color", id: "haze", hdr: true, max: 10 });
    expect(withHaze[1]).toEqual({ kind: "number", key: "hazeDistance" });

    // Dynamic HDR triple retains HDR classification when intensity drops below 1
    const hdrIds = new Set<string>();
    const fillHigh = groupSceneKeys(["fillRed", "fillGreen", "fillBlue"], {
      fillRed: 3, fillGreen: 2, fillBlue: 1,
    }, hdrIds);
    expect(fillHigh[0]).toMatchObject({ kind: "color", id: "fill", hdr: true, max: 10 });
    if (fillHigh[0].kind === "color" && fillHigh[0].hdr) hdrIds.add(fillHigh[0].id);

    const fillLow = groupSceneKeys(["fillRed", "fillGreen", "fillBlue"], {
      fillRed: 0.9, fillGreen: 0.6, fillBlue: 0.3,
    }, hdrIds);
    expect(fillLow[0]).toMatchObject({ kind: "color", id: "fill", hdr: true, max: 10 });
  });

  it("preserves HDR intensity > 1 when picking chromaticity and scales exact ratios", () => {
    const sun: Rgb = [3.064, 2.854, 2.374];
    const dec = decomposeHdr(sun);
    expect(dec.hdrActive).toBe(true);
    expect(dec.intensity).toBeCloseTo(3.064, 6);
    expect(dec.hex).toBe("#fff7e4");

    // Re-picking a hue preserves peak intensity 3.064 without clamping to 1
    const warm = applyHdrHex(sun, "#ff8833", 10)!;
    expect(Math.max(...warm)).toBeCloseTo(3.064, 5);
    expect(warm[0]).toBeGreaterThan(warm[1]);
    expect(warm[1]).toBeGreaterThan(warm[2]);

    // Scaling intensity doubles every channel with exact ratio
    const doubled = scaleHdrIntensity(sun, 6.128, [1, 1, 1], 10);
    expect(doubled[0]).toBeCloseTo(6.128, 6);
    expect(doubled[1]).toBeCloseTo(5.708, 6);
    expect(doubled[2]).toBeCloseTo(4.748, 6);

    // Scaling from zero uses remembered chromaticity
    const restored = scaleHdrIntensity([0, 0, 0], 2.0, sun, 10);
    expect(Math.max(...restored)).toBeCloseTo(2.0, 6);
    expect(restored[1] / restored[0]).toBeCloseTo(sun[1] / sun[0], 6);

    // Sub-1 sky triples apply picked linear color 1:1 without jumping
    const sky: Rgb = [0.11, 0.22, 0.56];
    expect(decomposeHdr(sky).hdrActive).toBe(false);
    const pickedSky = applyHdrHex(sky, "#224488", 10)!;
    expect(linearRgbToHex(pickedSky)).toBe("#224488");
  });
});

describe("signed offset triples (-1..1)", () => {
  it.each<[string, Rgb, "lighten" | "darken" | "tint"]>([
    ["silver-birch fissure (darken)", [-0.44, -0.44, -0.41], "darken"],
    ["laurelin margin (lighten)", [0.75, 0.52, 0.04], "lighten"],
    ["norway-spruce orientation (mixed)", [-0.014, 0.026, -0.0155], "tint"],
    ["oregon-white-oak orientation (mixed)", [-0.062, 0.009, -0.1535], "tint"],
  ])("round-trips %s preserving every channel sign and ratio", (_, rgb, expectedSign) => {
    const dec = decomposeOffset(rgb);
    expect(dec.sign).toBe(expectedSign);
    const back = applyOffsetHex(rgb, dec.hex)!;
    for (let i = 0; i < 3; i++) {
      expect(Math.sign(back[i])).toBe(Math.sign(rgb[i]));
      expect(back[i]).toBeCloseTo(rgb[i], 2);
    }
    // Scaling strength keeps exact channel ratios
    const half = scaleOffsetStrength(rgb, dec.strength * 0.5);
    for (let i = 0; i < 3; i++) expect(half[i]).toBeCloseTo(rgb[i] * 0.5, 6);

    // Inverting flips every channel sign cleanly
    const inv = invertOffset(rgb);
    for (let i = 0; i < 3; i++) expect(inv[i]).toBeCloseTo(-rgb[i], 8);
  });

  it("handles neutral zero cleanly and activates on color pick", () => {
    expect(decomposeOffset([0, 0, 0])).toEqual({ hex: "#808080", strength: 0, sign: "neutral" });
    expect(applyOffsetHex([-0.2, -0.1, -0.05], "#808080")).toEqual([0, 0, 0]);
    expect(applyOffsetHex([0, 0, 0], "#000000", 0.2)).toEqual([-0.2, -0.2, -0.2]);
    expect(invertOffset([0, -0.1, 0.2]).every(v => !Object.is(v, -0))).toBe(true);
  });
});

describe("optional overrides, atomic reset, and search", () => {
  it("reads inherited natural color, sets override atomically, and clears back to undefined", () => {
    const override = tripleById("/supernatural/material/leafFront");
    const beech = structuredClone(OPENING_PARAMS);
    expect(readTriple(override, beech.family).values).toBeUndefined();
    expect(readInheritedTriple(override, beech.family)).toEqual([
      readRow(beech.family, "/material/leafFrontRed"),
      readRow(beech.family, "/material/leafFrontGreen"),
      readRow(beech.family, "/material/leafFrontBlue"),
    ]);

    const setFamily = writeTriple(override, beech.family, [0.1, 0.25, 0.05]);
    expect(readTriple(override, setFamily).values).toEqual([0.1, 0.25, 0.05]);
    expect(tripleChanged(override, setFamily, beech.preset)).toBe(true);

    const cleared = writeTriple(override, setFamily, undefined);
    expect(readTriple(override, cleared).values).toBeUndefined();
    expect(tripleChanged(override, cleared, beech.preset)).toBe(false);
  });

  it("detects single-channel drift and resets all three channels atomically", () => {
    const leafFront = tripleById("/material/leafFront");
    const base = structuredClone(OPENING_PARAMS);
    expect(tripleChanged(leafFront, base.family, base.preset)).toBe(false);

    const singleChannelEdit = writeRow(base.family, "/material/leafFrontGreen", 0.42);
    expect(tripleChanged(leafFront, singleChannelEdit, base.preset)).toBe(true);

    const editedAll = writeTriple(leafFront, base.family, [0.3, 0.2, 0.1]);
    expect(tripleChanged(leafFront, editedAll, base.preset)).toBe(true);

    const restored = resetTriple(leafFront, editedAll, base.preset);
    expect(tripleChanged(leafFront, restored, base.preset)).toBe(false);
    expect(readTriple(leafFront, restored).values).toEqual(readTriple(leafFront, base.preset).values);
  });

  it("matches color pickers by label, color keyword, channel, path, unit, and meaning", () => {
    const items = controls(OPENING_PARAMS.preset).flatMap(g => groupColorControls(g.controls));
    const leaf = tripleById("/material/leafFront");
    const fissure = tripleById("/material/fissure");
    const light = tripleById("/supernatural/light");

    for (const query of ["leaf front", "color", "colour", "red", "green", "blue", "/material/leafFrontBlue", "reflectance", "upper face"]) {
      expect(matchesItem(leaf, query), `expected "${query}" to match leafFront`).toBe(true);
    }
    expect(matchesItem(fissure, "offset")).toBe(true);
    expect(matchesItem(fissure, "furrows")).toBe(true);
    expect(matchesItem(light, "emission")).toBe(true);

    const rhoMatches = items.filter(i => matchesItem(i, "rhoGreen"));
    expect(rhoMatches.map(i => i.id)).toEqual(["/traits/wood/rhoGreen"]);
  });
});

describe("rendered DOM guarantees (Studio, Dials, Lighting)", () => {
  const RGB_NUMBER_RE = /id="gd-[^"]*(?:Red|Green|Blue|\/red|\/green|\/blue)"[^>]*type="number"/i;

  it("renders unified Leaf color picker in Studio with zero RGB number inputs", () => {
    const html = render(createElement(Studio, { params: OPENING_PARAMS, setParams: () => {} }));
    expect(html).toContain('id="gd-/material/leafFront"');
    expect(html).toContain('type="color"');
    expect(html).toContain("Leaf color");
    expect(html).not.toContain("Red tint");
    expect(html).not.toContain("Green tint");
    expect(html).not.toContain("Blue tint");
    expect(html).not.toMatch(RGB_NUMBER_RE);
  });

  it("renders all 31 color pickers in Dials, preserves rhoGreen as number, and renders zero RGB number inputs", () => {
    const html = render(createElement(Dials, { params: OPENING_PARAMS, setParams: () => {} }));
    const numberIds = [...html.matchAll(/<input[^>]*id="gd-([^"]+)"[^>]*type="number"/g)].map(m => m[1]);
    const colorChannelNumberIds = numberIds.filter(
      id => /(?:Red|Green|Blue|\/red|\/green|\/blue)$/.test(id) && id !== "/traits/wood/rhoGreen",
    );
    expect(colorChannelNumberIds).toEqual([]);
    // European Beech has 28 explicit colours and three inherited overrides.
    expect(html.match(/class="cp-swatch"/g)).toHaveLength(28);
    expect(html.match(/class="cp-tag">Inherited</g)).toHaveLength(3);
    // rhoGreen stays an ordinary numeric dial
    expect(numberIds).toContain("/traits/wood/rhoGreen");
    // Collapsible help shows underlying wire paths
    expect(html).toContain("<code>/material/leafFrontRed</code>");
    expect(html).toContain("<code>/material/leafFrontGreen</code>");
    expect(html).toContain("<code>/material/leafFrontBlue</code>");
    expect(html).toContain("<code>/supernatural/light/red</code>");

    // Laurelin has all 3 supernatural material overrides set -> all 31 color swatches active
    const laurelin = presetToParams(PRESETS.find(p => p.id === "laurelin")!);
    const laurelinHtml = render(createElement(Dials, { params: laurelin, setParams: () => {} }));
    expect(laurelinHtml.match(/class="cp-swatch"/g)).toHaveLength(31);
    expect(laurelinHtml).not.toContain("Inherited");

    // Editing a color shows one changed indicator and Reset button
    const leaf = tripleById("/material/leafFront");
    const edited = { ...OPENING_PARAMS, family: writeTriple(leaf, OPENING_PARAMS.family, [0.2, 0.1, 0.05]) };
    const editedHtml = render(createElement(Dials, { params: edited, setParams: () => {} }));
    expect(editedHtml).toContain('aria-label="reset leaf front"');
    expect(editedHtml).toContain("1 changed");
  });

  it("renders 5 scene color pickers in Lighting with HDR intensity sliders and zero RGB number inputs", () => {
    const html = render(createElement(Lighting, { scene: FULL_SCENE, change: () => {} }));
    expect(html.match(/class="cp-swatch"/g)).toHaveLength(5);
    expect(html).toContain('id="gd-scene-sun"');
    expect(html).toContain('id="gd-scene-skyZenith"');
    expect(html).toContain('id="gd-scene-skyHorizon"');
    expect(html).toContain('id="gd-scene-ground"');
    expect(html).toContain('id="gd-scene-groundDry"');

    // Intensity sliders on HDR radiance lights only (sun, skyZenith, skyHorizon), NOT ground
    expect(html).toContain('aria-label="sun intensity"');
    expect(html).toContain('aria-label="sky zenith intensity"');
    expect(html).toContain('aria-label="sky horizon intensity"');
    expect(html).not.toContain('aria-label="ground intensity"');
    expect(html).not.toContain('aria-label="ground dry intensity"');

    // 26 total fields - 5*3 color channels = 11 scalar numeric inputs
    expect(html.match(/type="number"/g)).toHaveLength(11);
    expect(html).not.toMatch(/sun red|sky zenith red|ground red/i);
    expect(html).not.toContain('aria-label="reset sun"');

    // Changing a scene color relative to defaults displays its changed/reset button
    const editedScene: SceneRow = { ...FULL_SCENE, sunRed: 5.6, sunGreen: 2.6, sunBlue: 1.1 };
    const editedHtml = render(createElement(Lighting, { scene: editedScene, defaults: FULL_SCENE, change: () => {} }));
    expect(editedHtml).toContain('aria-label="reset sun"');
    expect(editedHtml).not.toContain('aria-label="reset ground"');
  });
});
