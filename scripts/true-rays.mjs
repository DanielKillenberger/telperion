/* True rays through one tree or several (./sight-truth.mjs): every drawn wood
 * triangle and the outline of every drawn leaf, flower and fruit, each kind
 * under a search tree, so that a ray looks only at what stands near it.
 *
 * @typedef {import('../src/browser/core').TreeOutput} TreeOutput
 * @typedef {{ tree: TreeOutput, x?: number, z?: number }} Placed
 */

/** The drawn wood as flat triangles, and each drawn mesh with its placements.
 * A developing flower's petals and its fruit's skin are two meshes, each at
 * the scale its placement's word gives (docs/migration-0.2-flowers.md); a
 * placement marked by the top bit is a rachis and bears no flower. The stalks
 * of flowers, which a shader lays, are not among them.
 * @param {Placed[]} trees
 * @param {typeof import('../src/browser/leaf')} leaf */
function drawn(trees, leaf) {
  const chunks = trees.flatMap(({ tree, x = 0, z = 0 }) => tree.surface.chunks.map(c => ({ ...c, x, z })));
  const wood = new Float32Array(chunks.reduce((n, c) => n + c.indices.length, 0) * 3);
  let at = 0;
  for (const { positions, indices, x, z } of chunks) for (const i of indices) {
    wood[at++] = positions[3 * i] + x; wood[at++] = positions[3 * i + 1]; wood[at++] = positions[3 * i + 2] + z;
  }
  const meshes = trees.flatMap(({ tree: { foliage, organ }, x = 0, z = 0 }) => {
    const flower = i => organ.leaves[3 * i + 2] >>> 31 ? 0 : 1, grown = part => i => flower(i) * (organ.development[i] >>> 8 * part & 255) / 255;
    const of = part => organ.indices.filter((_, k) => Number(organ.coords[2 * organ.indices[k - k % 3]] === 2) === part);
    return [
      mesh(foliage, foliage.indices, () => 1, x, z, leaf),
      ...(!organ ? [] : organ.development ? [0, 1].map(part => mesh(organ, of(part), grown(part), x, z, leaf)) : [mesh(organ, organ.indices, flower, x, z, leaf)]),
    ];
  });
  return { wood, meshes: meshes.filter(m => m.mesh.length && m.at.length) };
}

/** One drawn mesh: its triangles, its texture coordinates and the matrix of
 * each placement of it. */
function mesh(d, indices, grown, x, z, { leafWords, leafTransform }) {
  const out = new Float64Array(indices.length * 3), uv = d.mask && new Float64Array(indices.length * 2), at = new Float64Array(d.leaves.length / 3 * 16);
  indices.forEach((i, k) => {
    for (let a = 0; a < 3; a++) out[3 * k + a] = d.positions[3 * i + a];
    if (uv) for (let a = 0; a < 2; a++) uv[2 * k + a] = d.mask.uv[2 * i + a];
  });
  for (let i = 0; i < at.length / 16; i++) {
    const m = leafTransform(leafWords(d.leaves, i), d.reference), size = grown(i);
    for (let c = 0; c < 12; c++) m[c] *= size;
    m[12] += x; m[14] += z;
    at.set(m, 16 * i);
  }
  return { mesh: out, uv, mask: d.mask, at };
}

/** The box of each triangle of `t`, six numbers each. @param {ArrayLike<number>} t */
function triangles(t) {
  const out = new Float64Array(t.length / 9 * 6);
  for (let k = 0, o = 0; k < t.length; k += 9, o += 6) for (let a = 0; a < 3; a++) {
    out[o + a] = Math.min(t[k + a], t[k + 3 + a], t[k + 6 + a]);
    out[o + 3 + a] = Math.max(t[k + a], t[k + 3 + a], t[k + 6 + a]);
  }
  return out;
}

/** The box of each placement of a mesh whose own box is `box`. */
function placements(at, box) {
  const out = new Float64Array(at.length / 16 * 6);
  for (let k = 0, o = 0; k < at.length; k += 16, o += 6) for (let a = 0; a < 3; a++) {
    let mid = at[k + 12 + a], half = 0;
    for (let c = 0; c < 3; c++) {
      mid += at[k + 4 * c + a] * (box[c] + box[3 + c]) / 2;
      half += Math.abs(at[k + 4 * c + a]) * (box[3 + c] - box[c]) / 2;
    }
    out[o + a] = mid - half; out[o + 3 + a] = mid + half;
  }
  return out;
}

const FAN = 4;
/** A search tree over boxes: they are sorted along a curve that fills space
 * (Morton), and every `FAN` in a row share a box, those boxes again, up to
 * one. Level 0 is the boxes themselves, `order` what each of them is. */
function searchTree(boxes) {
  const count = boxes.length / 6, lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let o = 0; o < boxes.length; o += 6) for (let a = 0; a < 3; a++) { lo[a] = Math.min(lo[a], boxes[o + a]); hi[a] = Math.max(hi[a], boxes[o + 3 + a]); }
  const keys = new Float64Array(count);
  for (let i = 0; i < count; i++) {
    let code = 0;
    const cell = [0, 1, 2].map(a => Math.min(255, Math.floor(256 * ((boxes[6 * i + a] + boxes[6 * i + 3 + a]) / 2 - lo[a]) / (hi[a] - lo[a] || 1))));
    for (let bit = 7; bit >= 0; bit--) for (let a = 0; a < 3; a++) code = 2 * code + (cell[a] >> bit & 1);
    keys[i] = code * 2 ** 28 + i;
  }
  keys.sort();
  const order = Uint32Array.from(keys, key => key % 2 ** 28), first = new Float64Array(boxes.length);
  // A hair wider, so that no rounding loses a ray that grazes a box.
  order.forEach((i, at) => { for (let a = 0; a < 3; a++) { first[6 * at + a] = boxes[6 * i + a] - 1e-6; first[6 * at + 3 + a] = boxes[6 * i + 3 + a] + 1e-6; } });
  const levels = [first];
  for (let below = first; below.length > 6;) {
    const up = new Float64Array(Math.ceil(below.length / 6 / FAN) * 6);
    for (let o = 0; o < up.length; o += 6) for (let a = 0; a < 3; a++) {
      up[o + a] = Infinity; up[o + 3 + a] = -Infinity;
      for (let c = FAN * o; c < Math.min(below.length, FAN * (o + 6)); c += 6) { up[o + a] = Math.min(up[o + a], below[c + a]); up[o + 3 + a] = Math.max(up[o + 3 + a], below[c + 3 + a]); }
    }
    levels.push(below = up);
  }
  return { levels, order };
}

