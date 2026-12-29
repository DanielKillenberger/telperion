/* The worker that cuts a tree (`packages/three/cut.ts` starts it): one core of
 * its own, which grows the page's tree once more and holds it, tells for each
 * cut which triangles and leaves fall, and makes the faces the tool left. */
import { finite, wire } from "./wire";
import { faces, lots, type CutFaces, type CutLot, type CutPart } from "./lots";
import type { Family } from "./presets";
import { wasmSource } from "../wasm-source";

export type { CutFaces, CutLot, CutPart, LotPart } from "./lots";

/** A tool by name, or the eleven numbers of one of the caller's own, in
 * metres: `packages/three/README.md` lists them. */
export type CutTool = "chainsaw" | "handsaw" | "axe" | "break" | readonly [
  strokeDepth: number, strokeSpacing: number, strokeRadius: number, step: number, hinge: number,
  chip: number, chipLean: number, chipSides: number, splinter: number, splinterWidth: number, tornBark: number];
/** What a cut takes: all that lies behind every one of these planes, each a
 * point on it and the way out, in the tree's own metres. */
export type CutRegion = readonly CutPlane[];
/** A point on a plane, and the way out of what lies behind it. */
export interface CutPlane { point: readonly [number, number, number]; normal: readonly [number, number, number] }
/** What a cut is made with beside its tool. */
export interface CutOptions {
  /** The lightest stem that is a piece of its own, in kilograms: 1 unless said,
   * chosen by eye and not sourced. All lighter ones come in one last piece. */
  smallest?: number;
  /** What those come to lie on, in the tree's own space: the level its trunk
   * stands at unless said. */
  ground?: CutPlane;
}

/** One chunk's triangles: all stay (0), all fall with a stem (one more than
 * it), or what stays and what goes on being drawn from it by the heaviest. */
export type CutChunk = number | { stays: CutPart; falls?: CutPart };
export type CutBulk = readonly [kg: number, x: number, y: number, z: number];
export interface CutMade {
  chunks: CutChunk[];
  /** The points of each chunk the divided triangles that stay fill. */
  added: number[];
  /** What still holds together as it falls, the heaviest first: its weight in
   * kilograms and its middle. The first `own` are pieces of their own. */
  stems: CutBulk[];
  own: number;
  /** The same of each piece: those, and one of all the other stems if there are any. */
  pieces: CutBulk[];
  /** The wood of every piece but the heaviest, in vertices of its own. */
  lots: { piece: number; lot: CutLot }[];
  /** For each thirtieth of a second where the others are by then: the middle
   * and the turn of each. */
  ways: Float32Array;
  /** Of each up to the last that falls one more than the stem it falls with, or
   * zero. */
  leaves: Uint32Array; flowers: Uint32Array; prickles: Uint32Array;
  faces: CutFaces;
  /** For each limb it ended the chunk, and a vertex of it. */
  seats: [chunk: number, vertex: number][];
  /** Those limbs, and the ones an earlier cut ended whose faces fall now, each
   * with its stem. */
  runs: [run: number, stem: number][];
  bared: [run: number, stem: number][];
}
/** What tells the held tree from another: how much each chunk holds and the
 * sum of its positions, and the placements. */
export interface CutHeld { chunks: [vertices: number, indices: number, sum: number][]; leaves: number; flowers: number; prickles: number }
export type CutRequest = { hold: Family } | { region: CutRegion; tool: CutTool } & CutOptions;
export type CutAnswer = { held: CutHeld } | { made: CutMade | null; more: boolean } | { faces: CutFaces } | { error: string };

interface Core {
  memory: WebAssembly.Memory;
  request_alloc(length: number): number; request_ptr(): number;
  metadata_ptr(): number; metadata_len(): number;
  cut_hold(): number; cut_make(): number; cut_face(fine: number): number;
  cut_ptr(field: number, chunk: number): number; cut_len(field: number, chunk: number): number;
}
const worker = self as unknown as { onmessage: (event: { data: CutRequest }) => void; postMessage(answer: CutAnswer, moved?: ArrayBufferLike[]): void };
let core: Promise<Core> | undefined;

async function load(): Promise<Core> {
  const source = await wasmSource(new URL("./telperion.wasm", import.meta.url));
  const bytes = source instanceof Response ? await source.arrayBuffer() : source as BufferSource;
  return (await WebAssembly.instantiate(bytes, { env: { now: () => performance.now() } })).instance.exports as unknown as Core;
}

/** What the core answers; a refusal is thrown by the core's own words. */
function answer(core: Core, code: number): unknown {
  const said = JSON.parse(new TextDecoder().decode(new Uint8Array(core.memory.buffer, core.metadata_ptr() >>> 0, core.metadata_len())));
  if (code) throw Error(`Tree core: ${said.error}`);
  return said;
}
function write(core: Core, text: string): void {
  const bytes = new TextEncoder().encode(text), code = core.request_alloc(bytes.length);
  if (code) answer(core, code);
  new Uint8Array(core.memory.buffer, core.request_ptr() >>> 0, bytes.length).set(bytes);
}

