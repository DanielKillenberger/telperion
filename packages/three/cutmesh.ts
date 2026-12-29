/* The meshes of a tree a cut parts: new index lists over the vertices it has,
 * wood with vertices of its own, and placements moved out of an instanced mesh. */
import { BufferAttribute, BufferGeometry, InstancedBufferAttribute, InstancedInterleavedBuffer, InstancedMesh, InterleavedBuffer, InterleavedBufferAttribute, Object3D, type Mesh, type Object3DEventMap, type TypedArray } from "three";

/** How many geometries draw from the same vertices. */
const users = new WeakMap<BufferGeometry, { count: number }>();
/** `geometry` as one that shares its vertices with `pool`: both renderers free
 * what a geometry lists as it goes, so only the last one lists them then. */
function sharing(geometry: BufferGeometry, pool: { count: number }): BufferGeometry {
  pool.count++;
  users.set(geometry, pool);
  const free = geometry.dispose;
  geometry.dispose = () => {
    geometry.dispose = free;
    if (--pool.count) for (const name of Object.keys(geometry.attributes)) geometry.deleteAttribute(name);
    geometry.dispose();
  };
  return geometry;
}
/** Some of the triangles of `from`, from the vertices it has. */
export function some(from: BufferGeometry, index: TypedArray): BufferGeometry {
  let pool = users.get(from);
  if (!pool) sharing(from, pool = { count: 0 });
  const made = new BufferGeometry();
  for (const [name, attribute] of Object.entries(from.attributes)) made.setAttribute(name, attribute);
  made.setIndex(new BufferAttribute(index, 1));
  made.boundingBox = from.boundingBox;
  made.boundingSphere = from.boundingSphere;
  return sharing(made, pool);
}

/** Frees a mesh and its geometry. The mesh goes first: with it
 * `WebGPURenderer` forgets what it drew it by, which on hearing that the
 * geometry goes would free the vertices others still draw from. */
export function free(mesh: Mesh): void {
  (mesh as Object3D<Object3DEventMap & { dispose: object }>).dispatchEvent({ type: "dispose" });
  mesh.geometry.dispose();
}

/** A mesh of cut faces by where each goes, which `ways` tells by its row. */
export function byRow(geometry: BufferGeometry, ways: ReadonlyMap<number, number>): [way: number, geometry: BufferGeometry][] {
  const [only, ...others] = new Set(ways.values());
  if (!others.length) return [[only, geometry]];
  const row = geometry.getAttribute("aCut").array, { array } = geometry.index!, made: [number, BufferGeometry][] = [];
  for (const way of [only, ...others]) {
    const index = new Uint32Array(array.length);
    let count = 0;
    for (let k = 0; k < array.length; k++) if (ways.get(row[4 * array[k]]) === way) index[count++] = array[k];
    if (count) made.push([way, some(geometry, index.slice(0, count))]);
  }
  geometry.dispose();
  return made;
}

/** `made` drawn as `from` is. */
export function like<M extends Mesh>(made: M, from: Mesh): M {
  Object3D.prototype.copy.call(made, from, false);
  made.customDepthMaterial = from.customDepthMaterial;
  made.customDistanceMaterial = from.customDistanceMaterial;
  made.onBeforeRender = from.onBeforeRender;
  return made;
}
/** What a renderer uploads for `geometry`. */
export function bytes({ attributes, index }: BufferGeometry): number {
  return [...new Set([...Object.values(attributes), ...index ? [index] : []].map(({ array }) => array))].reduce((n, { byteLength }) => n + byteLength, 0);
}
const room = <T extends TypedArray>(of: T, length: number) => new (of.constructor as new (length: number) => T)(length);

/** Milliseconds of work, and bytes to upload, one frame is given. */
const WORK = 6.5;
export const BYTES = 3e6;
/** Placements a step goes over without a look at the clock. */
const STEP = 1 << 13;
export const frame = () => new Promise<void>(done => {
  if (typeof requestAnimationFrame === "undefined" || document.hidden) setTimeout(done);
  else requestAnimationFrame(() => done());
});
/** Runs `work`, each step of which says how many bytes it has made ready, a
 * frame's worth at a time: a step is counted on to take as long as the one
 * before. What the first of them has done already began at `since`. */
