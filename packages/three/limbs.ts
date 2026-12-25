/* A tree's limbs: the triangles of its own wood thick enough to wear their
 * bark, for a near tree whose thinner wood is drawn as gathered twigs
 * (`TreeOutput.steps.twigs`). */
import type { SurfaceChunk } from "telperion";

/** The most vertices of several chunks in one, so that none has index 0xffff,
 * which WebGL2 reads as a restart. */
const FULL = 0xffff;

/** The vertices and triangles one chunk gives to a chunk of limbs. */
interface Piece { chunk: SurfaceChunk; vertices: Uint32Array; indices: Uint16Array }

/** The triangles of `chunks` that stand on limbs of at least `under` metres in
 * radius, in as few chunks as hold them. */
export function limbsOf(chunks: readonly SurfaceChunk[], under: number): SurfaceChunk[] {
  const open: { pieces: Piece[]; vertices: number }[] = [];
  for (const chunk of chunks) {
    const piece = limbs(chunk, under), { length } = piece.vertices;
    if (!length) continue;
    if (!open.length || open.at(-1)!.vertices + length > FULL) open.push({ pieces: [], vertices: 0 });
    const last = open.at(-1)!;
    last.pieces.push(piece);
    last.vertices += length;
  }
  return open.map(({ pieces }) => joined(pieces));
}

function limbs(chunk: SurfaceChunk, under: number): Piece {
  const { barkChart, indices } = chunk, range = barkChart[3] / 65535 * 1024;
  const least = 65535 * Math.sqrt(under / range), thick = (v: number) => barkChart[4 * v + 2] >= least;
  const place = new Uint32Array(barkChart.length / 4), vertices = new Uint32Array(place.length), kept = new Uint16Array(indices.length);
  let count = 0, end = 0;
  for (let i = 0; i < indices.length; i += 3) {
    if (!thick(indices[i]) || !thick(indices[i + 1]) || !thick(indices[i + 2])) continue;
    for (let k = i; k < i + 3; k++) {
      const v = indices[k];
      if (!place[v]) {
        vertices[count] = v;
        place[v] = ++count;
      }
      kept[end++] = place[v] - 1;
    }
  }
  return { chunk, vertices: vertices.slice(0, count), indices: kept.slice(0, end) };
}

function joined(pieces: readonly Piece[]): SurfaceChunk {
  const all = <T extends Float32Array | Int16Array | Uint16Array | Uint8Array | Uint32Array>(of: (chunk: SurfaceChunk) => T, size: number): T => {
    const total = pieces.reduce((n, p) => n + p.vertices.length, 0) * size;
    const out = new (of(pieces[0].chunk).constructor as new (n: number) => T)(total);
    let to = 0;
    for (const { chunk, vertices } of pieces) {
      const from = of(chunk);
      for (const v of vertices) for (let k = 0; k < size; k++) out[to++] = from[v * size + k];
    }
    return out;
  };
  const indices = new Uint16Array(pieces.reduce((n, p) => n + p.indices.length, 0));
  let to = 0, base = 0;
  for (const piece of pieces) {
    for (const v of piece.indices) indices[to++] = v + base;
    base += piece.vertices.length;
  }
  return {
    positions: all(c => c.positions, 3), normals: all(c => c.normals, 2), indices,
    skyVisibility: all(c => c.skyVisibility, 1), barkAges: all(c => c.barkAges, 2), barkChart: all(c => c.barkChart, 4),
    ...(pieces[0].chunk.limbIds && { limbIds: all(c => c.limbIds!, 1) }),
  };
}
