import { createElement } from "react";
import { renderToStaticMarkup as render } from "react-dom/server";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { loadModule, openTree } from "@telperion/render/module";
import { PRESETS, presetById } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { OPENING_PARAMS } from "@telperion/render/params";
import { writeRow } from "@telperion/render/rows";
import { blend, space } from "./tree-space";
import { Breadcrumbs, ShareButton } from "./Breadcrumbs";
import {
  DEFAULT_BLEND_IDS,
  DEFAULT_PAIR_IDS,
  DEFAULT_PRESET_ID,
  DEFAULT_STUDIO_SEED,
  applyBaselineRouteOverrides,
  buildBreadcrumbs,
  commitHistory,
  createHistorySync,
  decodeRoute,
  defaultAgeForPreset,
  diffTraitOverrides,
  documentTitleForRoute,
  encodeRoute,
  paramsFromTreeRoute,
  routeFromStudioState,
  shortSpeciesName,
  type BlendRoute,
  type HistoryLike,
  type TreeRoute,
  type TwoTreesRoute,
} from "./router";
import { fromRecipe, libraryTree, recipe } from "./trees";

// The core blends, in the renderer's module.
beforeAll(loadModule);

function parseEncoded(url: string) {
  const parsed = new URL(url, "https://telperion.test");
  return decodeRoute(parsed.pathname, parsed.search);
}