export async function spread(work: Iterable<number>, since = performance.now()): Promise<void> {
  let ready = 0, last = since;
  for (const more of work) {
    const now = performance.now(), next = now + now - last;
    ready += more;
    last = now;
    if (next - since < WORK && ready < BYTES) continue;
    await frame();
    since = last = performance.now();
    ready = 0;
  }
}

/** Some vertices of a geometry, or points between two each of them, and the
 * stem they are on (`LotPart`). */
export interface Part { geometry: BufferGeometry; count: number; stem?: number; runs?: Uint32Array; points?: Uint16Array }

/** Rows of `width` numbers as whole words, whatever the numbers are, and how
 * many a row has: a loop over one kind of array is several times as fast. */
function words({ buffer, byteOffset, byteLength, BYTES_PER_ELEMENT }: TypedArray, width: number) {
  const row = width * BYTES_PER_ELEMENT;
  return row % 4 ? { all: new Uint16Array(buffer, byteOffset, byteLength / 2), each: row / 2 }
    : { all: new Uint32Array(buffer, byteOffset, byteLength / 4), each: row / 4 };
}
type Words = ReturnType<typeof words>;
/** Copies `long` rows of `from`, `start` the first, to where row `at` is. */
function carry({ all: into, each }: Words, at: number, { all: from }: Words, start: number, long: number): void {
  const end = (start + long) * each;
  if (long > 7) into.set(from.subarray(start * each, end), at * each);
  else for (let c = start * each, to = at * each; c < end;) into[to++] = from[c++];
}
/** `count` points in lots of whole triangles, each about as much as a frame uploads. */
export function* pieces(count: number): Iterable<number> {
  for (; count > 0; count -= 12288) yield Math.min(count, 12288);
}
/** Parts of points, as many at a time as `counts` says. */
export function* dealt(parts: readonly Part[], counts: Iterable<number>): Iterable<Part[]> {
  const rest = parts.slice();
  for (let count of counts) {
    const some: Part[] = [];
    while (count) {
      const { geometry, points } = rest.shift()!, all = points!.length / 4, taken = Math.min(count, all);
      if (taken) some.push({ geometry, count: taken, points: points!.subarray(0, 4 * taken) });
      if (taken < all) rest.unshift({ geometry, count: all - taken, points: points!.subarray(4 * taken) });
      count -= taken;
    }
    yield some;
  }
}
/** Gives `geometry` its `aShade` and its `aStem` from rows of eight bytes: one
 * buffer, since WebGPU gives a mesh eight. */
export function stemmed(geometry: BufferGeometry, rows: InterleavedBuffer): void {
  for (const [k, name] of ["aShade", "aStem"].entries()) geometry.setAttribute(name, new InterleavedBufferAttribute(rows, 4, 4 * k, true));
}
/** `shade` as such rows, with the stem of each. */
export function rowed(shade: TypedArray, stem: (row: number) => number): Uint8Array {
  const { all } = words(shade, 4), rows = new Uint32Array(2 * all.length);
  for (let k = 0; k < all.length; k++) {
    rows[2 * k] = all[k];
    rows[2 * k + 1] = stem(k);
  }
  return new Uint8Array(rows.buffer);
}
/** `parts` one after another over vertices of their own, a step for each of
 * their attributes. With `stems` each vertex names its own. */
export function* filled(parts: readonly Part[], stems = false): Generator<number, BufferGeometry> {
  const count = parts.reduce((n, { count }) => n + count, 0), made = new BufferGeometry();
  for (const [name, { array, itemSize, normalized }] of Object.entries(parts[0].geometry.attributes)) {
    const into = room(array, count * itemSize), whole = words(into, itemSize), rides = name === "aLimbId", turns = name === "aBark";
    let row = 0;
    for (const { geometry, runs, points } of parts) {
      const from = geometry.attributes[name].array;
      if (runs) {
        const all = words(from as TypedArray, itemSize);
        for (let k = 0; k < runs.length; row += runs[k + 1], k += 2) carry(whole, row, all, runs[k], runs[k + 1]);
        continue;
      }
      const of = points!, shares = new Float32Array(of.buffer, of.byteOffset, of.length / 2);
      for (let p = 0; p < of.length; p += 4, row++) {
        if (p % 8192 === 0) yield 0;
        // A limb's name has no middle, and the turn round the bark ends where it starts.
        const share = rides ? 0 : shares[p / 2 + 1];
        for (let c = 0, at = row * itemSize, i = of[p] * itemSize, j = of[p + 1] * itemSize; c < itemSize; c++) {
          const a = from[i++], b = from[j++], turn = turns && c === 1 && Math.abs(b - a) > 32767 ? 65536 * Math.sign(a - b) : 0;
          into[at++] = a + (b + turn - a) * share;
        }
      }
    }
    if (stems && name === "aShade") {
      let part = 0, end = parts[0].count;
      stemmed(made, new InterleavedBuffer(rowed(into, row => {
        while (row >= end) end += parts[++part].count;
        return parts[part].stem ?? 0;
      }), 8));
    } else made.setAttribute(name, new BufferAttribute(into, itemSize, normalized));
    yield 0;
  }
  return made;
}

