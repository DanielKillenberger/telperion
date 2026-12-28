import { readFileSync } from "node:fs";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { presetById, TreeEngine, type Family } from "telperion";
// Families as the Library stored them on 19 Dec 2026.
import stored from "../../tests/fixtures/library-50684d316464c391.json";

let engine: TreeEngine;
beforeAll(async () => { engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm")); });
afterAll(() => engine.dispose());
const florets = (family: Family) => engine.build(family, { foliage: true }).organ?.leaves.length ?? 0;

describe("a saved tree through the package", () => {
  it.each(Object.entries(stored))("opens %s as the Library stored it", (_, saved) => {
    const kept = structuredClone(saved);
    const family = engine.open(saved);
    expect(saved).toEqual(kept);
    expect(family.age).toBe(saved.age);
    expect(family.skeleton.seed).toBe(saved.skeleton.seed);
    family.age = Math.min(family.age, 8);
    expect(engine.build(family, { structure: true }).structure!.values.length).toBeGreaterThan(0);
  });

  it.each([["yoshino-cherry", 12], ["rosemary", 7]] as const)("keeps the flowers of an old %s", (species, age) => {
    const saved = { ...stored[species], age };
    const { divergence: _, ...canopy } = saved.canopy, { plateElongation: _plates, exfoliation: _sheds, ...material } = saved.material;
    const { crownClearFrac: _bare, crownClearStrength: _hard, limbLift: _lift, ...form } = saved.traits.form;
    const traits = { ...saved.traits, form: { ...form, neighbourCloseness: 0 } };
    const read = { ...saved, canopy, material, traits } as unknown as Family;
    expect(florets(read), "read as parameters it stands bare").toBe(0);
    expect(florets(engine.open(saved))).toBeGreaterThan(100);
  });

  it("opens a preset and a tree it opened before as they stand", () => {
    const { id: _id, name: _name, note: _note, ...family } = presetById("european-beech");
    expect(engine.open(presetById("european-beech"))).toEqual(family);
    expect(engine.open(engine.open(family))).toEqual(family);
  });

  it("refuses what cannot be opened, by what stopped it", () => {
    const { rosemary } = stored;
    expect(() => engine.open("rosemary")).toThrow("an object of its parameters");
    expect(() => engine.open(null)).toThrow("an object of its parameters");
    expect(() => engine.open({ family: rosemary, schema_revision: 2 })).toThrow("saved by a newer Telperion");
    expect(() => engine.open({ ...rosemary, age: NaN })).toThrow('"age" is NaN');
    expect(() => engine.open({ ...rosemary, bloom: {} })).toThrow("states no /bloom/");
    expect(() => engine.open({ ...rosemary, notes: "x".repeat(2 ** 20) })).toThrow("exceeds 1 MiB");
    expect(() => engine.build({ ...presetById("european-beech"), notes: "x".repeat(2 ** 16) } as Family, {})).toThrow("request exceeds 64 KiB");
  });
});
