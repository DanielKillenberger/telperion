import { afterEach, expect, it, vi } from "vitest";
import { sizeCanvas } from "@telperion/render/canvas";
import { OpeningHold, prepareOpening } from "./landscape-resolution";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

it("sizes the display once and never clears it at an unchanged size", () => {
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
  sizeCanvas(canvas, 1.25, 1920 * 1080);
  sizeCanvas(canvas, 1.25, 1920 * 1080);
  expect([width, canvas.height, writes]).toEqual([1920, 1080, 2]);
});

function visit(ms: number) {
  let clock = 0;
  let draws = 0;
  let current = true;
  vi.stubGlobal("requestAnimationFrame", (f: () => void) => f());
  vi.spyOn(performance, "now").mockImplementation(() => clock);
  const finish = vi.fn(async () => {
    // Four warmups followed by one outlier among the twelve measured draws.
    clock += draws <= 5 || draws === 10 ? 100 : ms;
  });
  const setCamera = vi.fn();
  const selectEntryPixels = vi.fn();
  const draw = vi.fn(() => JSON.stringify({ woodReady: true, skipped: ++draws === 2 || draws === 18 }));
  const opening = {
    canvas: { getContext: () => ({ getConfiguration: () => ({
      device: { queue: { onSubmittedWorkDone: finish } },
    }) }) } as unknown as HTMLCanvasElement,
    renderer: { setCamera, selectEntryPixels, draw } as Parameters<typeof prepareOpening>[0]["renderer"],
    first: { position: [0, 1, 2], target: [0, 1, 3] },
    heaviest: { position: [9, 1, 2], target: [9, 1, 3] },
    phone: false,
    isCurrent: () => current,
  } as const;
  return { opening, setCamera, selectEntryPixels, finish, draw, leave: () => { current = false; } };
}

it.each([[10, 1.5], [10.1, 1.25], [12, 1.25], [12.1, 1]])(
  "uses the costliest pose at p90 %f ms to choose %f once before showing the first pose",
  async (ms, factor) => {
    const v = visit(ms);
    expect(await prepareOpening(v.opening)).toBe(true);
    expect(v.setCamera.mock.calls).toEqual([[9, 1, 2, 9, 1, 3], [0, 1, 2, 0, 1, 3]]);
    expect(v.draw).toHaveBeenCalledTimes(19);
    expect(v.finish).toHaveBeenCalledTimes(17);
    expect(v.selectEntryPixels.mock.calls).toEqual([[factor]]);
    const chosen = v.selectEntryPixels.mock.invocationCallOrder[0];
    expect(chosen).toBeGreaterThan(v.finish.mock.invocationCallOrder[15]);
    expect(chosen).toBeLessThan(v.setCamera.mock.invocationCallOrder[1]);
  },
);

it("keeps phones and unmeasurable visits at native size", async () => {
  for (const phone of [true, false]) {
    const v = visit(5);
    const canvas = phone ? v.opening.canvas : { getContext: () => ({}) } as HTMLCanvasElement;
    expect(await prepareOpening({ ...v.opening, phone, canvas })).toBe(true);
    expect(v.selectEntryPixels.mock.calls).toEqual([[1]]);
    expect(v.draw).toHaveBeenCalledTimes(1);
    expect(v.setCamera.mock.calls).toEqual([[0, 1, 2, 0, 1, 3]]);
  }
});

it("never reveals a stale entry or touches its renderer after queue completion", async () => {
  const v = visit(5);
  v.finish.mockImplementationOnce(async () => v.leave());
  expect(await prepareOpening(v.opening)).toBe(false);
  expect(v.draw).toHaveBeenCalledTimes(1);
  expect(v.selectEntryPixels).not.toHaveBeenCalled();
});

it("keeps the first pose until the card confirms every span and never stops the walk", () => {
  const hold = new OpeningHold();
  expect(hold.release({ skipped: true, woodReady: true }, 20)).toBe(false);
  expect(hold.release({ woodReady: false }, 40)).toBe(false);
  expect(hold.release({ woodReady: true }, 60)).toBe(true);
  expect(hold.release({ woodReady: false }, 2000)).toBe(false);
  expect(hold.pending).toBe(false);
});

it("records one timeout per rebuilt view even when the card is busy", () => {
  const log = vi.spyOn(console, "warn").mockImplementation(() => {});
  const measure = vi.spyOn(performance, "measure");
  for (const stats of [{ skipped: true }, { woodReady: false }]) {
    const hold = new OpeningHold();
    expect(hold.release(stats, 80)).toBe(false);
    expect(hold.release(stats, 1079)).toBe(false);
    expect(hold.release(stats, 1080)).toBe(true);
    expect(hold.release(stats, 1090)).toBe(false);
  }
  expect(log).toHaveBeenCalledTimes(2);
  expect(measure).toHaveBeenCalledWith("landscape-reveal", {
    start: 80, end: 1080, detail: { timedOut: true },
  });
});