/** One mesh of leaves or flowers, and which of the held tree's each of its
 * places has. */
export interface Crown { mesh: InstancedMesh; held: Uint32Array }

export function numbered(count: number): Uint32Array {
  const made = new Uint32Array(count);
  for (let k = 0; k < count; k++) made[k] = k;
  return made;
}

/** What holds a row for every placement of a mesh. */
interface Rows { array: TypedArray; width: number; from: InstancedBufferAttribute | InstancedInterleavedBuffer }
export function rows({ instanceMatrix, instanceColor, geometry }: InstancedMesh): Rows[] {
  const all = new Set<Rows["from"]>([instanceMatrix, ...instanceColor ? [instanceColor] : []]);
  for (const attribute of Object.values(geometry.attributes)) {
    const held: object = attribute instanceof InterleavedBufferAttribute ? attribute.data : attribute;
    if (held instanceof InstancedBufferAttribute || held instanceof InstancedInterleavedBuffer) all.add(held);
  }
  return [...all].map(from => ({ array: from.array, width: from instanceof InstancedBufferAttribute ? from.itemSize : from.stride, from }));
}

/** The rows of a flower that becomes fruit with its stem's name behind each, as
 * the last number of `aOrigin`: `WebGPURenderer` has no attribute left for it. */
function wider(rows: TypedArray, width: number, stem: (row: number) => number): Float32Array {
  const made = new Float32Array(rows.length / width * (width + 1));
  for (let k = 0; k * width < rows.length; k++) {
    made.set(rows.subarray(k * width, (k + 1) * width), k * (width + 1));
    made[k * (width + 1) + width] = stem(k);
  }
  return made;
}
/** The placements `slots` of `mesh` as a mesh of their own, a step for each of
 * their rows. Where `stem` says so, each names its own. */
export function* copied(mesh: InstancedMesh, slots: Uint32Array, stem?: (slot: number) => number): Generator<number, InstancedMesh> {
  const own = new Map<object, Rows["from"] | InterleavedBuffer>(), { attributes, index } = mesh.geometry, geometry = new BufferGeometry();
  for (const { array, width, from } of rows(mesh)) {
    const into = room(array, slots.length * width), whole = words(into, width), all = words(array, width);
    for (let k = 0, from = 0, next = STEP; k < slots.length; from = k) {
      if (k > next) {
        next = k + STEP;
        yield 0;
      }
      while (++k < slots.length && slots[k] === slots[k - 1] + 1);
      carry(whole, from, all, slots[from], k - from);
    }
    const named = stem && ((row: number) => stem(slots[row]));
    own.set(from, named && from === attributes.aShade ? new InstancedInterleavedBuffer(rowed(into, named), 8)
      : named && from instanceof InstancedInterleavedBuffer ? new InstancedInterleavedBuffer(wider(into, width, named), width + 1)
      : from instanceof InstancedBufferAttribute ? new InstancedBufferAttribute(into, width, from.normalized) : new InstancedInterleavedBuffer(into, width));
    yield 0;
  }
  for (const [name, of] of Object.entries(attributes)) {
    if (stem && name === "aShade") stemmed(geometry, own.get(of as InstancedBufferAttribute) as InstancedInterleavedBuffer);
    else if (of instanceof InterleavedBufferAttribute) {
      const { data } = of;
      // What the vertices of a cone have beside each other stays so: a mesh has eight buffers.
      if (!own.has(data)) own.set(data, new InterleavedBuffer(data.array.slice(), data.stride));
      geometry.setAttribute(name, new InterleavedBufferAttribute(own.get(data) as InterleavedBuffer, of.itemSize + Number(!!stem && name === "aOrigin"), of.offset, of.normalized));
    } else geometry.setAttribute(name, own.get(of) as InstancedBufferAttribute ?? of.clone());
  }
  geometry.setIndex(index!.clone());
  const made = like(new InstancedMesh(geometry, mesh.material, 0), mesh);
  made.instanceMatrix = own.get(mesh.instanceMatrix) as InstancedBufferAttribute;
  if (mesh.instanceColor) made.instanceColor = own.get(mesh.instanceColor) as InstancedBufferAttribute;
  made.count = slots.length;
  made.boundingBox = mesh.boundingBox;
  made.boundingSphere = mesh.boundingSphere;
  return made;
}
/** The bytes of one placement of `mesh`. */
const each = (mesh: InstancedMesh) => rows(mesh).reduce((n, { array, width }) => n + width * array.BYTES_PER_ELEMENT, 0);