describe("Studio URL router encode/decode round-trips", () => {
  it("keeps gift URLs distinct from looks, Library entries, Blend and Two Trees", () => {
    const path = "/tree/gift/tree-123";
    const link = parseEncoded(path + "?tree=else&look=else&tab=scene&age=25&seed=44&wind=0.4");
    expect(link.warning).toBeNull();
    expect(link.route).toMatchObject({ mode: "tree", giftId: "tree-123", communityId: null, look: null });
    expect(encodeRoute(link.route)).toBe(path + "?tab=scene&age=25&seed=44&wind=0.4");
    expect(parseEncoded("/tree/gift").warning).toBeTruthy();
    expect(parseEncoded("/tree/gift/a%2Fb").warning).toBeTruthy();
    expect(parseEncoded("/tree/gift/tree-123/scene").warning).toBeTruthy();
    expect(parseEncoded("/blend?a=gift/tree-123").route).toMatchObject({ ids: DEFAULT_BLEND_IDS });
    expect(parseEncoded("/two-trees?left=gift/tree-123").route).toMatchObject({ pair: DEFAULT_PAIR_IDS });
  });

  it("omits defaults on single-tree routes for every shipped preset", () => {
    for (const preset of PRESETS) {
      const route: TreeRoute = {
        mode: "tree",
        presetId: preset.id,
        communityId: null,
        giftId: null,
        look: null,
        lookSpecies: null,
        tab: "Trees",
        seed: DEFAULT_STUDIO_SEED,
        age: preset.age,
        view: "whole",
        wind: 0,
        colliders: false,
        panelHidden: false,
        overrides: {},
      };
      const encoded = encodeRoute(route);
      expect(encoded).toBe(`/tree/${preset.id}`);
      const decoded = parseEncoded(encoded);
      expect(decoded.warning).toBeNull();
      expect(decoded.route).toEqual(route);
      expect(decoded.params.seed).toBe(DEFAULT_STUDIO_SEED);
      expect(decoded.params.family.age).toBe(preset.age);
    }
  });

  it("round-trips every panel slug and non-default specimen query parameters", () => {
    const panels = [
      ["Sculpt", "sculpt"],
      ["All Traits", "traits"],
      ["AI Fit", "fit"],
      ["Scene", "scene"],
    ] as const;

    for (const [tab, slug] of panels) {
      const route: TreeRoute = {
        mode: "tree",
        presetId: "japanese-maple",
        communityId: null,
        giftId: null,
        look: null,
        lookSpecies: null,
        tab,
        seed: 7,
        age: 80,
        view: "bare",
        wind: 0.35,
        colliders: true,
        panelHidden: true,
        overrides: { "/surface/flareRadius": "4.2" },
      };
      const encoded = encodeRoute(route);
      expect(encoded).toContain(`/tree/japanese-maple/${slug}?`);
      expect(encoded).toContain("age=80");
      expect(encoded).toContain("seed=7");
      expect(encoded).toContain("view=bare");
      expect(encoded).toContain("wind=0.35");
      expect(encoded).toContain("colliders=1");
      expect(encoded).toContain("panel=hidden");
      const decoded = parseEncoded(encoded);
      expect(decoded.warning).toBeNull();
      expect(decoded.route).toEqual(route);
      expect(decoded.params.family.age).toBe(80);
      expect(decoded.params.seed).toBe(7);
      expect(decoded.params.family.surface.flareRadius).toBe(4.2);
    }
  });

  it("omits default query params when explicitly supplied in an incoming URL", () => {
    const mapleAge = defaultAgeForPreset("japanese-maple");
    const decoded = decodeRoute(
      "/tree/japanese-maple",
      `?age=${mapleAge}&seed=${DEFAULT_STUDIO_SEED}&view=whole&wind=0&colliders=0`,
    );
    expect(decoded.warning).toBeNull();
    expect(encodeRoute(decoded.route)).toBe("/tree/japanese-maple");
  });

  it("round-trips 2-tree and 3-tree /blend routes with weights, colliders, and corners", () => {
    const defaultBlend: BlendRoute = {
      mode: "blend",
      ids: [...DEFAULT_BLEND_IDS],
      weights: [0.5, 0.5],
      seed: DEFAULT_STUDIO_SEED,
      wind: 0,
      colliders: false,
      panelHidden: false,
    };
    expect(encodeRoute(defaultBlend)).toBe("/blend");
    expect(parseEncoded("/blend").route).toEqual(defaultBlend);

    const customTwo: BlendRoute = {
      mode: "blend",
      ids: ["japanese-maple", "scots-pine", "silver-birch"],
      weights: [0.7, 0.3],
      seed: 19,
      wind: 0.2,
      colliders: true,
      panelHidden: false,
    };
    const encodedTwo = encodeRoute(customTwo);
    expect(encodedTwo).toBe("/blend?a=japanese-maple&b=scots-pine&w=0.7%2C0.3&seed=19&wind=0.2&colliders=1");
    const decodedTwo = parseEncoded(encodedTwo);
    expect(decodedTwo.warning).toBeNull();
    expect(decodedTwo.route).toEqual(customTwo);

    const customThree: BlendRoute = {
      mode: "blend",
      ids: ["oregon-white-oak", "norway-spruce", "yoshino-cherry"],
      weights: [0.25, 0.25, 0.5],
      seed: 1,
      wind: 0,
      colliders: false,
      panelHidden: false,
    };
    const encodedThree = encodeRoute(customThree);
    expect(encodedThree).toContain("/blend?");
    expect(encodedThree).toContain("c=yoshino-cherry");
    expect(encodedThree).toContain("w=0.25%2C0.25%2C0.5");
    const decodedThree = parseEncoded(encodedThree);
    expect(decodedThree.route).toEqual(customThree);
  });

  it("preserves Blend weight precision so interpolated age/traits do not drift on reload", () => {
    for (const rawW of ["0.9862,0.0138", "0.9861112,0.0138888"]) {
      const decoded = decodeRoute("/blend", `?b=scots-pine&w=${rawW}`);
      expect(decoded.route.mode).toBe("blend");
      if (decoded.route.mode !== "blend") return;
      const plane = space(["oregon-white-oak", "scots-pine"]);
      const original = blend(plane, decoded.route.weights, 1);
      const reloaded = parseEncoded(encodeRoute(decoded.route));
      expect(reloaded.route.mode).toBe("blend");
      if (reloaded.route.mode !== "blend") return;
      const roundTripped = blend(plane, reloaded.route.weights, 1);
      expect(roundTripped.family.age).toBe(original.family.age);
    }

    // Non-default weights near 0.5 are never silently dropped (including exact boundary shifts).
    const nearHalf = decodeRoute("/blend", "?w=0.5005,0.4995");
    expect(encodeRoute(nearHalf.route)).toContain("w=0.5005%2C0.4995");

    const willowNearHalf = decodeRoute("/blend", "?a=weeping-willow&w=0.4999999999,0.5000000001");
    expect(willowNearHalf.route.mode).toBe("blend");
    if (willowNearHalf.route.mode === "blend") {
      const encodedWillow = encodeRoute(willowNearHalf.route);
      expect(encodedWillow).toContain("w=0.4999999999%2C0.5000000001");
      const willowPlane = space(["weeping-willow", "norway-spruce"]);
      const origAge = blend(willowPlane, willowNearHalf.route.weights, 1).family.age;
      const reloadedWillow = parseEncoded(encodedWillow);
      expect(reloadedWillow.route.mode).toBe("blend");
      if (reloadedWillow.route.mode === "blend") {
        expect(blend(willowPlane, reloadedWillow.route.weights, 1).family.age).toBe(origAge);
      }
    }
  });

  it("carries a Library tree at a blend's corner through the link, and refuses anything else", () => {
    const elm = "3f2b9c1e-7a4d-4e8b-9c0f-5d6a7b8c9d0e";
    const route: BlendRoute = { mode: "blend", ids: [elm, "scots-pine", elm], weights: [0.5, 0.3, 0.2],
      seed: DEFAULT_STUDIO_SEED, wind: 0, colliders: false, panelHidden: false };
    const decoded = parseEncoded(encodeRoute(route));
    expect(decoded.warning).toBeNull();
    expect(decoded.route).toEqual(route);
    const trail = buildBreadcrumbs({ route, treeName: "Tree-Space Blend" });
    expect(trail.at(-1)).toMatchObject({ label: "Library tree · Pine · Library tree", current: true });
    // A token opens a preset, so a blend holding a Library tree offers none.
    expect(trail.at(-1)).not.toHaveProperty("speciesTokens");
    for (const bad of ["not-a-tree", "3F2B9C1E-7A4D-4E8B-9C0F-5D6A7B8C9D0E", elm + "x", "../" + elm, "<script>"]) {
      const refused = decodeRoute("/blend", "?" + new URLSearchParams({ a: bad }));
      expect(refused.warning, bad).toBe("Unknown tree preset: " + bad);
      expect(refused.route).toMatchObject({ ids: ["oregon-white-oak", "norway-spruce", "silver-birch"] });
    }
  });

  it("accepts /tree/<preset-id>/blend as Blend mode seeded with corner A", () => {
    const decoded = decodeRoute("/tree/scots-pine/blend", "?b=japanese-maple&w=0.6,0.4");
    expect(decoded.warning).toBeNull();
    expect(decoded.route).toEqual({
      mode: "blend",
      ids: ["scots-pine", "japanese-maple", "silver-birch"],
      weights: [0.6, 0.4],
      seed: DEFAULT_STUDIO_SEED,
      wind: 0,
      colliders: false,
      panelHidden: false,
    });
  });

  it("round-trips /two-trees default and custom left/right pairs", () => {
    const defaultPair: TwoTreesRoute = { mode: "two-trees", pair: [...DEFAULT_PAIR_IDS] };
    expect(encodeRoute(defaultPair)).toBe("/two-trees");
    expect(parseEncoded("/two-trees").route).toEqual(defaultPair);

    const customPair: TwoTreesRoute = {
      mode: "two-trees",
      pair: ["oregon-white-oak", "japanese-maple"],
    };
    const encoded = encodeRoute(customPair);
    expect(encoded).toBe("/two-trees?left=oregon-white-oak&right=japanese-maple");
    expect(parseEncoded(encoded).route).toEqual(customPair);
  });
});

