import { beforeEach, expect, it, vi } from "vitest";
import { OREGON_WHITE_OAK } from "telperion/presets";

/* A gift's years over a renderer whose programs the test holds. */
const fake = vi.hoisted(() => ({ preparing: true, error: null as string | null, grown: [] as number[] }));
vi.mock("@telperion/render/module", () => ({ loadModule: async () => undefined }));
vi.mock("@telperion/render/bindings", () => ({
  WebRenderer: {
    create: async () => ({
      frame: () => { if (fake.error) throw Error(fake.error); },
      preparing: () => fake.preparing,
      drewFrame: () => !fake.preparing,
      beginGrowth: () => ({ free: () => undefined }),
      growTo: (_: unknown, at: number) => { fake.grown.push(at); },
      drawUnfolding: () => "{}",
      heroCamera: () => "null",
      ...Object.fromEntries(["resize", "setCamera", "setScene", "clearTrunkCarving", "requestRedraw", "dispose"]
        .map(name => [name, () => undefined])),
    }),
  },
}));
const { Stage } = await import("./gift-stage");

let queued: FrameRequestCallback[] = [];
async function frames(count: number) {
  for (let i = 0; i < count; i++) {
    for (const draw of queued.splice(0)) draw(0);
    await new Promise(resolve => setTimeout(resolve, 0));
  }
}

beforeEach(() => {
  Object.assign(fake, { preparing: true, error: null, grown: [] });
  queued = [];
  vi.stubGlobal("window", { devicePixelRatio: 1 });
  vi.stubGlobal("requestAnimationFrame", (draw: FrameRequestCallback) => queued.push(draw));
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
});

const open = () => Stage.open({ clientWidth: 4, clientHeight: 4, addEventListener: () => undefined } as unknown as HTMLCanvasElement);
const TWO_YEARS = { ...OREGON_WHITE_OAK, age: 2 };

it("holds the first year until its picture's programs are there, then grows on", async () => {
  const run = (await open()).grow(TWO_YEARS);
  await frames(4);
  expect(fake.grown).toEqual([0.5]);
  fake.preparing = false;
  await frames(6);
  expect(await run).toBe(true);
  expect(fake.grown).toEqual([0.5, 1, 1.5, 2]);
});

it.each([
  "the browser refused the GPU program `rings`: internal: the shader failed to compile",
  "the GPU device was lost: Unknown: gone",
])("ends a growth whose picture never comes (%s)", async message => {
  const run = (await open()).grow(TWO_YEARS);
  const ended = expect(run).rejects.toThrow(message);
  await frames(2);
  fake.error = message;
  await frames(2);
  await ended;
});

it("lets a growth go when the stage is put away while it waits", async () => {
  const stage = await open();
  const run = stage.grow(TWO_YEARS);
  await frames(2);
  stage.dispose();
  await frames(2);
  expect(await run).toBe(false);
});
