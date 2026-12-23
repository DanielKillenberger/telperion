import { loadavg } from 'node:os';
import { fileURLToPath } from 'node:url';

/* How right and how fast `telperion/field/sight` is, against true rays through
 * every drawn wood triangle and every drawn leaf's outline.
 *
 *   npm run build && node scripts/sight-truth.mjs [--phase 0.9] [--rays 192] [id ...]
 *
 * One row a species: how often the answer and the truth agree on "at least
 * half visible", the mean error of the visible share, and the time of a query
 * over the same lines. `src/field/sight.test.ts` holds a smaller run of it.
 *
 * @typedef {import('../src/browser/core').TreeOutput} TreeOutput
 * @typedef {{ x: number, y: number, z: number }} Point
 * @typedef {{ eye: Point, target: Point, seen: number }} Line
 */
export const RADIUS = 0.4;

/** The prototype's generator, so a run repeats. @param {number} state */
const random = state => () => (state = (state * 1664525 + 1013904223) >>> 0) / 2 ** 32;

/** The drawn wood and leaves as flat arrays of triangles and spheres.
 * @param {TreeOutput} tree
 * @param {typeof import('../src/browser/leaf')} leaf */
function drawn(tree, { leafWords, leafTransform }) {
  const chunks = tree.surface.chunks, F = tree.foliage;
  const wood = new Float32Array(chunks.reduce((n, c) => n + c.indices.length, 0) * 3);
  let at = 0;
  for (const { positions, indices } of chunks) for (const i of indices) {
    wood[at++] = positions[3 * i]; wood[at++] = positions[3 * i + 1]; wood[at++] = positions[3 * i + 2];
  }
  const mesh = new Float64Array(F.indices.length * 3), uv = F.mask && new Float64Array(F.indices.length * 2);
  F.indices.forEach((i, k) => {
    for (let a = 0; a < 3; a++) mesh[3 * k + a] = F.positions[3 * i + a];
    if (uv) for (let a = 0; a < 2; a++) uv[2 * k + a] = F.mask.uv[2 * i + a];
  });
  let reach = 0;
  for (let k = 0; k < mesh.length; k += 3) reach = Math.max(reach, Math.hypot(mesh[k], mesh[k + 1], mesh[k + 2]));
  const leaves = new Float64Array(F.leaves.length / 3 * 16);
  for (let i = 0; i < leaves.length / 16; i++) leaves.set(leafTransform(leafWords(F.leaves, i), F.reference), 16 * i);
  return { wood, woodBalls: balls(wood), mesh, meshBalls: balls(mesh), uv, mask: F.mask, leaves, reach };
}

/** A sphere about each triangle: centre and radius. @param {ArrayLike<number>} t */
function balls(t) {
  const out = new Float32Array(t.length / 9 * 4);
  for (let k = 0, o = 0; k < t.length; k += 9, o += 4) {
    let r = 0;
    for (let a = 0; a < 3; a++) out[o + a] = (t[k + a] + t[k + 3 + a] + t[k + 6 + a]) / 3;
    for (let v = 0; v < 9; v += 3) r = Math.max(r, Math.hypot(t[k + v] - out[o], t[k + v + 1] - out[o + 1], t[k + v + 2] - out[o + 2]));
    out[o + 3] = r * 1.0001;
  }
  return out;
}