describe("The explorer's addresses", () => {
  it("opens the sheet on the bare address, whatever a visit was tagged with, and a tree where one is asked for", () => {
    for (const search of ["", "?utm_source=letter"])
      expect(decodeRoute("/", search)).toMatchObject({ route: { mode: "explore", key: null }, warning: null });
    expect(encodeRoute(decodeRoute("/", "").route)).toBe("/");
    for (const search of ["?tree=norway-spruce", "?preset=scots-pine", "?age=40", "?seed=7", "?tab=scene"])
      expect(decodeRoute("/", search).route.mode).toBe("tree");
  });

  it("round-trips a find, with its age and seed where they differ", () => {
    for (const url of ["/find/o07", "/find/o24?age=30", "/find/1z141z3-ab12?seed=0&age=12"]) {
      const found = parseEncoded(url);
      expect(found.warning).toBeNull();
      expect(encodeRoute(found.route)).toBe(url);
    }
  });

  it("round-trips a mood, a walk from a tree and the sheets around it", () => {
    for (const url of ["/?mood=umbrellas", "/find/o07~ab3d~n02t~f41c-8", "/find/o07/like", "/find/o07~ab3d~s1f/like?keep=crown,bark",
      "/find/t_european-beech/side-by-side", "/find/r_c3BlY2llcz1i"]) {
      const found = parseEncoded(url);
      expect(found.warning).toBeNull();
      expect(decodeURIComponent(encodeRoute(found.route))).toBe(url);
    }
  });

  it("says so where no find can be meant", () => {
    for (const url of ["/find", "/find/o99", "/find/%20", "/find/zzzzzzz-ab12", "/find/o07/more"]) {
      const found = parseEncoded(url);
      expect(found.route).toMatchObject({ mode: "explore", key: null });
      expect(found.warning).toBe("There is no tree at this address");
    }
  });
});

