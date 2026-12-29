/* A cut's wood and faces made ready for the page in the worker, so that it only
 * copies and uploads: wood that leaves the tree's vertices behind, in lots of
 * vertices of its own, and the faces with every number a vertex is drawn by. */

/** Some of a chunk's triangles, with the points of the divided ones, two
 * vertices and the share of the way between them each. */
export interface CutPart { index: Uint16Array | Uint32Array; points: Uint16Array }
/** Wood drawn from vertices of its own: some of a chunk's or points between
 * them, one part after another, and the triangles over all of them. `stem`
 * counts the piece's own stems. */
export interface CutLot { index: Uint16Array | Uint32Array; parts: LotPart[] }
/** `runs` are vertices that stand together, the first and how many. */
export interface LotPart { chunk: number; stem: number; count: number; runs?: Uint32Array; points?: Uint16Array }

/** The most vertices a lot of several parts has: WebGL2 reads 0xffff in a
 * 16-bit index as a restart. */
const MOST = 65535;
/** Marks the vertices `index` has in `to`, and tells the first and the last.
 * This and the next two are functions of their own to be compiled early: they
 * go over every number. */
function marked(index: CutPart["index"], to: Uint32Array): [low: number, high: number] {
  let low = to.length, high = 0;
  for (let k = 0; k < index.length; k++) {
    const v = index[k];
    to[v] = 1;
    if (v < low) low = v;
    if (v > high) high = v;
  }
  return [low, high];
}
/** Numbers the marked vertices in the order they had, for what grew together
 * stands together, and writes the runs of them. */
function named(to: Uint32Array, low: number, high: number, runs: Uint32Array): [count: number, ends: number] {
  let count = 0, ends = 0, first = -1;
  for (let v = low; v <= high + 1; v++) {
    if (v <= high && to[v]) {
      to[v] = count++;
      if (first < 0) first = v;
    } else if (first >= 0) {
      runs[ends++] = first;
      runs[ends++] = v - first;
      first = -1;
    }
  }
  return [count, ends];
}
function renamed(index: CutPart["index"], to: Uint32Array, first: number, all: Uint32Array, at: number): void {
  for (let k = 0; k < index.length; k++) all[at + k] = first + to[index[k]];
}
/** The triangles and divided triangles of `wood` over vertices of their own. */
export function lots(wood: readonly (CutPart & { chunk: number; stem: number })[]): CutLot[] {
  const made: CutLot[] = [], all = new Uint32Array(wood.reduce((n, { index, points }) => n + index.length + points.length / 4, 0));
  const to = new Uint32Array(65536), runs = new Uint32Array(65536);
  let parts: LotPart[] = [], used = 0, at = 0, from = 0;
  const close = () => {
    if (at > from) made.push({ index: used > MOST ? all.slice(from, at) : new Uint16Array(all.subarray(from, at)), parts });
    parts = [];
    used = 0;
    from = at;
  };
  const add = (part: LotPart) => {
    if (used && used + part.count > MOST) close();
    parts.push(part);
    used += part.count;
  };
  for (const { chunk, stem, index, points } of wood) {
    if (index.length) {
      const [low, high] = marked(index, to), [count, ends] = named(to, low, high, runs);
      add({ chunk, stem, count, runs: runs.slice(0, ends) });
      renamed(index, to, used - count, all, at);
      at += index.length;
      to.fill(0, low, high + 1);
    }
    const count = points.length / 4;
    if (!count) continue;
    add({ chunk, stem, count, points: points.slice() });
    for (let first = used - count; first < used; first++) all[at++] = first;
  }
  close();
  return made;
}

/** What the core says of the faces of one cut: `places` holds three numbers a
 * vertex, the start of its face's row in `table`, the share of the way out and
 * the side of the cut; `normals` the normal and the share of the sky; `rows`
 * where the row of each face starts. */
export interface CoreFaces { positions: Float32Array; normals: Int16Array; places: Float32Array; indices: Uint32Array; table: Float32Array; rows: number[] }
/** The faces of one cut as the page draws them. `looks` is the normal of the
 * stump's side and `backs` of the other, `cut` what `places` was and the years
 * of the wood, `shade` the `aShade` and the `aStem` of each vertex; `firsts` the
 * first vertex of each face. `sides` are the triangles by where they show: on
 * the stump (-1) or on a piece. */
export interface CutFaces {
  positions: Float32Array; looks: Float32Array; backs: Float32Array; cut: Float32Array; shade: Uint8Array;
  table: Float32Array; rows: number[]; firsts: number[]; sides: [to: number, index: Uint32Array][];
}

/** The core's faces made ready. `ways` says of each the piece it goes with, and
 * the stem it ends there. */
export function faces({ positions, normals, places, indices, table, rows }: CoreFaces, ways: readonly (readonly [piece: number, stem: number])[]): CutFaces {
  const count = positions.length / 3, looks = new Float32Array(3 * count), backs = new Float32Array(3 * count), cut = new Float32Array(4 * count);
  const shade = new Uint8Array(8 * count), stems = new Uint32Array(shade.buffer);
  const firsts: number[] = [];
  for (let v = 0; v < count; v++) {
    const row = places[3 * v], out = places[3 * v + 1];
    while (firsts.length < rows.length && rows[firsts.length] <= row) firsts.push(v);
    for (let c = 0; c < 3; c++) {
      backs[3 * v + c] = -(looks[3 * v + c] = normals[4 * v + c] / 32767);
      cut[4 * v + c] = places[3 * v + c];
    }
    // The years the wood has, of which the outline has none left.
    cut[4 * v + 3] = (1 - out) * Math.min(table[row + 32], 131000);
    shade[8 * v] = 255 * (1 - normals[4 * v + 3] / 32767) + 0.5;
    stems[2 * v + 1] = ways[firsts.length - 1][1];
  }
  while (firsts.length < rows.length) firsts.push(count);
  // Each face's triangles stand together, in the order of the faces.
  const goes = new Map<number, Uint32Array[]>();
  for (let face = 0, at = 0; face < rows.length; face++) {
    const from = at, end = firsts[face + 1] ?? count;
    while (at < indices.length && indices[at] < end) at++;
    const [piece] = ways[face];
    if (at > from) goes.set(piece, [...goes.get(piece) ?? [], indices.subarray(from, at)]);
  }
  const turned = [...goes].map(([piece, some]): [number, Uint32Array] => {
    const index = new Uint32Array(some.reduce((n, { length }) => n + length, 0));
    let at = 0;
    for (const face of some) for (let k = face.length; k--;) index[at++] = face[k];
    return [piece, index];
  });
  return { positions, looks, backs, cut, shade, table, rows, firsts, sides: [[-1, indices], ...turned] };
}