/** Parts `crown` by `way`, which says of each of the held tree's placements
 * where it goes. The way most go keeps its mesh, and is the answer; each other's
 * go to `out` in meshes of a frame's worth. With `stem` those of the last way
 * name their own. */
export function* parted(crown: Crown, way: (held: number) => number, ways: number, stem: ((held: number) => number) | undefined, out: (part: Crown, way: number) => void): Generator<number, number> {
  const { mesh, held } = crown, { count } = mesh, size = each(mesh), goes = new Uint32Array(count), counts = new Uint32Array(ways);
  for (let slot = 0; slot < count; slot++) {
    counts[goes[slot] = way(held[slot])]++;
    if (slot % STEP === 0) yield 0;
  }
  // What names its stems needs a mesh of its own.
  const keeps = counts.indexOf(Math.max(...stem ? counts.subarray(0, -1) : counts)), slots = Array.from(counts, (count, k) => new Uint32Array(k === keeps ? 0 : count));
  const moved = new Uint32Array(count - counts[keeps]), at = new Uint32Array(ways);
  for (let slot = 0, k = 0; slot < count; slot++) {
    const to = goes[slot];
    if (to !== keeps) slots[to][at[to]++] = moved[k++] = slot;
    if (slot % STEP === 0) yield 0;
  }
  const most = Math.floor(BYTES / size);
  for (const [to, all] of slots.entries()) for (let from = 0; from < all.length; from += most) {
    const some = all.subarray(from, from + most), part = yield* copied(mesh, some, stem && to === ways - 1 ? slot => stem(held[slot]) : undefined);
    out({ mesh: part, held: some.map(slot => held[slot]) }, to);
    yield bytes(part.geometry) + part.instanceMatrix.array.byteLength + (part.instanceColor?.array.byteLength ?? 0);
  }
  yield* closed(crown, moved);
  return keeps;
}

/** Takes the placements `slots`, in ascending order, out of `crown`: what
 * stands last fills the gaps. */
export function* closed({ mesh, held }: Crown, slots: Uint32Array): Iterable<number> {
  const all = rows(mesh).map(row => ({ ...row, ...words(row.array, row.width) })), size = each(mesh);
  // A call that uploads costs as much as so many bytes: nearer gaps go in one.
  const CALLS = 8000 * all.length, NEAR = CALLS / size;
  for (let to = slots.length; to;) {
    let from = to, cost = 0;
    const spans: [number, number][] = [];
    for (; from && cost < BYTES / 2 && to - from < STEP / 2; from--) {
      const slot = slots[from - 1], span = spans.at(-1);
      // Past the end by then.
      if (slot >= mesh.count - (to - from) - 1) continue;
      if (span && span[0] - slot < NEAR) {
        cost += size * (span[0] - slot);
        span[0] = slot;
      } else {
        cost += size + CALLS;
        spans.push([slot, slot + 1]);
      }
    }
    // From the last on, so that whatever stands behind a gap is one that stays.
    for (let k = to; k-- > from;) {
      const slot = slots[k], end = --mesh.count;
      if (slot === end) continue;
      held[slot] = held[end];
      for (const row of all) carry(row, slot, row, end, 1);
    }
    for (const { from, width } of all) {
      for (const [start, end] of spans) if (start < mesh.count) from.addUpdateRange(start * width, (Math.min(end, mesh.count) - start) * width);
      if (from.updateRanges.length) from.needsUpdate = true;
    }
    to = from;
    yield cost;
  }
}
