import { expect, it } from "vitest";
import { presetById, TreeEngine } from "telperion";

it("carries maple outline traits and signed blade coordinates through Wasm", async () => {
  const engine = await TreeEngine.create();
  try {
    const family = { ...presetById("japanese-maple"), age: 8 };
    const { foliage } = engine.build(family, { foliage: true });
    const p = family.element;
    expect(foliage!.anatomy!.outline).toEqual([
      p.widestAt, p.baseFullness, p.tipSharpness, p.lobeCount,
      p.lobeDepth, p.palmate, p.serrationDepth, p.serrationCount,
      p.mainVeins, p.lobeBluntness, p.cordation, p.acumination,
    ].map(Math.fround));
    expect(foliage!.coords.length).toBe(2 * foliage!.positions.length / 3);
    expect(foliage!.coords.some((x, i) => i % 2 === 1 && x < 0)).toBe(true);
  } finally {
    engine.dispose();
  }
});