describe("Backwards compatibility, community overrides, looks, and fallback handling", () => {
  it("opens older Ordinary links as the unlisted baseline tree and keeps them as they were", () => {
    expect(PRESETS.map(p => p.id)).not.toContain("ordinary");
    const ordinary = presetToParams(presetById("ordinary"));
    for (const [path, search] of [["/", "?species=ordinary"], ["/", "?preset=ordinary"], ["/tree/ordinary", ""]]) {
      const decoded = decodeRoute(path, search);
      expect(decoded.warning).toBeNull();
      expect(decoded.route.mode === "tree" && decoded.route.presetId).toBe("ordinary");
      expect(decoded.params.family).toEqual({ ...ordinary.family, skeleton: decoded.params.family.skeleton });
      expect(decoded.params.family.age).toBe(ordinary.family.age);
      // The page writes the address back from what it shows: still the Ordinary tree, not beech plus rows.
      const route = routeFromStudioState({
        params: decoded.params, tab: "Trees", view: "whole", wind: 0, colliders: false, panelHidden: false,
        giftId: null, communityId: null, look: null, explorerIds: [...DEFAULT_BLEND_IDS], explorerWeights: [0.5, 0.5], twoTreesPair: null,
      });
      expect(encodeRoute(route).split("?")[0]).toBe("/tree/ordinary");
      expect(route.mode === "tree" && route.overrides).toEqual({});
    }
    const legacy = decodeRoute("/", "?species=ordinary&age=12&seed=7&/traits/form/apicalControl=0.5");
    expect(legacy.warning).toBeNull();
    expect(legacy.params.family.age).toBe(12);
    expect(legacy.params.seed).toBe(7);
    expect(legacy.params.family.traits.form.apicalControl).toBe(0.5);
    // Ordinary is not offered where species are picked from a list.
    expect(decodeRoute("/two-trees", "?left=ordinary").warning).toBe("Unknown tree preset: ordinary");
    expect(decodeRoute("/blend", "?a=ordinary").warning).toBe("Unknown tree preset: ordinary");
  });

  it("preserves legacy ?preset, ?species, ?tree, ?community, ?look", () => {
    const fromPreset = decodeRoute("/", "?preset=scots-pine&age=90&seed=5");
    expect(fromPreset.warning).toBeNull();
    expect(encodeRoute(fromPreset.route)).toBe("/tree/scots-pine?age=90&seed=5");

    const fromSpecies = decodeRoute("/", "?species=oregon-white-oak");
    expect(fromSpecies.warning).toBeNull();
    expect(fromSpecies.params.seed).toBe(presetById("oregon-white-oak").skeleton.seed);

    const fromTree = decodeRoute("/", "?tree=abc-123");
    expect(fromTree.warning).toBeNull();
    expect(fromTree.route.mode === "tree" && fromTree.route.communityId).toBe("abc-123");
    expect(encodeRoute(fromTree.route, { seed: 1, age: 40 })).toBe("/?tree=abc-123");

    const fromCommunity = decodeRoute("/", "?community=comm-42&tab=sculpt");
    expect(fromCommunity.warning).toBeNull();
    expect(encodeRoute(fromCommunity.route, { seed: 1, age: 40 })).toBe("/?tree=comm-42&tab=sculpt");

    // Plain overlay ?look keeps its species, explicit seed, age, and trait overrides across canonicalization and reload.
    const fromLook = decodeRoute("/", "?look=oak-gold&species=oregon-white-oak&seed=1");
    expect(fromLook.warning).toBeNull();
    const encodedLook = encodeRoute(fromLook.route, { seed: 42, age: 40 });
    expect(encodedLook).toBe("/?look=oak-gold&species=oregon-white-oak&seed=1");
    const reloadedLook = parseEncoded(encodedLook);
    expect(reloadedLook.route.mode === "tree" && reloadedLook.route.look).toBe("oak-gold");
    expect(reloadedLook.route.mode === "tree" && reloadedLook.route.lookSpecies).toBe("oregon-white-oak");
    expect(reloadedLook.hasExplicitSeed).toBe(true);
    expect(reloadedLook.route.mode === "tree" && reloadedLook.route.seed).toBe(1);

    // Edited look preserves age and trait overrides relative to the opened look baseline.
    const lookBase = presetToParams(presetById("oregon-white-oak"));
    const editedLook = {
      ...lookBase,
      family: writeRow({ ...lookBase.family, age: 80 }, "/surface/flareRadius", 4.9),
    };
    const lookRoute = routeFromStudioState({
      params: editedLook,
      tab: "Sculpt",
      view: "whole",
      wind: 0,
      colliders: false,
      panelHidden: false,
      communityId: null,
      giftId: null,
      look: "oak-gold",
      lookSpecies: "oregon-white-oak",
      baselineFamily: lookBase.family,
      explorerIds: [...DEFAULT_BLEND_IDS],
      explorerWeights: [0.5, 0.5],
      twoTreesPair: null,
    });
    const editedLookUrl = encodeRoute(lookRoute, { seed: lookBase.seed, age: lookBase.family.age });
    expect(editedLookUrl).toContain("/?look=oak-gold&species=oregon-white-oak&tab=sculpt&age=80");
    expect(editedLookUrl).toContain("%2Fsurface%2FflareRadius=4.9");
    const decodedEditedLook = parseEncoded(editedLookUrl);
    expect(decodedEditedLook.route.mode).toBe("tree");
    if (decodedEditedLook.route.mode === "tree") {
      const appliedLook = applyBaselineRouteOverrides(lookBase, decodedEditedLook.route, {
        seed: decodedEditedLook.hasExplicitSeed,
        age: decodedEditedLook.hasExplicitAge,
      });
      expect(appliedLook.warning).toBeNull();
      expect(appliedLook.params.family.age).toBe(80);
      expect(appliedLook.params.family.surface.flareRadius).toBe(4.9);
    }
  });

  it("preserves and restores trait overrides, age, and seed on edited community trees", () => {
    const base = presetToParams(presetById("oregon-white-oak"));
    const libraryBaseline = {
      ...base,
      seed: 99,
      library: {
        id: "comm-9",
        name: "Community Oak",
        author: "@tester",
        licence: "CC0",
        provenance: { notes: "", sources: [], citations: {} },
      },
      preset: structuredClone(base.family),
    };
    const edited = {
      ...libraryBaseline,
      seed: 123,
      family: writeRow({ ...libraryBaseline.family, age: 80 }, "/surface/flareRadius", 4.6),
    };
    expect(diffTraitOverrides(edited, DEFAULT_PRESET_ID)).toEqual({ "/surface/flareRadius": "4.6" });

    const route = routeFromStudioState({
      params: edited,
      tab: "Sculpt",
      view: "whole",
      wind: 0,
      colliders: false,
      panelHidden: false,
      communityId: "comm-9",
      giftId: null,
      look: null,
      explorerIds: [...DEFAULT_BLEND_IDS],
      explorerWeights: [0.5, 0.5],
      twoTreesPair: null,
    });
    const url = encodeRoute(route, { seed: libraryBaseline.seed, age: libraryBaseline.family.age });
    expect(url).toContain("/?tree=comm-9");
    expect(url).toContain("tab=sculpt");
    expect(url).toContain("age=80");
    expect(url).toContain("seed=123");
    expect(url).toContain("%2Fsurface%2FflareRadius=4.6");

    const decoded = parseEncoded(url);
    expect(decoded.route.mode).toBe("tree");
    if (decoded.route.mode !== "tree") return;
    const restored = applyBaselineRouteOverrides(libraryBaseline, decoded.route, {
      seed: decoded.hasExplicitSeed,
      age: decoded.hasExplicitAge,
    });
    expect(restored.warning).toBeNull();
    expect(restored.params.seed).toBe(123);
    expect(restored.params.family.age).toBe(80);
    expect(restored.params.family.surface.flareRadius).toBe(4.6);

    // Traversing back to unedited /?tree=comm-9 restores baseline seed, age, and traits.
    const baseDecoded = parseEncoded("/?tree=comm-9");
    if (baseDecoded.route.mode !== "tree") return;
    const restoredBase = applyBaselineRouteOverrides(libraryBaseline, baseDecoded.route, {
      seed: baseDecoded.hasExplicitSeed,
      age: baseDecoded.hasExplicitAge,
    });
    expect(restoredBase.params.seed).toBe(99);
    expect(restoredBase.params.family.age).toBe(libraryBaseline.family.age);
    expect(restoredBase.params.family.surface.flareRadius).toBe(libraryBaseline.family.surface.flareRadius);
  });

  it("opens the Studio at /studio, with nothing to say about it", () => {
    for (const path of ["/studio", "/studio/"]) {
      const { route, params, warning } = decodeRoute(path, "");
      expect(warning).toBeNull();
      expect(route.mode === "tree" && route.presetId).toBe(DEFAULT_PRESET_ID);
      expect(params).toEqual(OPENING_PARAMS);
    }
    expect(decodeRoute("/studio/extra", "").warning).toContain("Unknown route");
  });

  it("falls back to default tree with a dismissible warning on unknown presets, nested routes, and invalid traits", () => {
    const badPreset = decodeRoute("/tree/unicorn-pine", "");
    expect(badPreset.warning).toContain("Unknown tree preset: unicorn-pine");
    expect(badPreset.route.mode === "tree" && badPreset.route.presetId).toBe(DEFAULT_PRESET_ID);
    expect(badPreset.params).toEqual(OPENING_PARAMS);

    for (const badUrl of [
      "/unknown/deep/path",
      "/tree",
      "/tree/japanese-maple/not-a-panel",
      "/tree/japanese-maple/__proto__",
      "/tree/japanese-maple/toString",
      "/tree/japanese-maple/sculpt/extra",
      "/blend/unrecognized",
      "/two-trees/extra",
    ]) {
      const res = decodeRoute(badUrl, "");
      expect(res.warning, badUrl).toContain("Unknown route");
      expect(res.route.mode, badUrl).toBe("tree");
      if (res.route.mode === "tree") {
        expect(res.route.presetId, badUrl).toBe(DEFAULT_PRESET_ID);
        expect(res.route.tab, badUrl).toBe("Trees");
      }
    }

    const protoQueryTab = decodeRoute("/tree/japanese-maple", "?tab=__proto__");
    expect(protoQueryTab.route.mode === "tree" && protoQueryTab.route.tab).toBe("Trees");

    const badTrait = decodeRoute("/tree/japanese-maple/sculpt", "?/missing=99");
    expect(badTrait.warning).toContain("Unknown trait");
    expect(badTrait.route.mode === "tree" && badTrait.route.presetId).toBe("japanese-maple");
    expect(badTrait.route.mode === "tree" && badTrait.route.overrides).toEqual({});

    const badBlend = decodeRoute("/blend", "?a=fake&w=bad");
    expect(badBlend.warning).toContain("Unknown tree preset: fake");
    expect(badBlend.route).toMatchObject({
      mode: "blend",
      ids: [...DEFAULT_BLEND_IDS],
      weights: [0.5, 0.5],
    });
    // Two finite weights whose sum is not finite divide to nothing at all.
    expect(decodeRoute("/blend", "?w=1e308,1e308").route).toMatchObject({ mode: "blend", weights: [0.5, 0.5] });
  });

  it("opens a link from before the plates' row had its new name", () => {
    const stretch = (rows: string) => {
      const { route, warning } = decodeRoute("/tree/scots-pine", "?/material/plateElongation=6" + rows);
      expect(warning).toBeNull();
      return route.mode === "tree" && paramsFromTreeRoute(route).family.material.plateStretch;
    };
    expect(stretch("&/material/exfoliation=0.5")).toBe(6);
    expect(stretch("")).toBe(presetById("scots-pine").material.plateStretch);
    for (const rows of ["=17", "=2&/material/plateStretch=2"])
      expect(decodeRoute("/tree/scots-pine", "?/material/plateElongation" + rows).warning).not.toBeNull();
  });

  it("opens a Saved Look from before the plates' row had its new name", () => {
    const look = (rows: string) => fromRecipe("?species=scots-pine" + rows).family.material.plateStretch;
    expect(look("&/material/plateElongation=6&/material/exfoliation=0.5")).toBe(6);
    expect(look("&/material/plateElongation=6")).toBe(presetById("scots-pine").material.plateStretch);
    for (const wrong of ["17", "long", ""]) expect(() => look("&/material/plateElongation=" + wrong)).toThrow("Invalid value");
    expect(() => look("&/material/plateElongation=17&/material/plateStretch=2")).toThrow("is now /material/plateStretch");
  });

  it("opens a link and a Saved Look that kept a trunk bare as a tree among neighbours", () => {
    const old = "?/traits/form/crownClearFrac=0.5&/traits/form/crownClearStrength=12&/traits/form/limbLift=0.1";
    const { route, warning } = decodeRoute("/tree/silver-birch", old);
    expect(warning).toBeNull();
    expect(route.mode === "tree" && paramsFromTreeRoute(route).family.traits.form.neighbourCloseness).toBeCloseTo(0.36);
    const look = (rows: string) => fromRecipe("?species=silver-birch" + rows).family.traits.form.neighbourCloseness;
    expect(look("&" + old.slice(1))).toBeCloseTo(0.36);
    expect(look("&/traits/form/limbLift=0.1")).toBe(presetById("silver-birch").traits.form.neighbourCloseness);
    // A link holds what differs from its species: the other half is what that one had.
    const pine = (rows: string) => fromRecipe("?species=scots-pine&/traits/form/crownClear" + rows).family.traits.form.neighbourCloseness;
    expect(pine("Strength=0")).toBeCloseTo(0.688 ** 2 * 0.6);
    expect(pine("Frac=0.5")).toBeCloseTo(0.36);
    expect(() => look("&/traits/form/crownClearFrac=0.9")).toThrow("Unknown trait /traits/form/crownClearFrac");
  });

  it("completes an older link to a Library tree with what that tree was published with", async () => {
    const family = structuredClone(presetToParams(presetById("silver-birch")).family) as { traits: { form: Record<string, unknown> } };
    delete family.traits.form.neighbourCloseness;
    Object.assign(family.traits.form, { crownClearFrac: 0.5, crownClearStrength: 12 });
    const { seed, age } = { seed: presetById("silver-birch").skeleton.seed, age: presetById("silver-birch").age };
    vi.stubGlobal("fetch", async () => Response.json({ family_json: family, seed, age, common_name: "Old birch" }));
    const { params } = await libraryTree("?tree=comm-9", new AbortController().signal, (async () => ({ buildMs: 0 })) as never)
      .finally(() => vi.unstubAllGlobals());
    const opened = (rows: string) => {
      const { route, hasExplicitSeed, hasExplicitAge } = parseEncoded("/?tree=comm-9" + rows);
      if (route.mode !== "tree") throw Error("No tree");
      const { params: tree, warning } = applyBaselineRouteOverrides(params, route, { seed: hasExplicitSeed, age: hasExplicitAge });
      expect(warning).toBeNull();
      return tree.family.traits.form.neighbourCloseness;
    };
    expect(opened("")).toBeCloseTo(0.36);
    expect(opened("&/traits/form/crownClearStrength=0")).toBeCloseTo(0.15);
    expect(opened("&/traits/form/crownClearFrac=0.25")).toBeCloseTo(0.09);
  });

  it("reads an old link's lobes beside those its Library tree was published with", async () => {
    const saved = structuredClone(presetToParams(presetById("japanese-maple")).family) as { element: Record<string, unknown> };
    Object.assign(saved.element, { lobeDepth: 0.8 });
    delete saved.element.mainVeins;
    delete saved.element.lobeBluntness;
    const { seed, age } = { seed: presetById("japanese-maple").skeleton.seed, age: presetById("japanese-maple").age };
    vi.stubGlobal("fetch", async () => Response.json({ family_json: saved, seed, age, common_name: "Old maple" }));
    const { params } = await libraryTree("?tree=comm-9", new AbortController().signal, (async () => ({ buildMs: 0 })) as never)
      .finally(() => vi.unstubAllGlobals());
    expect(params.family.element.lobeDepth).toBe(1);
    const { route } = parseEncoded("/?tree=comm-9&/element/palmate=0");
    if (route.mode !== "tree") throw Error("No tree");
    const { params: tree, warning } = applyBaselineRouteOverrides(params, route, { seed: false, age: false });
    expect(warning).toBeNull();
    Object.assign(saved.element, { palmate: 0 });
    expect(tree.family.element).toEqual(openTree(saved).element);
  });

  it("reads the old shedding row as far as the bark's curl let it show", () => {
    const shed = (rows: string) => fromRecipe("?species=scots-pine&/material/exfoliation=0.5" + rows).family.material.barkShedding;
    expect([0, 0.04, 0.5, 1].map(curl => shed("&/material/peelCurl=" + curl))).toEqual([0, 0, 0.25, 0.5]);
    const { route, warning } = decodeRoute("/tree/scots-pine", "?/material/exfoliation=0.5&/material/peelCurl=0.5");
    expect(warning).toBeNull();
    expect(route.mode === "tree" && paramsFromTreeRoute(route).family.material.barkShedding).toBe(0.25);
    expect(() => shed("&/material/barkShedding=0.5")).toThrow("is now /material/barkShedding");
    expect(() => fromRecipe("?species=scots-pine&/material/exfoliation=2")).toThrow("Invalid value");
  });

  it("opens a link from before lobes had main veins with the leaf it had, and a new one as written", () => {
    const leaf = (rows: string) => {
      const { palmate, lobeCount, lobeDepth, lobeBluntness, mainVeins } = fromRecipe("?species=ordinary" + rows).family.element;
      return [palmate, lobeCount, lobeDepth, lobeBluntness, mainVeins];
    };
    expect(leaf("&/element/lobeCount=5&/element/lobeDepth=0.6")).toEqual([0, 5, 0.6, 1, 7]);
    expect(leaf("&/element/palmate=1")).toEqual([1, 0, 1, 0, 7]);
    expect(leaf("&/element/palmate=1&/element/lobeCount=3&/element/lobeDepth=0.3")).toEqual([1, 3, 1, 0, 7]);
    expect(leaf("&/element/palmate=0.75&/element/lobeCount=3&/element/lobeDepth=0.5")).toEqual([0.75, 3, 0.75, 0, 7]);
    expect(() => leaf("&/element/palmate=2")).toThrow("Invalid value");
    // One made now says what its veins are, so nothing is read into it.
    const base = presetToParams(presetById("ordinary"));
    for (const rows of [{ palmate: 1, lobeDepth: 0.4 }, { lobeCount: 5, lobeDepth: 0.6 }]) {
      const params = { ...base, family: { ...base.family, element: { ...base.family.element, ...rows } } };
      expect(fromRecipe(recipe(params)).family.element).toEqual(params.family.element);
      expect(diffTraitOverrides(params, "ordinary")).toHaveProperty("/element/mainVeins", "7");
    }
  });

  it("refuses an old link's lobes that were never a leaf, and does not put them right", () => {
    for (const rows of ["lobeCount=-1", "lobeCount=2.5", "lobeCount=65", "lobeCount=", "lobeDepth=", "lobeDepth=1.5", "lobeDepth=deep", "palmate="])
      for (const species of ["ordinary", "japanese-maple"])
        expect(() => fromRecipe(`?species=${species}&/element/palmate=1&/element/${rows}`), rows).toThrow("Invalid value");
  });

  it("reads an old link to any lobed tree as the engine reads that tree saved then", () => {
    const were: Record<string, object> = { "japanese-maple": { lobeDepth: 0.96 } };
    const lobed = PRESETS.filter(tree => tree.element.lobeCount > 0 || tree.element.palmate > 0);
    expect(lobed.length).toBeGreaterThan(2);
    const links = [{ palmate: 0 }, { palmate: 1 }, { palmate: 0.7 }, { lobeCount: 0 }, { lobeCount: 3 }, { lobeDepth: 0 }, { lobeDepth: 0.5 },
      { palmate: 1, lobeCount: 0 }, { palmate: 0, lobeDepth: 0.3 }, { palmate: 0.6, lobeCount: 5, lobeDepth: 0.4 }];
    for (const tree of lobed) for (const rows of links) {
      const old = structuredClone(presetToParams(tree).family) as { element: Partial<typeof tree.element> };
      Object.assign(old.element, were[tree.id], rows);
      delete old.element.mainVeins;
      delete old.element.lobeBluntness;
      const query = Object.entries(rows).map(([row, value]) => `&/element/${row}=${value}`).join("");
      expect(fromRecipe(`?species=${tree.id}` + query).family.element, tree.id + query).toEqual(openTree(old).element);
    }
  });

  it("reads an old link's lobes as the engine reads an old saved tree's", () => {
    const { family } = presetToParams(presetById("ordinary"));
    for (const palmate of [0, 0.3, 0.5, 0.62, 0.75, 0.9, 1]) for (const lobeCount of [0, 3]) for (const lobeDepth of [0, 0.3, 1]) {
      const old = structuredClone(family) as { element: Partial<typeof family.element> };
      Object.assign(old.element, { palmate, lobeCount, lobeDepth });
      delete old.element.mainVeins;
      delete old.element.lobeBluntness;
      const link = fromRecipe(`?species=ordinary&/element/palmate=${palmate}&/element/lobeCount=${lobeCount}&/element/lobeDepth=${lobeDepth}`);
      expect(link.family.element, `${palmate} ${lobeCount} ${lobeDepth}`).toEqual(openTree(old).element);
    }
  });

  it("takes a stated lobe bluntness as written, in a link as in a file, and refuses a wrong one", () => {
    const { family } = presetToParams(presetById("ordinary"));
    const both = (rows: Record<string, number>) => {
      const file = structuredClone(family) as { element: Partial<typeof family.element> };
      Object.assign(file.element, rows);
      delete file.element.mainVeins;
      const query = Object.entries(rows).map(([row, value]) => `&/element/${row}=${value}`).join("");
      return [() => fromRecipe("?species=ordinary" + query).family.element, () => openTree(file).element];
    };
    for (const lobes of [{ palmate: 1 }, { lobeCount: 5, lobeDepth: 0.6 }]) {
      const [link, file] = both({ ...lobes, lobeBluntness: 0.4 });
      expect(link()).toMatchObject({ ...lobes, lobeBluntness: 0.4, mainVeins: 7 });
      expect(link()).toEqual(file());
      for (const read of both({ ...lobes, lobeBluntness: 2 })) expect(read).toThrow();
    }
  });

  it("extracts trait overrides from live edited Studio state", () => {
    const base = { ...presetToParams(presetById("oregon-white-oak")), seed: 1 };
    const edited = { ...base, family: writeRow(base.family, "/surface/flareRadius", 4.5) };
    const route = routeFromStudioState({
      params: edited,
      tab: "Sculpt",
      view: "leaf",
      wind: 0.4,
      colliders: true,
      panelHidden: false,
      communityId: null,
      giftId: null,
      look: null,
      explorerIds: [...DEFAULT_BLEND_IDS],
      explorerWeights: [0.5, 0.5],
      twoTreesPair: null,
    });
    const url = encodeRoute(route);
    expect(url).toContain("/tree/oregon-white-oak/sculpt?");
    expect(url).toContain("view=leaf");
    expect(url).toContain("wind=0.4");
    expect(url).toContain("colliders=1");
    expect(url).toContain("%2Fsurface%2FflareRadius=4.5");
  });
});

