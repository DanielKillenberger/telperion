import { afterEach, expect, it, vi } from "vitest";
import { sizeCanvas } from "@telperion/render/canvas";
import { LandscapeResolution } from "./landscape-resolution";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

it("spends pixels on area, keeps the aspect and never clears an unchanged canvas", () => {
  vi.stubGlobal("window", { devicePixelRatio: 3 });
  let writes = 0;
  let width = 0;
  const canvas = {
    clientWidth: 2048, clientHeight: 1152, height: 0,
    get width() { return width; },
    set width(value: number) { writes++; width = value; },
  } as HTMLCanvasElement;
  sizeCanvas(canvas);
  expect([width, canvas.height]).toEqual([4096, 2304]);
  for (const pixels of [1, 1.25, 1.5]) {
    sizeCanvas(canvas, 1.25, 1920 * 1080, pixels);
    expect(Math.abs(width * canvas.height / (1920 * 1080) - pixels)).toBeLessThan(0.001);
    expect(width / canvas.height).toBeCloseTo(16 / 9, 2);
    sizeCanvas(canvas, 1.25, 1920 * 1080, pixels);
  }
  expect(writes).toBe(4);
});

it("takes one step after five seconds of stable work and holds a margin", async () => {
  const scale = new LandscapeResolution();
  let clock = 100;
  vi.spyOn(performance, "now").mockImplementation(() => clock);
  const batch = async (ms: number) => {
    for (let i = 0; i < 20; i++) {
      clock += 270;
      expect(scale.prepare(true)).toBe(false);
      scale.drawn({ onSubmittedWorkDone: async () => {} }, clock - ms);
      await Promise.resolve();
    }
    scale.prepare(true);
    return scale.pixels;
  };
  expect(await batch(10)).toBe(1.25);
  expect(await batch(10)).toBe(1.5);
  expect(await batch(10)).toBe(1.5);
  expect(await batch(21)).toBe(1.25);
  expect(await batch(15)).toBe(1.25);
  expect(await batch(20)).toBe(1);
  expect(await batch(20)).toBe(1);
});

it("throws away measurements on movement, including an outstanding completion", async () => {
  const scale = new LandscapeResolution();
  let clock = 0;
  vi.spyOn(performance, "now").mockImplementation(() => clock);
  const draw = () => {
    clock += 270;
    scale.drawn({ onSubmittedWorkDone: async () => {} }, clock - 10);
  };
  for (let i = 0; i < 19; i++) { draw(); await Promise.resolve(); }
  draw();
  expect(scale.prepare(false)).toBe(false);
  await Promise.resolve();
  for (let i = 0; i < 19; i++) { draw(); await Promise.resolve(); }
  expect(scale.prepare(true)).toBe(false);
  draw();
  await Promise.resolve();
  expect(scale.prepare(true)).toBe(true);
  expect(scale.pixels).toBe(1.25);
});
