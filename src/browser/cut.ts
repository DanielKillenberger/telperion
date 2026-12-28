/* The worker that cuts a tree (`packages/three/cut.ts` starts it): one core of
 * its own, which grows the page's tree once more and holds it, tells for each
 * cut which triangles and leaves fall, and makes the faces the tool left. */
import { finite, wire } from "./wire";
import type { Family } from "./presets";
import { wasmSource } from "../wasm-source";

/** A tool by name, or the eleven numbers of one of the caller's own, in
 * metres: `packages/three/README.md` lists them. */
export type CutTool = "chainsaw" | "handsaw" | "axe" | "break" | readonly [
  strokeDepth: number, strokeSpacing: number, strokeRadius: number, step: number, hinge: number,
  chip: number, chipLean: number, chipSides: number, splinter: number, splinterWidth: number, tornBark: number];
/** What a cut takes: all that lies behind every one of these planes, each a
 * point on it and the way out, in the tree's own metres. */
export type CutRegion = readonly { point: readonly [number, number, number]; normal: readonly [number, number, number] }[];

/** The faces of one cut as one mesh. `places` holds three numbers a vertex, the
 * start of its face's row in `table`, the share of the way out and the side of
 * the cut; `normals` the normal and the share of the sky; `rows` where the row
 * of each face starts. */
export interface CutFaces { positions: Float32Array; normals: Int16Array; places: Float32Array; indices: Uint32Array; table: Float32Array; rows: number[] }
/** One chunk's triangles: all stay (0), all fall (1), or what stays and what
 * falls, with the points of the divided ones, two vertices and the share of
 * the way between them each. */
export type CutChunk = 0 | 1 | { indices: [Uint16Array | Uint32Array, Uint16Array | Uint32Array]; divided: [Uint16Array, Uint16Array] };
export interface CutMade {
  chunks: CutChunk[];
  /** The points of each chunk the divided triangles that stay fill. */
  added: number[];
  leaves: Uint32Array; flowers: Uint32Array;
  faces: CutFaces;
  /** For each limb it ended the chunk, and a vertex of it. */
  seats: [chunk: number, vertex: number][];
  /** Those limbs, and the ones an earlier cut ended whose faces fall now. */
  runs: number[];
  bared: number[];
}
/** What tells the held tree from another: how much each chunk holds and the
 * sum of its positions, and the placements. */
export interface CutHeld { chunks: [vertices: number, indices: number, sum: number][]; leaves: number; flowers: number }
export type CutRequest = { hold: Family } | { region: CutRegion; tool: CutTool };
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

function faces(core: Core, fine: boolean): CutFaces {
  const rows = answer(core, core.cut_face(+fine)) as number[];
  return { rows, positions: read(core, Float32Array, 6), normals: read(core, Int16Array, 7), places: read(core, Float32Array, 8), indices: read(core, Uint32Array, 9), table: read(core, Float32Array, 10) };
}
const buffers = (of: object): ArrayBufferLike[] => Object.values(of).filter(ArrayBuffer.isView).map(view => view.buffer);

/** WebGL2 reads 0xffff in a 16-bit index buffer as a primitive restart. */
const indices = (of: Uint16Array) => of.includes(0xffff) ? Uint32Array.from(of) : of;

worker.onmessage = async ({ data }) => {
  try {
    const held = await (core ??= load());
    if ("hold" in data) {
      write(held, wire(data.hold));
      worker.postMessage({ held: answer(held, held.cut_hold()) as CutHeld });
      return;
    }
    write(held, JSON.stringify(data, finite));
    const said = answer(held, held.cut_make()) as { chunks: number[]; added: number[]; seats: [number, number][]; runs: number[]; bared: number[]; more: boolean } | null;
    if (!said) {
      worker.postMessage({ made: null, more: false });
      return;
    }
    const chunks = said.chunks.map((way, k): CutChunk => way < 2 ? way as 0 | 1 : {
      indices: [indices(read(held, Uint16Array, 0, k)), indices(read(held, Uint16Array, 1, k))],
      divided: [read(held, Uint16Array, 2, k, 4), read(held, Uint16Array, 3, k, 4)],
    });
    const made: CutMade = { chunks, added: said.added, seats: said.seats, runs: said.runs, bared: said.bared, leaves: read(held, Uint32Array, 4), flowers: read(held, Uint32Array, 5), faces: faces(held, false) };
    const parted = chunks.flatMap(c => typeof c === "object" ? [...c.indices, ...c.divided].map(a => a.buffer) : []);
    worker.postMessage({ made, more: said.more }, [...parted, ...buffers(made), ...buffers(made.faces)]);
    if (said.more) {
      const fine = faces(held, true);
      worker.postMessage({ faces: fine }, buffers(fine));
    }
  } catch (error) {
    worker.postMessage({ error: error instanceof Error ? error.message : String(error) });
  }
};
