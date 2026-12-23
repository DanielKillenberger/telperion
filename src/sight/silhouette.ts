/* What one leaf, flower or leaf card hides, from its own mesh and outline
 * (./index), and many placements of one as the pieces of a crown (./crown). */

/** The outline a texture cuts into a mesh: RGBA bytes, as `ImageData` or a
 * `DataTexture`'s image holds them. */
export interface LeafAlpha {
  width: number; height: number; data: ArrayLike<number>;
  /** The byte of a texel that holds the outline: 3, the alpha, unless said
   * otherwise. Three.js reads an `alphaMap` from 1, the green. */
  channel?: number;
  /** The share, 0 to 1, below which a texel is left out; a half by default. */
  cutoff?: number;
  /** Whether the first row is the top of the texture (v = 1), as in an image a
   * browser loaded. It is the texture's own `flipY`. */
  flipY?: boolean;
}
/** The mesh of one leaf or card. Without `indices` every three vertices are a
 * triangle; without `alpha` the mesh is the outline. */
export interface LeafMesh { positions: ArrayLike<number>; indices?: ArrayLike<number>; uv?: ArrayLike<number>; alpha?: LeafAlpha }
/** One leaf at scale one: the area of its silhouette averaged over every
 * direction, the middle of its surface, how far it reaches from there, and
 * how its surface is shared between the three axes it may face. */
export interface LeafMeasure { area: number; centre: [number, number, number]; radius: number; facing: [number, number, number] }
/** What hides in a crown, in the tree's own space: for each piece a position,
 * its mean silhouette in square metres and how far it reaches in metres. */
export interface Pieces { positions: ArrayLike<number>; areas: ArrayLike<number>; radii: ArrayLike<number> }

const VIEWS = 48, EDGE = 96;

/** Measures one leaf. It is drawn from directions spread evenly over half a
 * sphere, the other half showing the same outlines, into a square of `EDGE`
 * points a side: a flat blade hides half its area on average, a needle shoot
 * far less, because its needles hide each other. */
export function measureLeaf(mesh: LeafMesh): LeafMeasure {
  const P = mesh.positions, count = P.length / 3, indices = mesh.indices ?? Uint32Array.from({ length: count }, (_, i) => i);
  if (!Number.isInteger(count) || indices.length % 3 || !Array.prototype.every.call(P, Number.isFinite) || !Array.prototype.every.call(indices, i => i < count)) throw RangeError("sight: a leaf's mesh has three finite numbers a vertex and three of its vertices a triangle");
  if (mesh.alpha && mesh.uv?.length !== 2 * count) throw RangeError("sight: a leaf with an alpha has two texture coordinates a vertex");
  let surface = 0, radius = 0;
  const centre: [number, number, number] = [0, 0, 0], facing: [number, number, number] = [0, 0, 0];
  for (let k = 0; k < indices.length; k += 3) {
    const a = 3 * indices[k], b = 3 * indices[k + 1], c = 3 * indices[k + 2];
    const ex = P[b] - P[a], ey = P[b + 1] - P[a + 1], ez = P[b + 2] - P[a + 2], fx = P[c] - P[a], fy = P[c + 1] - P[a + 1], fz = P[c + 2] - P[a + 2];
    const normal = [ey * fz - ez * fy, ez * fx - ex * fz, ex * fy - ey * fx], area = Math.hypot(...normal);
    if (!area) continue;
    surface += area;
    for (let x = 0; x < 3; x++) {
      centre[x] += area * (P[a + x] + P[b + x] + P[c + x]) / 3;
      facing[x] += normal[x] ** 2 / area;
    }
  }
  if (!surface) return { area: 0, centre, radius, facing };
  for (let x = 0; x < 3; x++) { centre[x] /= surface; facing[x] /= surface; }
  for (let i = 0; i < P.length; i += 3) radius = Math.max(radius, Math.hypot(P[i] - centre[0], P[i + 1] - centre[1], P[i + 2] - centre[2]));
  const flat = new Float64Array(2 * count), scale = EDGE / (2 * radius);
  let filled = 0;
  for (let view = 0; view < VIEWS; view++) {
    // A spiral of even steps in height is even over the sphere (Archimedes).
    const h = (view + 0.5) / VIEWS, r = Math.sqrt(1 - h * h), turn = view * Math.PI * (3 - Math.sqrt(5)), cos = Math.cos(turn), sin = Math.sin(turn);
    for (let i = 0, j = 0; i < P.length; i += 3, j += 2) {
      const x = P[i] - centre[0], y = P[i + 1] - centre[1], z = P[i + 2] - centre[2];
      flat[j] = EDGE / 2 + scale * (cos * z - sin * x);
      flat[j + 1] = EDGE / 2 + scale * (r * y - h * (sin * z + cos * x));
    }
    filled += drawn(flat, indices, mesh);
  }
  return { area: filled / VIEWS / scale ** 2, centre, radius, facing };
}

