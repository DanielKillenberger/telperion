import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { TreeEngine } from "telperion";
import { validateFamily } from "../../library/schema";
import { family } from "../../tests/fixtures/library-env";
import saved from "../../tests/fixtures/library-50684d316464c391.json";
import { hydrate } from "../../library/hydrate";

describe("hydrate", () => {
  it("clones and strips all 76 known retired keys without mutating the input", () => {
    const legacy = structuredClone(family) as unknown as Record<string, unknown>;
    legacy.shellDepth = 0.2;
    (legacy.canopy as Record<string, unknown>).divergence = 180;
    const sk = legacy.skeleton as Record<string, unknown>;
    sk.attractors = 400;
    sk.samplingAttemptsPerAttractor = 20;
    sk.step = 0.25;
    sk.habit = {
      reachProbeSteps: 6, apicalDominance: 0.7, whorlStrength: 0.2, leaderInternode: 0.4,
      lateralsPerStation: 2, lateralPitch: 45, pitchVariation: 10, pitchByHeight: 0,
      raggedReach: 0, risePrimary: 0, riseSecondary: 0, crookedness: 0.1,
      lateralSpacing: 0.5, lateralLengthRatio: 0.5, lateralOrders: 2, attractorWeight: 0.3,
      twigTipTaper: 0.5, sheddingThreshold: 0.1, codominance: 0, forkHeight: 0.5,
      forkHeightSpread: 0.1, forkWays: 2, forkDivergence: 35, forkLean: 10, forkLeanSpread: 5,
    };
    sk.envelope = {
      height: 15, crownBase: 0.2, spread: 0.6, fullness: 0.7, shoulder: 0.5,
      irregularity: 0.1, lobeScale: 0.2,
    };
    sk.growth = {
      influenceRadius: 1.5, killDistance: 0.3, stepDistance: 0.2, trunkHeight: 2.0,
      maxNodes: 5000, maxTurnPerStep: 30,
    };
    const bias = sk.bias as Record<string, unknown>;
    bias.gravitropism = 0.1;
    bias.lean = { x: 0, y: 0, z: 0 };
    const twigs = sk.twigs as Record<string, unknown>;
    for (const k of [
      "lengthRatio", "ratioPower", "internodeFactor", "maxInternodes", "laterals", "generations",
      "limbRadius", "reach", "angle", "angleVariation", "vigourVariation", "divergence", "hang",
      "pendulousLength", "pendulousRadius", "curtainSeparation", "sag", "pendulousVariation",
      "curtainDrop", "curtainClearance", "maxDroop", "curtainStepClearance",
    ]) twigs[k] = 1;
    const twig = twigs.twig as Record<string, unknown>;
    twig.length = 0.3;
    twig.bearingDiameter = 0.01;
    const radii = legacy.radii as Record<string, unknown>;
    for (const k of [
      "forkExponent", "lengthTaper", "maxTaperExponent", "lateralShare", "forkBalance",
      "girthHold", "girthFall",
    ]) radii[k] = 1;
    const surface = legacy.surface as Record<string, unknown>;
    delete surface.cambialFluting;
    delete surface.spiralGrain;

    const snapshot = structuredClone(legacy);
    // Unhydrated legacy submission must be refused by validateFamily.
    expect(() => validateFamily(legacy)).toThrow();

    const hydrated = hydrate(legacy as unknown as typeof family);
    // Caller input was not mutated.
    expect(legacy).toEqual(snapshot);
    // Hydrated copy passes strict validation and preserves live fields.
    expect(() => validateFamily(hydrated)).not.toThrow();
    expect(hydrated.skeleton.seed).toBe(family.skeleton.seed);
    expect(hydrated.skeleton.bias.supernatural).toEqual(family.skeleton.bias.supernatural);
    expect(hydrated.skeleton.twigs.twig).toEqual(family.skeleton.twigs.twig);
    expect(hydrated.radii.trunkRadius).toBe(family.radii.trunkRadius);
    expect(hydrated.surface.cambialFluting).toBe(0);
    expect(hydrated.surface.spiralGrain).toBe(0);
    expect(hydrated.canopy).toEqual(family.canopy);
  });

  it("gives an older family the stalk its stamens drew", () => {
    const older = structuredClone(family);
    Reflect.deleteProperty(older.bloom, "pedicelWidth");
    older.bloom.stamenWidth = 0.0004;
    older.supernatural.bloom = { ...older.supernatural.bloom, stamenWidth: 0.0018 };
    for (const [enabled, width] of [[true, 0.0018], [false, 0.0004]] as const) {
      older.supernatural.enabled = enabled;
      expect(hydrate(older).bloom.pedicelWidth).toBe(width);
    }
  });

  it("gives an older family's stalks the shoot's colour", () => {
    const older = structuredClone(family);
    for (const row of ["stalkRed", "stalkShare", "cupRed"]) Reflect.deleteProperty(older.material, row);
    expect(hydrate(older).material).toMatchObject({ stalkRed: 0.24, stalkShare: 0, cupRed: 0.26 });
    Reflect.set(older.material, "stalkShare", null);
    expect(hydrate(older).material.stalkShare).toBeNull();
  });

  it("keeps the moss an older family's bark was drawn with, and a stated value", () => {
    const older = structuredClone(family);
    Reflect.deleteProperty(older.material, "barkMoss");
    expect(hydrate(older).material.barkMoss).toBe(0.5);
    older.material.barkMoss = 0;
    expect(hydrate(older).material.barkMoss).toBe(0);
  });

  // Families as the Library stored them on 19 Dec 2026, revision 50684d316464c391.
  // A new row that hydrate has no answer for fails here as "Missing /its/path".
  it.each(Object.entries(saved))("opens %s as it was stored in an earlier release", (_, stored) => {
    const opened = hydrate(stored as unknown as typeof family);
    expect(() => validateFamily(opened)).not.toThrow();
    expect(opened.material.innerBarkExposure).toBe(0);
  });

  it("answers for a missing inner bark row, never for a broken one", () => {
    const broken = structuredClone(saved.rosemary) as unknown as typeof family;
    Object.assign(broken.material, { innerBarkRed: null });
    expect(() => validateFamily(hydrate(broken))).toThrow(/innerBarkRed/);
  });

  it("shows an older tree in full leaf at the point of flowering it was saved at", () => {
    for (const [opens, lasts, advance] of [[0.3, 0.1, undefined], [0.8, 0.3, 0.55], [0, 1, 1]] as const) {
      const older = structuredClone(saved.telperion) as unknown as typeof family;
      Object.assign(older.bloom, { opens, lasts, seasonAdvance: advance });
      older.supernatural.bloom!.lasts = 0.4;
      const { bloom, supernatural } = hydrate(older);
      // Leaves are full from summer, 0.5, until they start to colour.
      expect(bloom.displayPhase + bloom.seasonAdvance).toBe(0.5);
      const since = (from: number) => (0.5 - from + 1) % 1;
      expect(since(bloom.opens)).toBeCloseTo((0.5 * lasts + (advance ?? 0)) % 1);
      expect(since(supernatural.bloom!.opens!)).toBeCloseTo((0.2 + (advance ?? 0)) % 1);
    }
    const today = structuredClone(family);
    today.bloom.opens = 0.2;
    expect(hydrate(today).bloom).toEqual(today.bloom);
  });

  it("grows an older rosemary with its flowers", async () => {
    const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
    const florets = (tree: typeof family) => engine.build(tree, { foliage: true }).organ?.leaves.length ?? 0;
    const stored = saved.rosemary as unknown as typeof family;
    const { divergence: _, ...canopy } = saved.rosemary.canopy;
    const bare = { ...stored, canopy: canopy as unknown as typeof family.canopy };
    expect(florets(bare), "the row's own default leaves it bare").toBe(0);
    expect(florets(hydrate(stored))).toBeGreaterThan(0);
    engine.dispose();
  });

  it("refuses unknown children inside retired groups and non-object retired groups", () => {
    for (const [group, value] of [
      ["habit", { apicalDominance: 0.5, unrecognizedField: 1 }],
      ["envelope", { height: 15, extraMystery: 2 }],
      ["growth", { maxNodes: 500, unexpectedKey: true }],
      ["habit", 123],
      ["envelope", ["not", "an", "object"]],
    ] as const) {
      const bad = structuredClone(family) as unknown as Record<string, unknown>;
      (bad.skeleton as Record<string, unknown>)[group] = structuredClone(value);
      const hydrated = hydrate(bad as unknown as typeof family);
      expect(() => validateFamily(hydrated), `skeleton.${group}`).toThrow();
    }
  });

  it("refuses retired surface fluting rows by name with replacement paths", () => {
    for (const [key, value, replacement] of [
      ["lobes", 7, "/surface/cambialFluting"],
      ["lobeDepth", 0.1, "/surface/cambialFluting"],
      ["twistRate", 0.25, "/surface/spiralGrain"],
    ] as const) {
      const bad = structuredClone(family) as unknown as Record<string, unknown>;
      (bad.surface as Record<string, unknown>)[key] = value;
      expect(() => hydrate(bad as unknown as typeof family), `hydrate surface.${key}`)
        .toThrow(new RegExp(`/surface/${key}.*${replacement.replace("/", "\\/")}`));
      expect(() => validateFamily(bad), `validateFamily surface.${key}`)
        .toThrow(new RegExp(`/surface/${key}.*${replacement.replace("/", "\\/")}`));
    }
  });
});
