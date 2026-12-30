import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { ShaderLib, type Material, type Mesh, type Vector2, type WebGLProgramParametersWithUniforms, type WebGLRenderer } from "three";
import { PRESETS, TreeEngine, type Diagnostics } from "telperion";
import { bare, dress } from "./surface";
import { buildThreeTree } from "./three";

/* The maps from the engine and their life as shared textures, with a worker
 * that answers on this thread. The real one runs in three-light.mjs. */
interface Asked { inputs: number[]; edge: number }
const asked: Asked[] = [];
let answer: (request: Asked) => object;
class FakeWorker {
  onmessage?: (event: { data: object }) => void;
  postMessage(request: Asked) {
    asked.push(request);
    queueMicrotask(() => this.onmessage?.({ data: answer(request) }));
  }
  terminate() {}
}
beforeEach(() => {
  asked.length = 0;
  answer = ({ edge }) => ({ edge, maps: [0, 1].map(() => new Uint8Array(4 * (edge * edge * 4 - 1) / 3)) });
  vi.stubGlobal("Worker", FakeWorker);
  vi.stubGlobal("requestAnimationFrame", (done: () => void) => setTimeout(done, 1));
});
afterEach(() => vi.unstubAllGlobals());

it("bakes a species' bark and leaf whole, down to one texel, and refuses what it cannot bake by name", async () => {
  const engine = await TreeEngine.create(), oak = PRESETS.find(p => p.id === "oregon-white-oak")!;
  const { maps } = engine.build({ ...oak, age: 3 }, { surface: true, foliage: true });
  for (const inputs of [maps.bark, maps.leaf!]) {
    const { edge, maps: [a, b] } = engine.bake(inputs, 16);
    expect([edge, a.length, b.length]).toEqual([16, 4 * 341, 4 * 341]);
    expect(new Set(a).size).toBeGreaterThan(8);
  }
  expect(() => engine.bake(maps.bark, 100)).toThrow("power of two");
  expect(() => engine.bake(maps.bark, 512.5)).toThrow("not 512.5");
  expect(() => engine.bake(maps.bark, 2 ** 32 + 512)).toThrow("not 4294967808");
  expect(() => engine.bake([1, 2, 3], 16)).toThrow("sixteen inputs");
  engine.dispose();
});

it("shares one set among trees of a species, turns each to it, and frees it with the last", async () => {
  const [one, two] = [bare(true), bare(true)];
  const first = dress([{ surface: one, inputs: [1, 2], repeats: true }], 4), second = dress([{ surface: two, inputs: [1, 2], repeats: true }], 4);
  await Promise.all([first.ready, second.ready]);
  expect(asked).toHaveLength(1);
  expect(one.maps[0].value).toBe(two.maps[0].value);
  expect(one.maps[0].value.mipmaps!.map(({ width }) => width)).toEqual([4, 2, 1]);
  expect([one.shown.value, two.shown.value]).toEqual([1, 1]);
  const freed = vi.fn();
  one.maps[0].value.addEventListener("dispose", freed);
  first.dispose();
  await Promise.resolve();
  expect(freed).not.toHaveBeenCalled();
  second.dispose();
  await vi.waitFor(() => expect(freed).toHaveBeenCalledTimes(1));
});

it("says why the maps could not be baked and asks again for the next tree", async () => {
  answer = () => ({ error: "no memory" });
  const surface = bare(false), failed = dress([{ surface, inputs: [3], repeats: false }], 4);
  await expect(failed.ready).rejects.toThrow("no memory");
  expect(surface.shown.value).toBe(0);
  failed.dispose();
  answer = ({ edge }) => ({ edge, maps: [0, 1].map(() => new Uint8Array(84)) });
  const again = dress([{ surface, inputs: [3], repeats: false }], 4);
  await again.ready;
  expect(asked).toHaveLength(2);
  again.dispose();
});

it("starts the bark of a tree at its own place, and of one stored without a place where it did", async () => {
  const engine = await TreeEngine.create(), oak = { ...PRESETS.find(p => p.id === "oregon-white-oak")!, age: 3 };
  const output = engine.build(oak, { surface: true }), { barkPlace, ...stored } = output.diagnostics;
  engine.dispose();
  const start = (diagnostics: Diagnostics) => {
    const tree = buildThreeTree({ ...output, diagnostics }, oak), { vertexShader, fragmentShader } = ShaderLib.physical;
    const shader = { vertexShader, fragmentShader, uniforms: {} as Record<string, { value: Vector2 }> };
    ((tree.children[0] as Mesh).material as Material).onBeforeCompile(shader as unknown as WebGLProgramParametersWithUniforms, {} as WebGLRenderer);
    tree.dispose();
    return shader.uniforms.barkPlace.value.toArray();
  };
  expect(start(output.diagnostics)).toEqual(barkPlace);
  expect(start(stored as Diagnostics)).toEqual([0, 0]);
});

it("draws the bark of an output stored with one plate shape as it was drawn", async () => {
  const engine = await TreeEngine.create(), oak = { ...PRESETS.find(p => p.id === "oregon-white-oak")!, age: 3 };
  oak.material = { ...oak.material, plateStretch: 1 };
  const output = engine.build(oak, { surface: true });
  const elongation = (bark: number[]) => {
    const tree = buildThreeTree({ ...output, maps: { ...output.maps, bark } }, oak), { vertexShader, fragmentShader } = ShaderLib.physical;
    const shader = { vertexShader, fragmentShader, uniforms: {} as Record<string, { value: { elements: number[] }[] }> };
    ((tree.children[0] as Mesh).material as Material).onBeforeCompile(shader as unknown as WebGLProgramParametersWithUniforms, {} as WebGLRenderer);
    tree.dispose();
    return shader.uniforms.barkRows.value.flatMap(m => m.elements)[65];
  };
  expect(elongation(output.maps.bark)).toBe(1);
  expect(elongation(output.maps.bark.slice(0, 12))).toBe(3.44);
  const old = output.maps.bark.slice(0, 12), today = [...old, 1, 0, 0, 0];
  expect(engine.bake(old, 64)).toEqual(engine.bake(today, 64));
  engine.dispose();
});

it("bakes a leaf stored by 0.7.0, which had no word for its veins and lobes", async () => {
  const engine = await TreeEngine.create();
  for (const [id, depth] of [["oregon-white-oak", 0.64], ["japanese-maple", 0.96], ["silver-birch", 0]] as const) {
    const today = engine.build(PRESETS.find(p => p.id === id)!, { foliage: true }).maps.leaf!;
    const old = today.slice(0, 20);
    old[16] = depth; // lobeDepth as 0.7.0 shipped it
    expect(today, id).toHaveLength(24);
    expect(engine.bake(old, 64), id).toEqual(engine.bake(today, 64));
  }
  engine.dispose();
});
