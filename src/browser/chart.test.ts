import { expect, it } from "vitest";
import { limbsOf } from "../../packages/three/limbs";
import { barkChart } from "./chart";

/** The core's code of a radius (`encode::girth`). */
const girth = (radius: number, along: number) => Math.round(Math.sqrt(radius / along) * 65535);
const metres = (c: Uint16Array) => c[3] / 65535 * 1024;
const radius = (c: Uint16Array) => (c[2] / 65535) ** 2 * metres(c);

it("keeps the radii and the ends of wood as long as the chart", () => {
  for (const along of [1000, 1016, 1020, 1023.99]) {
    const [foot, tip] = [0, 65535].map(at => barkChart(new Uint16Array([at, 0]), new Uint16Array([girth(5, along)]), along, [0.5, 7.9]));
    const rise = Math.min(7.9, 1024 - along);
    expect(foot[0] / 65535 * metres(foot)).toBeCloseTo(rise, 1);
    expect(tip[0] / 65535 * metres(tip)).toBeCloseTo(along + rise, 1);
    expect(radius(tip)).toBeCloseTo(5, 1);
  }
});

it("keeps a limb the core kept, wherever its seed starts the bark", () => {
  const under = 0.01;
  for (let k = 0; k < 4000; k++) {
    const along = 4 + k % 97 / 3, r = under + k * 1e-7, code = girth(r, along);
    const chart = barkChart(new Uint16Array(6), new Uint16Array(3).fill(code), along, [0, k % 64 / 8]);
    expect(radius(chart)).toBeLessThan(r * 1.005);
    const chunk = { positions: new Float32Array(9), normals: new Int16Array(6), indices: new Uint16Array([0, 1, 2]), skyVisibility: new Uint8Array(3), barkAges: new Uint8Array(6), barkChart: chart };
    expect(limbsOf([chunk], under), `${r} m on ${along} m`).toHaveLength(1);
  }
});
