import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { BufferAttribute, BufferGeometry, InstancedBufferAttribute, InstancedMesh } from "three";
import { closed, parted, rows, spread, type Crown } from "./cutmesh";

/* What a cut hands the graphics card, frame by frame: a frame here is what
 * stands between two calls of `requestAnimationFrame`. */
let frames = 0;
beforeEach(() => {
  frames = 0;
  vi.stubGlobal("document", { hidden: false });
  vi.stubGlobal("requestAnimationFrame", (done: () => void) => { frames++; setTimeout(done); });
});
afterEach(() => vi.unstubAllGlobals());

/** A crown of `count` leaves, each told from the others by its matrix. */
function crown(count: number): Crown {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(9), 3));
  geometry.setIndex([0, 1, 2]);
  geometry.setAttribute("aShade", new InstancedBufferAttribute(new Uint8Array(4 * count), 4, true));
  const mesh = new InstancedMesh(geometry, undefined, count), held = new Uint32Array(count);
  mesh.instanceColor = new InstancedBufferAttribute(new Float32Array(3 * count), 3);
  for (let k = 0; k < count; k++) mesh.instanceMatrix.array[16 * k] = held[k] = k;
  return { mesh, held };
}
/** What a renderer uploads of `mesh` for the changes since it was last drawn. */
function patched(mesh: InstancedMesh): number {
  let bytes = 0;
  for (const { from, array } of rows(mesh)) {
    for (const { count } of from.updateRanges) bytes += count * array.BYTES_PER_ELEMENT;
    from.clearUpdateRanges();
  }
  return bytes;
}

it("hands a large crown to the card over many frames, however its leaves fall", async () => {
  // 79 MB of leaves, as a dense conifer has. Half of them move out one by one.
  const all = crown(950_000), { mesh } = all, sizes = [0];
  const size = rows(mesh).reduce((n, { width, array }) => n + width * array.BYTES_PER_ELEMENT, 0);
  expect(size * mesh.count).toBeGreaterThan(75e6);
  const out: Crown[] = [];
  function* work() {
    let seen = 0, frame = 0;
    const real = () => {
      let bytes = patched(mesh);
      for (; seen < out.length; seen++) bytes += rows(out[seen].mesh).reduce((n, { array }) => n + array.byteLength, 0);
      if (frames !== frame) sizes.push(0);
      frame = frames;
      sizes[sizes.length - 1] += bytes;
      return bytes;
    };
    for (const said of parted(all, slot => slot % 2, 2, undefined, part => out.push(part))) {
      // What a step says it made ready is what it did.
      expect(real()).toBeLessThanOrEqual(said);
      yield said;
    }
  }
  await spread(work());
  expect(Math.max(...sizes)).toBeLessThan(4.1e6);
  expect(sizes.length).toBeGreaterThan(25);
  expect(mesh.count + out.reduce((n, part) => n + part.mesh.count, 0)).toBe(950_000);
  for (const [k, part] of [all, ...out].entries()) {
    let wrong = 0;
    for (let n = 0; n < part.mesh.count; n++) if (part.held[n] % 2 !== (k ? 1 : 0) || part.mesh.instanceMatrix.array[16 * n] !== part.held[n]) wrong++;
    expect(wrong).toBe(0);
  }
}, 30_000);

it("gives a frame no step that would take it past its share, were it as long as the last", async () => {
  let now = 0;
  vi.spyOn(performance, "now").mockImplementation(() => now);
  const worked = async (steps: number[], since = 0) => {
    const each = [0];
    now = frames = 0;
    await spread(function* () {
      for (const step of steps) {
        now += step;
        each[frames] = (each[frames] ?? 0) + step;
        yield 0;
      }
    }(), since);
    return each;
  };
  try {
    expect(await worked([2, 2, 2, 2, 2])).toEqual([6, 4]);
    // One that is long by itself has the frame alone, and what was done before counts.
    expect(await worked([7, 1, 1])).toEqual([7, 2]);
    expect(await worked([1, 1, 1], -5)).toEqual([1, 2]);
  } finally {
    vi.restoreAllMocks();
  }
});

it("closes the gaps of a crown by a few uploads, none past its new end", () => {
  const all = crown(20_000), { mesh } = all, slots = Uint32Array.from({ length: 6000 }, (_, k) => k < 3000 ? 5 * k : 14_000 + k);
  let calls = 0;
  for (const _ of closed(all, slots)) {
    for (const { from, width } of rows(mesh)) for (const { start, count } of from.updateRanges) {
      calls++;
      expect(start + count).toBeLessThanOrEqual(mesh.count * width);
    }
    patched(mesh);
  }
  expect(mesh.count).toBe(14_000);
  // One stretch of gaps, in each of the three rows a leaf has.
  expect(calls).toBeLessThan(10);
  const left = new Set(all.held.subarray(0, mesh.count));
  expect([left.size, slots.some(slot => left.has(slot))]).toEqual([14_000, false]);
});
