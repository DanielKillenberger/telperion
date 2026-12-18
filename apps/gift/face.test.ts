import { describe, expect, it } from "vitest";
import { blur, carvingMap, ovalMask, SIDE } from "./face";

/** A pale face on a mid background: dark eyes, a dark mouth, light cheeks. */
function portrait(): Float32Array {
  const tone = new Float32Array(SIDE * SIDE);
  for (let y = 0; y < SIDE; y++) {
    for (let x = 0; x < SIDE; x++) {
      const u = x / SIDE - 0.5, v = y / SIDE - 0.5;
      let t = Math.hypot(u / 0.36, v / 0.46) < 1 ? 0.78 : 0.45;
      if (Math.hypot(u - 0.13, v + 0.08) < 0.05 || Math.hypot(u + 0.13, v + 0.08) < 0.05) t = 0.12;
      if (Math.abs(v - 0.2) < 0.02 && Math.abs(u) < 0.12) t = 0.15;
      tone[y * SIDE + x] = t + 0.25 * (x / SIDE - 0.5); // light from one side
    }
  }
  return tone;
}

const at = (map: Uint8Array, u: number, v: number, channel: number) =>
  map[(Math.round(v * SIDE) * SIDE + Math.round(u * SIDE)) * 4 + channel];

describe("face carving map", () => {
  it("makes a 512 × 512 RGBA map well under 300 ms", () => {
    const tone = portrait();
    carvingMap(tone); // warm the JIT, as a second photo would be
    const start = performance.now();
    const map = carvingMap(tone);
    const elapsed = performance.now() - start;
    expect(map).toHaveLength(SIDE * SIDE * 4);
    expect(elapsed).toBeLessThan(300);
  });

  it("cuts dark features deep and burns them, keeps cheeks proud, and fades out at the oval", () => {
    const map = carvingMap(portrait());
    const eye = [0.5 + 0.13, 0.5 - 0.08] as const, cheek = [0.5 + 0.2, 0.55] as const;
    expect(at(map, ...eye, 0)).toBeLessThan(at(map, ...cheek, 0) - 80);
    expect(at(map, ...eye, 1)).toBeGreaterThan(at(map, ...cheek, 1) + 60);
    expect(at(map, 0.5, 0.5, 2)).toBe(255);
    expect(at(map, 0.01, 0.01, 2)).toBe(0);
    for (let i = 3; i < map.length; i += 4) if (map[i] !== 255) throw Error("alpha must be opaque");
  });

  it("evens out light falling across the face", () => {
    const map = carvingMap(portrait());
    const left = at(map, 0.3, 0.6, 0), right = at(map, 0.7, 0.6, 0);
    expect(Math.abs(left - right)).toBeLessThan(40);
  });

  it("blurs without moving the mean and the mask is symmetric", () => {
    const tone = portrait();
    const mean = (a: Float32Array) => a.reduce((s, v) => s + v, 0) / a.length;
    expect(mean(blur(tone, SIDE, 6))).toBeCloseTo(mean(tone), 2);
    const mask = ovalMask(SIDE);
    expect(mask[10 * SIDE + 256]).toBeCloseTo(mask[(SIDE - 11) * SIDE + 255], 5);
  });
});
