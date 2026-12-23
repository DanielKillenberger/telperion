import { describe, expect, it } from "vitest";
import { presetById } from "telperion";
import { eyeColours, hueShift, instanceColours, petalTints, vary, woodColours } from "./colour";
import { applied } from "./light";

/* The draws `common.wgsl`'s `vary` makes for these placements, computed
 * apart from this module with Python's unbounded integers masked to 32 bits. */
const GOLDEN: [number, [number, number]][] = [
  [0, [0.030199944972991943, 0.7381210327148438]],
  [1, [0.6591631174087524, 0.8000680804252625]],
  [2, [0.4784972667694092, 0.31762826442718506]],
  [1000, [0.5038152933120728, 0.017872631549835205]],
  [4294967295, [0.8990827202796936, 0.743719756603241]],
];

const FLAT = { hueLow: 0, hueHigh: 0, brightnessLow: 0, brightnessHigh: 0 };

describe("vary", () => {
  it.each(GOLDEN)("draws the reference renderer's numbers for placement %i", (id, draws) => {
    expect(vary(id)).toEqual(draws);
  });
});

describe("hueShift", () => {
  it("leaves a grey where it was and keeps a colour's sum", () => {
    hueShift([0.4, 0.4, 0.4], 0.3).forEach(c => expect(c).toBeCloseTo(0.4, 12));
    const turned = hueShift([0.1, 0.5, 0.2], 0.2);
    expect(turned[0] + turned[1] + turned[2]).toBeCloseTo(0.8, 12);
  });

  it("brings a colour back after a whole turn and moves it on a part turn", () => {
    hueShift([0.1, 0.5, 0.2], 1).forEach((c, k) => expect(c).toBeCloseTo([0.1, 0.5, 0.2][k], 12));
    // A third of a turn about the grey axis carries red to green.
    hueShift([1, 0, 0], 1 / 3).forEach((c, k) => expect(c).toBeCloseTo([0, 1, 0][k], 12));
  });
});

describe("instanceColours", () => {
  it("is the base colour for every placement when the rows open no range", () => {
    const colours = instanceColours(50, [0.02, 0.05, 0.03], FLAT);
    for (let i = 0; i < 50; i++) expect([...colours.subarray(i * 3, i * 3 + 3)]).toEqual([...new Float32Array([0.02, 0.05, 0.03])]);
  });

  it("scales a placement by one plus its brightness draw between the rows", () => {
    const colours = instanceColours(40, [0.1, 0.2, 0.3], { ...FLAT, brightnessLow: -0.2, brightnessHigh: 0.4 });
    for (let i = 0; i < 40; i++) {
      const scale = 1 + (-0.2 + 0.6 * vary(i)[1]);
      [0.1, 0.2, 0.3].forEach((c, k) => expect(colours[i * 3 + k]).toBeCloseTo(c * scale, 6));
    }
  });

  it("turns a placement by its hue draw between the rows and clamps to 0..1", () => {
    const v = { hueLow: -0.1, hueHigh: 0.25, brightnessLow: 0, brightnessHigh: 1.5 };
    const colours = instanceColours(200, [0.6, 0.5, 0.1], v);
    for (let i = 0; i < 200; i++) {
      const [h, l] = vary(i);
      const want = hueShift([0.6, 0.5, 0.1], -0.1 + 0.35 * h).map(c => Math.min(1, Math.max(0, c * (1 + 1.5 * l))));
      want.forEach((c, k) => expect(colours[i * 3 + k]).toBeCloseTo(c, 6));
    }
    expect(Math.max(...colours)).toBeLessThanOrEqual(1);
    expect(Math.min(...colours)).toBeGreaterThanOrEqual(0);
  });
});

it("turns bark toward its mature colour and then its shoot by each vertex's two ages", () => {
  const colours = woodColours(new Uint8Array([0, 0, 255, 0, 255, 255, 51, 0]), [0, 0.2, 1], [1, 0.4, 0], [0.5, 0.6, 2]);
  expect([...colours].map(c => c / 65535)).toEqual([0, 0.2, 1, 1, 0.4, 0, 0.5, 0.6, 1, 0.2, 0.24, 0.8].map(c => expect.closeTo(c, 4)));
});

it("puts a flower's eye at its petals' base and leaves a ripe skin white", () => {
  const petal = [1, 0.5, 0] as const, eye = [0.5, 0.25, 1] as const;
  const colours = eyeColours(new Float32Array([0, 0, 0.1, 0, 0.2, 0, 0.4, 0, 2, 0]), petal, eye, 0.2);
  // The whole eye to its middle, half of it at its edge, the petal past it; last, the petal's share.
  expect([...colours]).toEqual([0.5, 0.25, 1, 0, 0.5, 0.25, 1, 0, 0.75, 0.375, 0.5, 0.5, 1, 0.5, 0, 1, 1, 1, 1, 1].map(c => expect.closeTo(c, 4)));
  expect(eyeColours(new Float32Array([0, 0]), petal, eye, 0).every(c => c === 1)).toBe(true);
});

it("tints a petal with an eye as one without, and never lights the eye past its brightness", () => {
  const petal = [0.8, 0.5, 0.6] as const, v = { hueLow: -0.03, hueHigh: 0.03, brightnessLow: -0.1, brightnessHigh: 0.1 };
  const plain = instanceColours(50, petal, v), tints = petalTints(50, petal, [0.7, 0.1, 0.2], v);
  tints.forEach((tint, i) => expect(tint * petal[i % 3]).toBeCloseTo(plain[i], 3));
  for (const tint of petalTints(50, [1, 0, 0], [0, 0, 1], { ...v, hueHigh: -0.03 }).filter((_, i) => i % 3 === 2)) expect(tint).toBeLessThanOrEqual(1.1001);
  // Without variation both keep their own colours, an eye in a channel the petal lacks too.
  expect(petalTints(1, [1, 0, 0], [0, 0, 1], { hueLow: 0, hueHigh: 0, brightnessLow: 0, brightnessHigh: 0 })).toEqual(new Float32Array([1, 1, 1]));
});

it("reads a legendary family's own colours, and a natural one's as they are", () => {
  const legend = presetById("telperion"), oak = presetById("oregon-white-oak");
  expect(applied(legend).leafBackRed).toBe(legend.supernatural.material.leafBackRed);
  expect(applied(legend).barkRed).toBe(legend.material.barkRed);
  expect(applied({ ...legend, supernatural: { ...legend.supernatural, enabled: false } })).toBe(legend.material);
  expect(applied(oak)).toBe(oak.material);
});
