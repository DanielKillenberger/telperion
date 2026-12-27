import { describe, expect, it } from "vitest";
import { blur, carvingMap, finishMap, SIDE } from "./face";
import { fixture } from "./face-fixture";

/** A pale face on a mid background: dark eyes, a dark mouth, light cheeks. */
function portrait(): Float32Array {
  const tone = new Float32Array(SIDE * SIDE);
  for (let y = 0; y < SIDE; y++) {
    for (let x = 0; x < SIDE; x++) {
      const u = x / SIDE - 0.5, v = y / SIDE - 0.5;
      let t = Math.hypot(u / 0.36, v / 0.46) < 1 ? 0.78 : 0.45;
      if (Math.hypot(u - 0.13, v + 0.08) < 0.025 || Math.hypot(u + 0.13, v + 0.08) < 0.025) t = 0.12;
      if (Math.abs(v - 0.2) < 0.02 && Math.abs(u) < 0.12) t = 0.15;
      tone[y * SIDE + x] = t + 0.25 * (x / SIDE - 0.5); // light from one side
    }
  }
  return tone;
}

const at = (map: Uint8Array, u: number, v: number, channel: number) =>
  map[(Math.round(v * SIDE) * SIDE + Math.round(u * SIDE)) * 4 + channel];

describe("face carving map", () => {
  // Of the processor's time: the clock's is the neighbours' too.
  it("makes a 512 × 512 RGBA map well under 300 ms", () => {
    const tone = portrait();
    finishMap(carvingMap(tone, fixture())); // warm the JIT, as a second photo would be
    const start = process.threadCpuUsage();
    const map = finishMap(carvingMap(tone, fixture()));
    const { user, system } = process.threadCpuUsage(start);
    expect(map).toHaveLength(SIDE * SIDE * 4);
    expect((user + system) / 1000).toBeLessThan(300);
  });

  it("burns dark features deeply but cuts only shallow grooves, and fades at the contour", () => {
    const map = carvingMap(portrait(), fixture());
    const eye = [0.5 + 0.13, 0.5 - 0.08] as const, cheek = [0.5 + 0.13, 0.58] as const;
    const flat = carvingMap(new Float32Array(SIDE * SIDE).fill(0.5), fixture());
    const groove = at(flat, ...eye, 0) - at(map, ...eye, 0);
    expect(groove).toBeGreaterThan(15);
    expect(groove).toBeLessThanOrEqual(20);
    expect(at(map, ...eye, 0)).toBeLessThan(at(map, ...cheek, 0));
    expect(at(map, ...eye, 1)).toBeGreaterThan(at(map, ...cheek, 1) + 60);
    expect(at(map, 0.5, 0.5, 2)).toBe(255);
    expect(at(map, 0.01, 0.01, 2)).toBe(0);
    for (let i = 3; i < map.length; i += 4) if (map[i] !== 255) throw Error("alpha must be opaque");
  });

  it("evens out light falling across the face", () => {
    const map = carvingMap(portrait(), fixture());
    const left = at(map, 0.3, 0.6, 0), right = at(map, 0.7, 0.6, 0);
    expect(Math.abs(left - right)).toBeLessThan(40);
  });

  it("blurs without moving the mean and the mask is symmetric", () => {
    const tone = portrait();
    const mean = (a: Float32Array) => a.reduce((s, v) => s + v, 0) / a.length;
    expect(mean(blur(tone, SIDE, 6))).toBeCloseTo(mean(tone), 2);
    const map = carvingMap(tone, fixture());
    expect(at(map, 0.12, 0.52, 2)).toBeGreaterThan(0);
    expect(at(map, 0.12, 0.52, 2)).toBeLessThan(128);
    expect(at(map, 0.12, 0.52, 2)).toEqual(at(map, 0.88 - 1 / SIDE, 0.52, 2));
  });

  it("models depth even in flat light, and tracks the landmark instead of a fixed nose", () => {
    const mesh = fixture(), tone = new Float32Array(SIDE * SIDE).fill(0.5);
    const map = carvingMap(tone, mesh);
    expect(at(map, 0.5, 0.5, 0)).toBeGreaterThan(240);
    expect(at(map, 0.5, 0.5, 1)).toBe(0);
    expect(at(map, 0, 0, 0)).toBe(77);
    mesh.points[1].x += 64;
    const moved = carvingMap(tone, mesh);
    expect(at(moved, 0.625, 0.5, 0)).toBeGreaterThan(at(map, 0.625, 0.5, 0) + 70);
    expect(at(moved, 0.5, 0.5, 0)).toBeLessThan(200);
  });

  it("rolls the forehead back above the brow and preserves the tip", () => {
    const mesh = fixture(), tone = new Float32Array(SIDE * SIDE).fill(0.5);
    const map = carvingMap(tone, mesh);
    mesh.points[9].y = 84;
    const flat = carvingMap(tone, mesh);
    expect(at(map, 0.5, 0.27, 0)).toBeLessThan(at(flat, 0.5, 0.27, 0));
    expect(at(map, 0.5, 0.35, 0)).toBe(at(flat, 0.5, 0.35, 0));
    expect(at(map, 0.5, 0.5, 0)).toBe(at(flat, 0.5, 0.5, 0));
  });

  it("preserves relief and burn when exposure halves", () => {
    const tone = portrait().map(t => t + 0.1);
    const a = carvingMap(tone, fixture()), b = carvingMap(tone.map(v => v / 2), fixture());
    for (let i = 0; i < a.length; i++)
      if (Math.abs(a[i] - b[i]) > 1) throw Error("exposure changed the carving");
  });
});
