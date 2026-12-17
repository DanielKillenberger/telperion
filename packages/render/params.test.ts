import { describe, expect, it } from "vitest";

import { DEFAULT_PARAMS, OPENING_PARAMS, SEED_MAX, normalizeAge, normalizeSeed } from "./params";

describe("normalizeSeed", () => {
  it.each([
    ["0", 0],
    ["1", 1],
    ["4294967295", SEED_MAX],
  ])("accepts %s as a seed", (raw, expected) => {
    expect(normalizeSeed(raw)).toBe(expected);
  });

  it.each([
    ["", "empty"],
    [" 12", "leading space"],
    ["12 ", "trailing space"],
    ["1e3", "exponent"],
    ["0x4", "hex"],
    ["-1", "negative"],
    ["1.5", "fractional"],
    ["4294967296", "above uint32"],
    ["99999999999", "longer than ten digits"],
    ["seed", "not a number"],
  ])("rejects %s (%s)", (raw) => {
    expect(normalizeSeed(raw)).toBeNull();
  });
});

describe("normalizeAge", () => {
  it("takes whole years from one", () => {
    expect(normalizeAge("1")).toBe(1);
    expect(normalizeAge("80")).toBe(80);
  });

  it.each(["", "0", "-4", "40.5", "4e1", " 40", "age"])("rejects %j", (raw) => {
    expect(normalizeAge(raw)).toBeNull();
  });
});

describe("the opening tree", () => {
  it("is the closed-loop beech at 40 (fn-198 host decision 5, fn-385)", () => {
    expect(OPENING_PARAMS.family.age).toBe(40);
    expect(OPENING_PARAMS.family.traits).toBeDefined();
  });
});

describe("carried native controls", () => {
  it("keeps the Ordinary baseline natural and every carried trait a number", () => {
    expect(DEFAULT_PARAMS.family.skeleton.bias.supernatural).toEqual({
      enabled: false,
      writheAmplitude: 0,
      writheWavelength: 0.45,
      spiralRate: 0,
      maxWritheMagnitude: 0.9,
    });
    expect(DEFAULT_PARAMS.family.skeleton.twigs.twig).toEqual({
      diameter: 0.005,
      internodeLength: 0.02,
      stationsPerInternode: 1,
    });
    expect(DEFAULT_PARAMS.family.radii).toEqual({ trunkRadius: 0.02 });
    // Retired legacy scaffold groups and shellDepth are gone from the wire.
    expect(DEFAULT_PARAMS.family).not.toHaveProperty("shellDepth");
    expect(DEFAULT_PARAMS.family.skeleton).not.toHaveProperty("habit");
    expect(DEFAULT_PARAMS.family.skeleton).not.toHaveProperty("envelope");
    expect(DEFAULT_PARAMS.family.skeleton).not.toHaveProperty("growth");
    // The leaf and the way it sits on its shoot are rows as well.
    expect(DEFAULT_PARAMS.family.element).toMatchObject({ lobeCount: 0, lobeDepth: 0, sectionRoundness: 0 });
    expect(DEFAULT_PARAMS.family.canopy).toMatchObject({ forwardLean: 0, leanRise: 0, surfaceContact: 0 });
    // So is the gap between limb systems, neutral at none.
    expect(DEFAULT_PARAMS.family.canopy).toMatchObject({ limbClumping: 0 });
    expect(DEFAULT_PARAMS.family.element).not.toHaveProperty("anatomy");
    expect(DEFAULT_PARAMS.family.canopy).not.toHaveProperty("attachment");
  });
});