/** Whether the segment from `o` along `d` passes within `r` of a point. */
function near(ox, oy, oz, dx, dy, dz, x, y, z, r) {
  x -= ox; y -= oy; z -= oz;
  const u = Math.max(0, Math.min(1, (x * dx + y * dy + z * dz) / (dx * dx + dy * dy + dz * dz)));
  x -= dx * u; y -= dy * u; z -= dz * u;
  return x * x + y * y + z * z <= r * r;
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

/** Sight lines about the tree, each with the share of a target of `RADIUS`
 * that is truly seen: half the targets stand at chest height, half anywhere
 * in the crown.
 * @param {TreeOutput} tree
 * @param {typeof import('../src/browser/leaf')} leaf
 * @returns {Line[]} */
export function truth(tree, leaf, { lines = 600, rays = 192, seed = 12345 } = {}) {
  const T = drawn(tree, leaf), rnd = random(seed), out = [];
  const { min, max } = tree.foliage.bounds ?? tree.surface.bounds, H = max[1], R = Math.max(max[0] - min[0], max[2] - min[2]) / 2;
  for (let k = 0; k < lines; k++) {
    const a = rnd() * 2 * Math.PI, d = R * (1.3 + rnd()), b = a + Math.PI + (rnd() - 0.5) * 1.2, e = R * (0.2 + 1.2 * rnd());
    const eye = { x: Math.cos(a) * d, y: 1.7, z: Math.sin(a) * d };
    const target = { x: Math.cos(b) * e, y: k % 2 ? 1.2 : 1 + rnd() * (H - 1), z: Math.sin(b) * e };
    out.push({ eye, target, seen: seen(T, eye, target, rays, rnd) });
  }
  return out;
}

function seen(T, eye, target, rays, rnd) {
  const { wood, woodBalls: B, mesh, meshBalls: M, leaves: L, reach } = T, { x: ox, y: oy, z: oz } = eye;
  const lx = target.x - ox, ly = target.y - oy, lz = target.z - oz, woods = [], leaves = [];
  for (let k = 0; k < B.length; k += 4) if (near(ox, oy, oz, lx, ly, lz, B[k], B[k + 1], B[k + 2], RADIUS + B[k + 3])) woods.push(k);
  for (let k = 0; k < L.length; k += 16) {
    const s = Math.hypot(L[k], L[k + 1], L[k + 2]);
    if (s && near(ox, oy, oz, lx, ly, lz, L[k + 12], L[k + 13], L[k + 14], RADIUS + reach * s)) leaves.push(k);
  }
  const blocked = (dx, dy, dz) => {
    for (const k of woods) if (near(ox, oy, oz, dx, dy, dz, B[k], B[k + 1], B[k + 2], B[k + 3]) && crosses(wood, k / 4 * 9, ox, oy, oz, dx, dy, dz)) return true;
    for (const k of leaves) {
      const s2 = L[k] ** 2 + L[k + 1] ** 2 + L[k + 2] ** 2, px = ox - L[k + 12], py = oy - L[k + 13], pz = oz - L[k + 14];
      if (!near(ox, oy, oz, dx, dy, dz, L[k + 12], L[k + 13], L[k + 14], reach * Math.sqrt(s2))) continue;
      const own = (c, x, y, z) => (x * L[k + c] + y * L[k + c + 1] + z * L[k + c + 2]) / s2;
      const ax = own(0, px, py, pz), ay = own(4, px, py, pz), az = own(8, px, py, pz), bx = own(0, dx, dy, dz), by = own(4, dx, dy, dz), bz = own(8, dx, dy, dz);
      for (let j = 0, t = 0; j < M.length; j += 4, t += 9) {
        if (near(ax, ay, az, bx, by, bz, M[j], M[j + 1], M[j + 2], M[j + 3]) && crosses(mesh, t, ax, ay, az, bx, by, bz) && solid(T, t)) return true;
      }
    }
    return false;
  };
  let open = 0;
  for (let j = 0; j < rays; j++) {
    let x, y, z;
    do { x = rnd() * 2 - 1; y = rnd() * 2 - 1; z = rnd() * 2 - 1; } while (x * x + y * y + z * z > 1);
    if (!blocked(lx + x * RADIUS, ly + y * RADIUS, lz + z * RADIUS)) open++;
  }
  return open / rays;
}

/** The answers of `visible` beside the truth: the share of lines that agree
 * on "at least half visible", and the mean error.
 * @param {Line[]} lines
 * @param {(eye: Point, target: Point, radius: number) => number} visible */
export function score(lines, visible) {
  let agree = 0, error = 0, bias = 0;
  for (const { eye, target, seen } of lines) {
    const p = visible(eye, target, RADIUS);
    agree += (p >= 0.5) === (seen >= 0.5) ? 1 : 0;
    error += Math.abs(p - seen);
    bias += p - seen;
  }
  return { agree: agree / lines.length, error: error / lines.length, bias: bias / lines.length };
}

/** Microseconds a query, the median and the least of `rounds` passes.
 * @param {Pick<Line, 'eye' | 'target'>[]} lines
 * @param {(eye: Point, target: Point, radius: number) => number} visible */
export function time(lines, visible, rounds = 41) {
  const took = [];
  for (let r = 0; r < rounds + 5; r++) {
    const from = performance.now();
    for (let k = 0; k < 10; k++) for (const { eye, target } of lines) visible(eye, target, RADIUS);
    if (r >= 5) took.push((performance.now() - from) / (10 * lines.length) * 1000);
  }
  took.sort((a, b) => a - b);
  return { median: took[took.length >> 1], least: took[0] };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dist = new URL('../dist/', import.meta.url), args = process.argv.slice(2);
  const take = name => { const at = args.indexOf(name); return at < 0 ? undefined : Number(args.splice(at, 2)[1]); };
  const phase = take('--phase'), rays = take('--rays'), lines = take('--lines');
  const [main, { createSight }] = await Promise.all([import(new URL('telperion.js', dist)), import(new URL('sight.js', dist))]);
  const ids = args.length ? args : ['silver-birch', 'oregon-white-oak', 'norway-spruce', 'scots-pine', 'european-beech', 'weeping-willow'];
  console.log('| Species | Agrees | Error | Bias | Median / least time | A miss | Made in | Load |\n|---|---|---|---|---|---|---|---|');
  for (const id of ids) {
    const family = structuredClone(main.presetById(id));
    if (phase !== undefined) family.bloom.displayPhase = phase;
    const engine = await main.TreeEngine.create();
    const tree = engine.build(family, { surface: true, foliage: true, structure: true });
    engine.dispose();
    const from = performance.now(), sight = createSight(tree), made = performance.now() - from;
    const visible = (eye, target, radius) => sight.visible(eye, target, radius);
    const all = truth(tree, main, { rays, lines }), s = score(all, visible), t = time(all, visible);
    const away = all.map(({ eye, target }) => ({ eye: { ...eye, x: eye.x + 60 }, target: { ...target, x: target.x + 60 } })), miss = time(away, visible);
    console.log(`| ${id} | ${(100 * s.agree).toFixed(1)} % | ${s.error.toFixed(3)} | ${s.bias.toFixed(3)} | ${t.median.toFixed(2)} / ${t.least.toFixed(2)} us | ${miss.median.toFixed(3)} us | ${made.toFixed(0)} ms | ${loadavg()[0].toFixed(0)} |`);
  }
}
