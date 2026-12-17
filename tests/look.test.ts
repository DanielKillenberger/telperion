import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { presetById, type Family } from "telperion";

import { presetToParams, toFamily } from "@telperion/render/family";
import { fetchLook, open, showing } from "@telperion/render/look";
import { writeRow } from "@telperion/render/rows";

// Captured from the retired runner so the harness still has to reproduce
// both families core produced from the same overlay.
const body = JSON.parse(readFileSync("tests/fixtures/beech-look.json", "utf8"));

describe("a runner's look", () => {
  it("draws the family core builds for headless --family, and says where it comes from", () => {
    const opened = open("european-beech", body, null);
    // headless sets the seed it is given over the family, as the seed box does.
    const atSeed = (family: unknown) => writeRow(family as Family, "/skeleton/seed", 1);
    expect(toFamily(opened.look)).toEqual(atSeed(body.family));
    expect(toFamily(opened.shipped)).toEqual(atSeed(body.preset_family));
    expect(opened.source).toMatchObject({ revision: 1, round: 2, label: "bundle@0.5", kept: 1 });
    expect(opened.source?.run).toMatch(/run$/);
  });

  it("takes the run's fixed seed, and says which tree the dials hold", () => {
    const opened = open("beech", { ...body, seed: 17 }, null);
    expect([opened.look.seed, opened.shipped.seed]).toEqual([17, 17]);
    expect(showing(opened, { ...opened.look, seed: 3 })).toBe("look");
    expect(showing(opened, { ...opened.shipped, seed: 3 })).toBe("shipped");
    const moved = writeRow(opened.look.family, "/canopy/surfaceContact", 0.2);
    expect(showing(opened, { ...opened.look, family: moved })).toBeNull();
    expect(showing(opened, presetToParams(presetById("norway-spruce")))).toBeNull();
  });

  it("is refused, by the path, where the harness's family would differ from core's", () => {
    const family = structuredClone(body.family) as { radii: { trunkRadius: number } };
    family.radii.trunkRadius += 0.001;
    expect(() => open("beech", { ...body, family }, null)).toThrow("look beech: the harness's family differs from core's at /radii/trunkRadius");
    expect(() => open("beech", body, "ordinary")).toThrow("look beech: is laid over european-beech, not ordinary");
  });
});

describe("a plain overlay", () => {
  it("is laid over the shipped preset ?species names", () => {
    const opened = open("candidate", { canopy: { surfaceContact: 0.5 }, traits: { form: { apicalControl: 0.3 } } }, "oregon-white-oak");
    const oak = presetById("oregon-white-oak");
    expect(opened.source).toBeNull();
    expect(opened.shipped).toEqual(presetToParams(oak));
    expect(toFamily(opened.look)).toEqual({
      ...toFamily(opened.shipped),
      canopy: { ...oak.canopy, surfaceContact: 0.5 },
      traits: { ...oak.traits, form: { ...oak.traits.form, apicalControl: 0.3 } },
    });
  });

  it.each([
    [{ skeleton: { habit: { apicalDominance: 1 } } }, "oregon-white-oak", "the overlay path /skeleton/habit is not a row"],
    [{ skeleton: 3 }, "oregon-white-oak", "the overlay path /skeleton is not a row"],
    [{ canopy: { surfaceContact: { x: 1 } } }, "oregon-white-oak", "the overlay path /canopy/surfaceContact is not a row"],
    [{ canopy: { surfaceContact: 0.5 } }, null, "a plain overlay needs ?species=<preset> as its base"],
    [{ canopy: { surfaceContact: 0.5 } }, "no-such-tree", "Unknown tree preset: no-such-tree"],
  ])("%j over %s is refused, naming %s", (body, species, says) => {
    expect(() => open("candidate", body, species)).toThrow(`look candidate: ${says}`);
  });
});

describe("fetchLook", () => {
  it("opens a served look, and names the file the dev server does not have or a name that is no look's", async () => {
    const answers = [new Response("", { status: 404 }), new Response("<!doctype html>", { headers: { "content-type": "text/html" } })];
    for (const answer of answers) {
      const missing = (async () => answer) as typeof fetch;
      await expect(fetchLook("gone", null, missing)).rejects.toThrow("look gone: the dev server has no /apps/studio/looks/gone.json");
    }
    await expect(fetchLook("../secret", null, fetch)).rejects.toThrow("look ../secret: a look is named");
    const served = (async () => Response.json({ canopy: { surfaceContact: 0.5 } })) as typeof fetch;
    await expect(fetchLook("candidate", "ordinary", served)).resolves.toMatchObject({ name: "candidate", preset: "ordinary" });
  });
});