type Numbers = Float32Array | Uint32Array | Uint16Array | Int16Array;
const read = <T extends Numbers>(core: Core, type: new (b: ArrayBuffer, at: number, n: number) => T, field: number, chunk = 0, each = 1): T =>
  new type(core.memory.buffer as ArrayBuffer, core.cut_ptr(field, chunk) >>> 0, core.cut_len(field, chunk) * each).slice() as T;

/** The faces of the last cut, each for the piece its stem is in or is. */
function made(core: Core, fine: boolean, runs: CutMade["runs"], own: number): CutFaces {
  const rows = answer(core, core.cut_face(+fine)) as number[];
  const all = { rows, positions: read(core, Float32Array, 6), normals: read(core, Int16Array, 7), places: read(core, Float32Array, 8), indices: read(core, Uint32Array, 9), table: read(core, Float32Array, 10) };
  return faces(all, runs.map(([, stem]) => stem < own ? [stem, 0] : [own, stem - own]));
}
/** Every buffer in an answer, to be handed over. */
function buffers(of: unknown): ArrayBufferLike[] {
  if (ArrayBuffer.isView(of)) return [of.buffer];
  return of && typeof of === "object" ? Object.values(of).flatMap(buffers) : [];
}

/** Of each leaf, flower or prickle the stem it falls with (`CutMade.leaves`). */
function falls(core: Core, field: number): Uint32Array {
  const fallen = read(core, Uint32Array, field, 0, 2), all = new Uint32Array((fallen.at(-2) ?? -1) + 1);
  for (let k = 0; k < fallen.length; k += 2) all[fallen[k]] = fallen[k + 1] + 1;
  return all;
}
/** Several stems as one. */
function together(stems: readonly CutBulk[]): CutBulk {
  const kg = stems.reduce((sum, stem) => sum + stem[0], 0), middle = (c: 1 | 2 | 3) => stems.reduce((sum, stem) => sum + stem[0] * stem[c], 0) / kg;
  return [kg, middle(1), middle(2), middle(3)];
}

/** WebGL2 reads 0xffff in a 16-bit index buffer as a primitive restart. */
const indices = (of: Uint16Array) => of.includes(0xffff) ? new Uint32Array(of) : of;

worker.onmessage = async ({ data }) => {
  try {
    const held = await (core ??= load());
    if ("hold" in data) {
      write(held, wire(data.hold));
      worker.postMessage({ held: answer(held, held.cut_hold()) as CutHeld });
      return;
    }
    const { smallest = 1, ground = { point: [0, 0, 0], normal: [0, 1, 0] } } = data;
    write(held, JSON.stringify({ ...data, smallest, ground }, finite));
    const said = answer(held, held.cut_make()) as Omit<CutMade, "chunks" | "pieces" | "lots"> & { chunks: (number | [stem: number, indices: number, points: number][])[]; more: boolean } | null;
    if (!said) {
      worker.postMessage({ made: null, more: false });
      return;
    }
    const { more, own, stems, runs } = said, light = stems.slice(own), pieces = [...stems.slice(0, own), ...light.length ? [together(light)] : []];
    const wood = pieces.map((): Parameters<typeof lots>[0][number][] => []);
    const chunks = said.chunks.map((way, chunk): CutChunk => {
      if (typeof way === "number") return way;
      const all = read(held, Uint16Array, 1, chunk), points = read(held, Uint16Array, 3, chunk, 4);
      const parted: CutChunk = { stays: { index: indices(read(held, Uint16Array, 0, chunk)), points: read(held, Uint16Array, 2, chunk, 4) } };
      let index = 0, point = 0;
      for (const [stem, more, divided] of way) {
        const part = { index: all.subarray(index, index += more), points: points.subarray(point, point += 4 * divided) };
        if (stem < own && !stem) parted.falls = { index: indices(part.index.slice()), points: part.points.slice() };
        else if (stem < own) wood[stem].push({ ...part, chunk, stem: 0 });
        else wood[own].push({ ...part, chunk, stem: stem - own });
      }
      return parted;
    });
    const cut: CutMade = {
      ...said, chunks, pieces, lots: wood.flatMap((wood, piece) => lots(wood).map(lot => ({ piece, lot }))), ways: read(held, Float32Array, 11),
      leaves: falls(held, 4), flowers: falls(held, 5), prickles: falls(held, 12), faces: made(held, false, runs, own),
    };
    worker.postMessage({ made: cut, more }, buffers(cut));
    if (more) {
      const fine = made(held, true, runs, own);
      worker.postMessage({ faces: fine }, buffers(fine));
    }
  } catch (error) {
    worker.postMessage({ error: error instanceof Error ? error.message : String(error) });
  }
};