/** Whether `test` holds for any box of the tree that the segment meets. */
function any({ levels, order }, ox, oy, oz, dx, dy, dz, test) {
  const ix = 1 / (dx || 1e-30), iy = 1 / (dy || 1e-30), iz = 1 / (dz || 1e-30);
  const look = (level, from, to) => {
    const B = levels[level];
    for (let i = from; i < to; i++) {
      const o = 6 * i, x0 = (B[o] - ox) * ix, x1 = (B[o + 3] - ox) * ix, y0 = (B[o + 1] - oy) * iy, y1 = (B[o + 4] - oy) * iy, z0 = (B[o + 2] - oz) * iz, z1 = (B[o + 5] - oz) * iz;
      if (Math.max(0, Math.min(x0, x1), Math.min(y0, y1), Math.min(z0, z1)) > Math.min(1, Math.max(x0, x1), Math.max(y0, y1), Math.max(z0, z1))) continue;
      if (level ? look(level - 1, FAN * i, Math.min(levels[level - 1].length / 6, FAN * (i + 1))) : test(order[i])) return true;
    }
    return false;
  };
  return order.length > 0 && look(levels.length - 1, 0, 1);
}

const hit = new Float64Array(2);
/** Whether the segment crosses triangle `k` of `t`; `hit` holds where. */
function crosses(t, k, ox, oy, oz, dx, dy, dz) {
  const ax = t[k], ay = t[k + 1], az = t[k + 2];
  const ex = t[k + 3] - ax, ey = t[k + 4] - ay, ez = t[k + 5] - az, fx = t[k + 6] - ax, fy = t[k + 7] - ay, fz = t[k + 8] - az;
  const hx = dy * fz - dz * fy, hy = dz * fx - dx * fz, hz = dx * fy - dy * fx, det = ex * hx + ey * hy + ez * hz;
  if (Math.abs(det) < 1e-14) return false;
  const sx = ox - ax, sy = oy - ay, sz = oz - az, u = (sx * hx + sy * hy + sz * hz) / det;
  if (u < 0 || u > 1) return false;
  const qx = sy * ez - sz * ey, qy = sz * ex - sx * ez, qz = sx * ey - sy * ex, v = (dx * qx + dy * qy + dz * qz) / det;
  if (v < 0 || u + v > 1) return false;
  const s = (fx * qx + fy * qy + fz * qz) / det;
  hit[0] = u; hit[1] = v;
  return s > 1e-6 && s < 1;
}

/** Whether a leaf's outline fills triangle `k` at `hit`. */
function solid({ uv, mask }, k) {
  if (!uv) return true;
  const at = 2 * k / 3, [u, v] = hit, w = 1 - u - v, { edge, texels } = mask;
  const texel = a => Math.min(edge - 1, Math.max(0, Math.floor(edge * (uv[at + a] * w + uv[at + 2 + a] * u + uv[at + 4 + a] * v))));
  return texels[4 * (texel(1) * edge + texel(0)) + 3] >= 128;
}

/** Makes `blocked(ox, oy, oz, dx, dy, dz)`: whether anything the trees draw
 * stands on the way from `o` to `o + d`.
 * @param {Placed[]} trees
 * @param {typeof import('../src/browser/leaf')} leaf
 * @returns {(ox: number, oy: number, oz: number, dx: number, dy: number, dz: number) => boolean} */
export function rays(trees, leaf) {
  const { wood, meshes } = drawn(trees, leaf), limbs = searchTree(triangles(wood));
  const leaves = meshes.map(m => {
    const own = searchTree(triangles(m.mesh));
    return { ...m, own, placed: searchTree(placements(m.at, own.levels.at(-1))) };
  });
  return (ox, oy, oz, dx, dy, dz) => any(limbs, ox, oy, oz, dx, dy, dz, i => crosses(wood, 9 * i, ox, oy, oz, dx, dy, dz)) || leaves.some(m => any(m.placed, ox, oy, oz, dx, dy, dz, i => {
    const { mesh: t, at: L, own } = m, k = 16 * i, s2 = L[k] ** 2 + L[k + 1] ** 2 + L[k + 2] ** 2;
    if (!s2) return false;
    const px = ox - L[k + 12], py = oy - L[k + 13], pz = oz - L[k + 14], turned = (c, x, y, z) => (x * L[k + c] + y * L[k + c + 1] + z * L[k + c + 2]) / s2;
    const ax = turned(0, px, py, pz), ay = turned(4, px, py, pz), az = turned(8, px, py, pz), bx = turned(0, dx, dy, dz), by = turned(4, dx, dy, dz), bz = turned(8, dx, dy, dz);
    return any(own, ax, ay, az, bx, by, bz, j => crosses(t, 9 * j, ax, ay, az, bx, by, bz) && solid(m, 9 * j));
  }));
}