describe("History pushState vs replaceState rules", () => {
  function mockHistory(initial = "/") {
    let current = initial;
    const calls: { kind: "push" | "replace"; url: string }[] = [];
    const history: HistoryLike = {
      pushState(_data, _unused, url) {
        current = String(url);
        calls.push({ kind: "push", url: current });
      },
      replaceState(_data, _unused, url) {
        current = String(url);
        calls.push({ kind: "replace", url: current });
      },
    };
    return { history, calls, current: () => current };
  }

  it("is idempotent when target URL matches current URL", () => {
    const mock = mockHistory("/tree/japanese-maple");
    expect(commitHistory(mock.history, mock.current(), "/tree/japanese-maple", "push")).toBe(false);
    expect(mock.calls).toHaveLength(0);
  });

  it("flushes pending debounced replaceState before a discrete pushState so Back restores scrubbed edits", () => {
    vi.useFakeTimers();
    try {
      const mock = mockHistory("/tree/european-beech");
      const sync = createHistorySync(mock.history, mock.current, 150);

      // Continuous slider scrub: 3 rapid replace commits collapse into 1 replaceState.
      sync.commit("/tree/european-beech?age=45", "replace");
      sync.commit("/tree/european-beech?age=50", "replace");
      sync.commit("/tree/european-beech?age=60", "replace");
      expect(mock.calls).toHaveLength(0);

      vi.advanceTimersByTime(150);
      expect(mock.calls).toEqual([{ kind: "replace", url: "/tree/european-beech?age=60" }]);

      // Scrub age to 65 and switch species within debounce window: flush 65 first, then push destination.
      sync.commit("/tree/european-beech?age=65", "replace");
      sync.commit("/tree/japanese-maple", "push");
      vi.advanceTimersByTime(200);
      expect(mock.calls).toEqual([
        { kind: "replace", url: "/tree/european-beech?age=60" },
        { kind: "replace", url: "/tree/european-beech?age=65" },
        { kind: "push", url: "/tree/japanese-maple" },
      ]);

      // Flush writes a pending replace immediately (e.g., before Share copy).
      sync.commit("/tree/japanese-maple?wind=0.5", "replace");
      sync.flush();
      expect(mock.calls.at(-1)).toEqual({ kind: "replace", url: "/tree/japanese-maple?wind=0.5" });

      // Cancel drops a pending replace (e.g., on popstate).
      sync.commit("/tree/japanese-maple?wind=0.8", "replace");
      sync.cancel();
      vi.advanceTimersByTime(200);
      expect(mock.calls.at(-1)).toEqual({ kind: "replace", url: "/tree/japanese-maple?wind=0.5" });
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("Breadcrumbs and document titles", () => {
  it("builds trails for single-tree, sub-tabs, 2/3-tree Blend, and Two Trees", () => {
    const oakTrees = decodeRoute("/tree/oregon-white-oak", "").route;
    const treesTrail = buildBreadcrumbs({ route: oakTrees, treeName: "Oregon white oak" });
    expect(treesTrail.map((c) => c.label)).toEqual(["Studio", "Oregon white oak"]);
    expect(treesTrail[1].current).toBe(true);
    expect(documentTitleForRoute(oakTrees, "Oregon white oak")).toBe("Oregon white oak · Telperion Tree Studio");

    const oakSculpt = decodeRoute("/tree/oregon-white-oak/sculpt", "").route;
    const sculptTrail = buildBreadcrumbs({ route: oakSculpt, treeName: "Oregon white oak" });
    expect(sculptTrail.map((c) => c.label)).toEqual(["Studio", "Oregon white oak", "Sculpt"]);
    expect(sculptTrail[1].action).toEqual({ kind: "trees-tab" });
    expect(sculptTrail[2].current).toBe(true);
    expect(documentTitleForRoute(oakSculpt, "Oregon white oak")).toBe("Oregon white oak · Sculpt · Telperion");

    const blendThree = decodeRoute("/blend", "?c=silver-birch&w=0.33,0.33,0.34").route;
    const blendTrail = buildBreadcrumbs({ route: blendThree, treeName: "Tree-Space Blend" });
    expect(blendTrail.map((c) => c.label)).toEqual(["Studio", "Blend", "Oak · Spruce · Birch"]);
    expect(blendTrail[2].speciesTokens?.map((t) => t.presetId)).toEqual([
      "oregon-white-oak",
      "norway-spruce",
      "silver-birch",
    ]);

    const pair = decodeRoute("/two-trees", "").route;
    const pairTrail = buildBreadcrumbs({ route: pair, treeName: "Two Trees" });
    expect(pairTrail.map((c) => c.label)).toEqual(["Studio", "Two Trees"]);
    expect(shortSpeciesName("japanese-maple")).toBe("Maple");
  });

  it("renders accessible Breadcrumbs and ShareButton markup", () => {
    const blendThree = decodeRoute("/blend", "?c=silver-birch&w=0.33,0.33,0.34").route;
    const html = render(
      createElement(Breadcrumbs, {
        items: buildBreadcrumbs({ route: blendThree, treeName: "Tree-Space Blend" }),
        onAction: () => {},
      }),
    );
    expect(html).toContain('aria-label="Breadcrumb"');
    expect(html).toContain("Studio");
    expect(html).toContain("Blend");
    expect(html).toContain("Oak");
    expect(html).toContain("Spruce");
    expect(html).toContain("Birch");

    const shareHtml = render(createElement(ShareButton, {}));
    expect(shareHtml).toContain("Share");
    expect(shareHtml).toContain('aria-label="Share link"');
  });
});

it("opens the catalogue within Explore without taking over existing tree links", () => {
  const opened = decodeRoute("/", "?known").route;
  expect(opened).toMatchObject({ mode: "explore", catalogue: "known" });
  expect(encodeRoute(opened)).toBe("/?known");
  expect(encodeRoute(decodeRoute("/", "?claimed").route)).toBe("/?claimed");
  for (const scope of ["known", "new"]) {
    const address = "/?" + scope + "&mood=umbrellas";
    expect(encodeRoute(decodeRoute("/", address.slice(1)).route)).toBe(address);
  }
  expect(decodeRoute("/", "?known&species=silver-birch").route).toMatchObject({ mode: "tree", presetId: "silver-birch" });
  for (const path of ["/find/o44", "/find/t_silver-birch", "/find/o44/like", "/find/o44/side-by-side"]) {
    expect(encodeRoute(decodeRoute(path, "").route)).toBe(path);
  }
});
