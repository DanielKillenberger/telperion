import { afterEach, beforeEach, expect, it, vi } from "vitest";

/* fn-243 R4, fn-353: the page's renderer over a WebRenderer whose creation,
   the wood's programs compiled inside it, the test holds - resolving late,
   rejected for a named program, or ended by a lost device - so the pending
   and failure states are proved without a browser. */

function deferred() {
  let resolve!: () => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<void>((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

const fake = vi.hoisted(() => ({
  compiled: undefined as Promise<void> | undefined,
  created: 0,
  builds: [] as string[],
  contacts: [] as number[][],
}));

vi.mock("./render/telperion_render.js", () => ({
  default: async () => undefined,
  WebRenderer: {
    create: async () => {
      fake.created += 1;
      await fake.compiled;
      return {
        beginGrowth: (family: string) => {
          fake.builds.push(`grow ${family}`);
          let committed = 0;
          return {
            committed: () => committed, horizon: () => 8, free: () => undefined, grow: (age: number) => (committed = Math.ceil(age)),
            setObstacles: (json: string) => { fake.builds.push(`obstacles ${json}`); },
            cut: (json: string) => {
              fake.builds.push(`cut ${json}`);
              return JSON.stringify({ severed: 1, removedSegments: 4, removedCarbon: 0.5, removedReserve: 0.1 });
            },
            pickWood: (...ray: number[]) => (ray[6] > 0 ? JSON.stringify({ segment: 3, ray }) : "null"),
          };
        },
        setEnvironmentPreview: (json?: string | null) => { fake.builds.push(`preview ${json}`); },
        worldRay: (x: number, y: number) => JSON.stringify({ origin: [x, y, 0], direction: [0, 0, -1] }),
        pickEnvironment: (x: number) => (x < 0 ? JSON.stringify({ id: "roof", part: "height", point: [0, 1, 0] }) : "null"),
        growTo: (handle: { grow(age: number): number }, age: number) => handle.grow(age),
        drawGrowth: (_handle: unknown, at: number) => JSON.stringify({ foliageInstances: at }),
        setContacts: (packed: Float32Array) => { fake.contacts.push([...packed]); },
        resize: () => undefined,
        dispose: () => undefined,
        free: () => undefined,
      };
    },
  },
}));

const { createRenderer, packContacts } = await import("./render");
const contact = await import("./contact");
const { OREGON_WHITE_OAK } = await import("telperion/presets");
const { wire } = await import("telperion/internal/wire");
const OAK = wire(OREGON_WHITE_OAK);
const canvas = { clientWidth: 4, clientHeight: 4, width: 0, height: 0 } as unknown as HTMLCanvasElement;
const flush = async () => { await new Promise(resolve => setTimeout(resolve, 0)); };

beforeEach(() => {
  vi.stubGlobal("window", { devicePixelRatio: 1 });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  fake.compiled = Promise.resolve();
  fake.created = 0;
  fake.builds = [];
  fake.contacts = [];
});
afterEach(() => { vi.unstubAllGlobals(); });

it("resolves only once the renderer exists with the wood's programs compiled, and has nothing to prepare", async () => {
  const programs = deferred();
  fake.compiled = programs.promise;
  let settled = false;
  const created = createRenderer(canvas).then(renderer => { settled = true; return renderer; });
  await flush();
  expect(fake.created).toBe(1);
  expect(settled).toBe(false);
  programs.resolve();
  const renderer = await created;
  expect(Object.keys(renderer)).not.toContain("programs");
  expect(fake.created).toBe(1);
});

it.each([
  "the browser refused the GPU program `rings`: internal: the shader failed to compile",
  "the GPU device was lost: Unknown: A valid external Instance reference no longer exists.",
])("a compile that fails (%s) rejects the renderer by name", async message => {
  const programs = deferred();
  fake.compiled = programs.promise;
  const created = createRenderer(canvas);
  programs.reject(new Error(message));
  await expect(created).rejects.toThrow(message);
});

it("a resize notice that keeps the canvas's pixel size does not reset it (fn-246)", async () => {
  // Writing a canvas's width or height clears its picture even at the same
  // value, and the renderer draws only when something changed, so a reset
  // with no new size would leave the canvas blank.
  let notice = (): void => undefined;
  vi.stubGlobal("ResizeObserver", class {
    constructor(callback: () => void) { notice = callback; }
    observe() {}
    disconnect() {}
  });
  const writes: string[] = [];
  const size = { width: 0, height: 0 };
  const watched = {
    clientWidth: 4,
    clientHeight: 4,
    get width() { return size.width; },
    set width(v: number) { writes.push(`width=${v}`); size.width = v; },
    get height() { return size.height; },
    set height(v: number) { writes.push(`height=${v}`); size.height = v; },
  } as unknown as HTMLCanvasElement;
  await createRenderer(watched);
  expect(writes).toEqual(["width=4", "height=4"]);
  notice();
  expect(writes).toEqual(["width=4", "height=4"]);
});

it("a growth begins on the CPU, then grows and draws through its handle (fn-353)", async () => {
  const renderer = await createRenderer(canvas);
  const growth = renderer.beginGrowth(OREGON_WHITE_OAK);
  expect(fake.builds).toEqual([`grow ${OAK}`]);
  expect(growth.growTo(2.5)).toBe(3);
  expect(growth.committed()).toBe(3);
  expect(growth.draw(2.5).foliageInstances).toBe(2.5);
});

it("a scene crosses to the module as the text its reader takes, and comes back typed", async () => {
  const renderer = await createRenderer(canvas);
  const growth = renderer.beginGrowth(OREGON_WHITE_OAK);
  const wall = { id: "wall", kind: "box", center: [3, 2, 0], size: [0.5, 4, 6], yaw: 0 } as const;
  const region = { kind: "plane", point: [0, 2.51, 0], outward: [0, -1, 0] } as const;
  growth.setObstacles([wall]);
  expect(growth.cut(region)).toEqual({ severed: 1, removedSegments: 4, removedCarbon: 0.5, removedReserve: 0.1 });
  expect(fake.builds.slice(1)).toEqual([`obstacles ${JSON.stringify([wall])}`, `cut ${JSON.stringify(region)}`]);
  const ray = { origin: [1, 2, 3], direction: [0, 0, -1] } as const;
  expect(growth.pickWood(ray, 0.01)).toEqual({ segment: 3, ray: [1, 2, 3, 0, 0, -1, 0.01] });
  expect(growth.pickWood(ray, 0)).toBeNull();
  renderer.setEnvironmentPreview({ obstacles: [{ ...wall, state: "selected" }], cuts: [] });
  renderer.setEnvironmentPreview(null);
  expect(fake.builds.slice(-2)).toEqual([`preview ${JSON.stringify({ obstacles: [{ ...wall, state: "selected" }], cuts: [] })}`, "preview null"]);
  expect(renderer.worldRay(0.5, -0.5)).toEqual({ origin: [0.5, -0.5, 0], direction: [0, 0, -1] });
  expect(renderer.pickEnvironment(-0.2, 0)).toEqual({ id: "roof", part: "height", point: [0, 1, 0] });
  expect(renderer.pickEnvironment(0.2, 0)).toBeNull();
});

it.each(["setTree", "beginGrowth"] as const)(
  "%s refuses a preset id by wire's message, before the renderer sees it",
  async method => {
    const renderer = await createRenderer(canvas);
    await expect(async () => renderer[method]("oregon-white-oak" as never)).rejects.toThrow("not a preset id: pass presetById(id)");
    expect(fake.builds).toEqual([]);
  },
);

it("setContacts hands the bindings each contact packed as seven floats", async () => {
  const renderer = await createRenderer(canvas);
  renderer.setContacts([{ centre: [0, 3, 1], radius: 0.5, push: [2, 0, 0] }]);
  renderer.setContacts([]);
  expect(fake.contacts).toEqual([[0, 3, 1, 0.5, 2, 0, 0], []]);
});

it("exports packContacts from the package root", () => {
  expect(packContacts).toBe(contact.packContacts);
});