/** The points of the square that the leaf covers in one view. */
function drawn(flat: Float64Array, indices: ArrayLike<number>, { uv, alpha }: LeafMesh): number {
  const seen = new Uint8Array(EDGE * EDGE);
  let count = 0;
  for (let k = 0; k < indices.length; k += 3) {
    const a = indices[k], b = indices[k + 1], c = indices[k + 2];
    const ax = flat[2 * a], ay = flat[2 * a + 1], bx = flat[2 * b] - ax, by = flat[2 * b + 1] - ay, cx = flat[2 * c] - ax, cy = flat[2 * c + 1] - ay;
    const twice = bx * cy - by * cx;
    if (!twice) continue;
    const top = Math.min(EDGE, ay + Math.max(0, by, cy)), right = Math.min(EDGE, ax + Math.max(0, bx, cx)), left = Math.max(0, Math.ceil(ax + Math.min(0, bx, cx) - 0.5));
    for (let y = Math.max(0, Math.ceil(ay + Math.min(0, by, cy) - 0.5)); y + 0.5 <= top; y++) for (let x = left; x + 0.5 <= right; x++) {
      const px = x + 0.5 - ax, py = y + 0.5 - ay, u = (px * cy - py * cx) / twice, v = (bx * py - by * px) / twice;
      if (u < 0 || v < 0 || u + v > 1 || seen[y * EDGE + x] || (alpha && uv && !solid(alpha, uv, a, b, c, u, v))) continue;
      seen[y * EDGE + x] = 1;
      count++;
    }
  }
  return count;
}

/** Whether the outline fills a point of triangle `a b c`. */
function solid({ width, height, data, channel = 3, cutoff = 0.5, flipY }: LeafAlpha, uv: ArrayLike<number>, a: number, b: number, c: number, u: number, v: number): boolean {
  const along = (k: 0 | 1) => uv[2 * a + k] * (1 - u - v) + uv[2 * b + k] * u + uv[2 * c + k] * v;
  const texel = (at: number, edge: number) => Math.min(edge - 1, Math.max(0, Math.floor(edge * at)));
  return data[4 * (texel(flipY ? 1 - along(1) : along(1), height) * width + texel(along(0), width)) + channel] >= 255 * cutoff;
}

/** `count` placements of one mesh as pieces, `matrix(i)` the sixteen
 * column-major numbers of placement `i`. */
export function placedPieces(mesh: LeafMesh, count: number, matrix: (i: number) => ArrayLike<number>): Pieces {
  const { area, centre: [x, y, z], radius, facing } = measureLeaf(mesh);
  const positions = new Float32Array(3 * count), areas = new Float32Array(count), radii = new Float32Array(count);
  for (let i = 0; i < count; i++) {
    const m = matrix(i), a = Math.hypot(m[0], m[1], m[2]), b = Math.hypot(m[4], m[5], m[6]), c = Math.hypot(m[8], m[9], m[10]);
    for (let k = 0; k < 3; k++) positions[3 * i + k] = m[k] * x + m[4 + k] * y + m[8 + k] * z + m[12 + k];
    // A face grows by the two axes it lies along.
    areas[i] = area * Math.sqrt(facing[0] * (b * c) ** 2 + facing[1] * (a * c) ** 2 + facing[2] * (a * b) ** 2);
    radii[i] = radius * Math.max(a, b, c);
  }
  return { positions, areas, radii };
}

/** A game's own leaves as `createSight` takes them: the mesh of one leaf or
 * card, and its placements in the tree's own space, sixteen column-major
 * numbers each, as `InstancedMesh.instanceMatrix.array` holds them. */
export function leafPieces(mesh: LeafMesh, matrices: ArrayLike<number>): Pieces {
  if (matrices.length % 16) throw RangeError("sight: leaf matrices are sixteen numbers each");
  const m = new Float64Array(16);
  return placedPieces(mesh, matrices.length / 16, i => {
    for (let k = 0; k < 16; k++) m[k] = matrices[16 * i + k];
    return m;
  });
}
