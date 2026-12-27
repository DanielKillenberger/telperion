import { expect, it } from "vitest";
import { framing } from "./ground";

it("stands narrow and spreading trees on one ground line without cutting a crown", () => {
  for (const [width, foot] of [[22, 80], [92, 75], [34, 90]]) {
    const pixels = new Uint8ClampedArray(100 * 100 * 4);
    for (let y = 10; y < foot; y++) {
      for (let x = 50 - width / 2; x < 50 + width / 2; x++) {
        pixels.set([90, 110, 68, 255], 4 * (y * 100 + x));
      }
    }
    const { shift, scale } = framing(pixels, 100)!;
    expect(.5 + (foot / 100 - .5) * scale + shift).toBeCloseTo(.88);
    expect(scale * width).toBeLessThan(100);
    expect(scale).toBeGreaterThan(1);
  }
  expect(framing(new Uint8ClampedArray(400), 10)).toBeNull();
});
