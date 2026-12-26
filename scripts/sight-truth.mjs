import { loadavg } from 'node:os';
import { resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

/* How right and how fast `telperion/sight` is, against true rays through
 * every drawn wood triangle and the outline of every drawn leaf, flower and fruit.
 *
 *   npm run build && node --expose-gc scripts/sight-truth.mjs [--phase 0.9] [--rays 192] [id ... | --stand | --load | --uneven [id ...] | --bench [second dist/]]
 *
 * One row a species: how often the answer and the truth agree on "at least
 * half visible", the mean error of the visible share, and the time of a query
 * over the same lines. `--stand` measures overlapping trees and whole
 * forests, `--load` a strategy game's questions among 4,000 trees, `--uneven`
 * trees whose height and width are scaled apart, `--bench` (`npm run bench:sight`)
 * one short table to compare two builds with.
 * `src/sight/sight.test.ts` holds a smaller run of the first.
 *
 * @typedef {import('../src/browser/core').TreeOutput} TreeOutput
 * @typedef {{ tree: TreeOutput, x?: number, z?: number }} Placed
 * @typedef {{ x: number, y: number, z: number }} Point
 * @typedef {{ eye: Point, target: Point, seen: number }} Line
 */
export const RADIUS = 0.4;

/** The prototype's generator, so a run repeats. @param {number} state */
const random = state => () => (state = (state * 1664525 + 1013904223) >>> 0) / 2 ** 32;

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
  return { wood, balls: balls(wood), meshes: meshes.filter(m => m.mesh.length) };
}

/** One drawn mesh: its triangles, its texture coordinates and the matrix of
 * each placement of it. */
function mesh(d, indices, grown, x, z, { leafWords, leafTransform }) {
  const out = new Float64Array(indices.length * 3), uv = d.mask && new Float64Array(indices.length * 2), at = new Float64Array(d.leaves.length / 3 * 16);
  indices.forEach((i, k) => {
    for (let a = 0; a < 3; a++) out[3 * k + a] = d.positions[3 * i + a];
    if (uv) for (let a = 0; a < 2; a++) uv[2 * k + a] = d.mask.uv[2 * i + a];
  });
  let reach = 0;
  for (let k = 0; k < out.length; k += 3) reach = Math.max(reach, Math.hypot(out[k], out[k + 1], out[k + 2]));
  for (let i = 0; i < at.length / 16; i++) {
    const m = leafTransform(leafWords(d.leaves, i), d.reference), size = grown(i);
    for (let c = 0; c < 12; c++) m[c] *= size;
    m[12] += x; m[14] += z;
    at.set(m, 16 * i);
  }
  return { mesh: out, balls: balls(out), uv, mask: d.mask, at, reach };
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

/** Whether a ball of `r` at a point, seen from the eye, meets the cone from
 * the eye to a ball of `wide` at `l`: at some share s of the way it is no
 * further than r + s * wide from the middle line. */
function inCone(lx, ly, lz, x, y, z, r, wide) {
  const a = lx * lx + ly * ly + lz * lz - wide * wide, b = x * lx + y * ly + z * lz + r * wide;
  const s = a > 0 ? Math.max(0, Math.min(1, b / a)) : 1;
  return s * (s * a - 2 * b) + x * x + y * y + z * z <= r * r || x * x + y * y + z * z <= r * r;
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

/** Sight lines about one tree, or about trees placed round the origin, each
 * with the share of a target of `radius` that is truly seen: half the targets
 * stand at chest height, half anywhere in the crown. `scale` is what the
 * whole stand is scaled by, along each axis.
 * @param {TreeOutput | Placed[]} stand
 * @param {typeof import('../src/browser/leaf')} leaf
 * @returns {Line[]} */
export function truth(stand, leaf, { lines = 600, rays = 192, seed = 12345, radius = RADIUS, scale = { x: 1, y: 1, z: 1 } } = {}) {
  const trees = Array.isArray(stand) ? stand : [{ tree: stand }], T = drawn(trees, leaf), rnd = random(seed), out = [];
  const box = trees.map(({ tree, x = 0, z = 0 }) => { const { min, max } = tree.foliage.bounds ?? tree.surface.bounds; return [(min[0] + x) * scale.x, (min[2] + z) * scale.z, (max[0] + x) * scale.x, (max[2] + z) * scale.z, max[1] * scale.y]; });
  const least = a => Math.min(...box.map(b => b[a])), most = a => Math.max(...box.map(b => b[a]));
  const H = most(4), R = Math.max(most(2) - least(0), most(3) - least(1)) / 2;
  for (let k = 0; k < lines; k++) {
    const a = rnd() * 2 * Math.PI, d = R * (1.3 + rnd()), b = a + Math.PI + (rnd() - 0.5) * 1.2, e = R * (0.2 + 1.2 * rnd());
    const eye = { x: Math.cos(a) * d, y: 1.7, z: Math.sin(a) * d };
    const target = { x: Math.cos(b) * e, y: k % 2 ? 1.2 : 1 + rnd() * (H - 1), z: Math.sin(b) * e };
    out.push({ eye, target, seen: seen(T, eye, target, radius, scale, rays, rnd) });
  }
  return out;
}

/** The rays run in the unscaled tree's space, where a straight line is the
 * same straight line and the ball is stretched by one over the scale. */
function seen({ wood, balls: B, meshes }, eye, target, radius, scale, rays, rnd) {
  const ox = eye.x / scale.x, oy = eye.y / scale.y, oz = eye.z / scale.z, woods = [];
  const lx = target.x / scale.x - ox, ly = target.y / scale.y - oy, lz = target.z / scale.z - oz, wide = radius / Math.min(scale.x, scale.y, scale.z);
  for (let k = 0; k < B.length; k += 4) if (inCone(lx, ly, lz, B[k] - ox, B[k + 1] - oy, B[k + 2] - oz, B[k + 3], wide)) woods.push(k);
  const beside = meshes.map(({ at: L, reach }) => {
    const out = [];
    for (let k = 0; k < L.length; k += 16) {
      const s = Math.hypot(L[k], L[k + 1], L[k + 2]);
      if (s && inCone(lx, ly, lz, L[k + 12] - ox, L[k + 13] - oy, L[k + 14] - oz, reach * s, wide)) out.push(k);
    }
    return out;
  });
  const blocked = (dx, dy, dz) => {
    for (const k of woods) if (near(ox, oy, oz, dx, dy, dz, B[k], B[k + 1], B[k + 2], B[k + 3]) && crosses(wood, k / 4 * 9, ox, oy, oz, dx, dy, dz)) return true;
    return meshes.some((d, i) => beside[i].some(k => {
      const { mesh, balls: M, at: L, reach } = d;
      const s2 = L[k] ** 2 + L[k + 1] ** 2 + L[k + 2] ** 2, px = ox - L[k + 12], py = oy - L[k + 13], pz = oz - L[k + 14];
      if (!near(ox, oy, oz, dx, dy, dz, L[k + 12], L[k + 13], L[k + 14], reach * Math.sqrt(s2))) return false;
      const own = (c, x, y, z) => (x * L[k + c] + y * L[k + c + 1] + z * L[k + c + 2]) / s2;
      const ax = own(0, px, py, pz), ay = own(4, px, py, pz), az = own(8, px, py, pz), bx = own(0, dx, dy, dz), by = own(4, dx, dy, dz), bz = own(8, dx, dy, dz);
      for (let j = 0, t = 0; j < M.length; j += 4, t += 9) {
        if (near(ax, ay, az, bx, by, bz, M[j], M[j + 1], M[j + 2], M[j + 3]) && crosses(mesh, t, ax, ay, az, bx, by, bz) && solid(d, t)) return true;
      }
      return false;
    }));
  };
  let open = 0;
  for (let j = 0; j < rays; j++) {
    let x, y, z;
    do { x = rnd() * 2 - 1; y = rnd() * 2 - 1; z = rnd() * 2 - 1; } while (x * x + y * y + z * z > 1);
    if (!blocked(lx + x * radius / scale.x, ly + y * radius / scale.y, lz + z * radius / scale.z)) open++;
  }
  return open / rays;
}

/** The answers of `visible` beside the truth: the share of lines that agree
 * on "at least half visible", and the mean error.
 * @param {Line[]} lines
 * @param {(eye: Point, target: Point, radius: number) => number} visible */
export function score(lines, visible, radius = RADIUS) {
  let agree = 0, error = 0, bias = 0;
  for (const { eye, target, seen } of lines) {
    const p = visible(eye, target, radius);
    agree += (p >= 0.5) === (seen >= 0.5) ? 1 : 0;
    error += Math.abs(p - seen);
    bias += p - seen;
  }
  return { agree: agree / lines.length, error: error / lines.length, bias: bias / lines.length };
}

/** Microseconds a query, the median and the least of `rounds` passes.
 * @param {Pick<Line, 'eye' | 'target'>[]} lines
 * @param {(eye: Point, target: Point, radius: number) => number} visible */
export function time(lines, visible, rounds = 41, radius = RADIUS) {
  const took = [];
  for (let r = 0; r < rounds + 5; r++) {
    const from = performance.now();
    for (let k = 0; k < 10; k++) for (const { eye, target } of lines) visible(eye, target, radius);
    if (r >= 5) took.push((performance.now() - from) / (10 * lines.length) * 1000);
  }
  took.sort((a, b) => a - b);
  return { median: took[took.length >> 1], least: took[0] };
}

/** A stand of `count` trees of mixed sizes, one to `ground` square metres, and lines
 * of `long` metres across it at the height of a head. Where `uneven`, each
 * tree's height is a further 0.8 to 1.25 of its width.
 * @param {typeof import('../src/sight/index')} entry
 * @param {import('../src/sight/index').Sight[]} models */
export function stand({ PlacedSight, SightForest }, models, count, seed = 7, ground = 64, uneven = false) {
  const rnd = random(seed), tall = random(seed + 1), side = Math.sqrt(count * ground), trees = [];
  for (let i = 0; i < count; i++) {
    const turn = rnd() * Math.PI, at = { x: rnd() * side, y: 0, z: rnd() * side }, size = 0.6 + 0.8 * rnd();
    trees.push(new PlacedSight(models[i % models.length], at, { x: 0, y: Math.sin(turn), z: 0, w: Math.cos(turn) }, uneven ? { x: size, y: size * (0.8 + 0.45 * tall()), z: size } : size));
  }
  const lines = (long, many = 500, from = 1.7, to = 1.2) => Array.from({ length: many }, () => {
    const a = rnd() * 2 * Math.PI, x = rnd() * side, z = rnd() * side;
    return { eye: { x, y: from, z }, target: { x: x + Math.cos(a) * long, y: to, z: z + Math.sin(a) * long } };
  });
  const from = performance.now(), forest = new SightForest(trees);
  return { trees, forest, lines, made: performance.now() - from };
}

/** A game's ticks: `asks` holds what each one asks, and `other` is the work
 * between two of them, which leaves none of the trees in the processor's
 * cache. The milliseconds of a tick at the median, the 95th and the 99th
 * percentile and the longest. */
function ticks(forest, asks) {
  const other = new Float64Array(8 << 20), took = [];
  let sum = 0;
  for (const lines of asks) {
    for (let i = 0; i < other.length; i += 8) sum += other[i]++;
    const from = performance.now();
    for (const { eye, target } of lines) forest.visible(eye, target, RADIUS);
    took.push(performance.now() - from);
  }
  took.splice(0, 100);
  took.sort((a, b) => a - b);
  return [0.5, 0.95, 0.99, 1].map(p => took[Math.ceil(p * took.length) - 1]);
}

/** The middles of the 4 m cells within 60 m of a viewer. */
function around({ x, y, z }) {
  const cells = [];
  for (let i = -15; i <= 15; i++) for (let k = -15; k <= 15; k++) if (Math.hypot(i, k) <= 15) cells.push({ eye: { x, y, z }, target: { x: x + 4 * i, y: 1.2, z: z + 4 * k } });
  return cells;
}

/** A strategy game's questions among 4,000 trees, of which none is asked
 * twice: each round's 1,000 lines are new, as a frame's are.
 * @param {typeof import('../src/sight/index')} entry
 * @param {import('../src/sight/index').Sight[]} models */
async function load(entry, models) {
  const heap = async () => {
    // Freed buffers are given back on another thread, a little later.
    for (let i = 0; i < 3; i++) { globalThis.gc?.(); await new Promise(done => setTimeout(done, 100)); }
    const { heapUsed, arrayBuffers } = process.memoryUsage();
    return heapUsed + arrayBuffers;
  };
  const middle = all => all.sort((a, b) => a - b)[all.length >> 1], ask = 1000, rounds = 30, groups = new Map();
  const before = await heap(), alone = stand(entry, models, 4000), placed = await heap(), again = Array.from({ length: 15 }, () => {
    const from = performance.now();
    new entry.SightForest(alone.trees);
    return performance.now() - from;
  });
  console.log(`A model holds ${[...new Set(models)].map(held).join(', ')} KB; a placed tree and its place in the forest ${((placed - before) / 4000).toFixed(0)} bytes${globalThis.gc ? '' : ' (roughly: run node with --expose-gc)'}. The forest of ${alone.trees.length} is made in ${middle(again).toFixed(1)} ms.\n`);
  console.log('| Ground a tree | Line | Trees met | Asked before it is hidden | Finding them | One question | 1,000 questions | Looking at all 4,000 | Load |\n|---|---|---|---|---|---|---|---|---|');
  for (const ground of [27, 64]) for (const long of [30, 100, 200]) {
    const { trees, forest, lines } = stand(entry, models, 4000, 7, ground), bounds = trees.map(tree => tree.bounds());
    const sets = Array.from({ length: rounds + 5 }, () => lines(long, ask)), whole = [], find = [], flat = [];
    let met = 0, asked = 0, beside = 0;
    sets.forEach((set, r) => {
      let from = performance.now();
      for (const { eye, target } of set) forest.visible(eye, target, RADIUS);
      const took = performance.now() - from;
      from = performance.now();
      for (const { eye, target } of set) forest.each(eye, target, RADIUS, () => { met++; });
      if (r >= 5) { whole.push(took); find.push(performance.now() - from); }
      from = performance.now();
      for (const { eye, target } of set.slice(0, 50)) for (const [x, z, , , reach] of bounds) {
        if (near(eye.x, 0, eye.z, target.x - eye.x, 0, target.z - eye.z, x, 0, z, reach + RADIUS)) beside++;
      }
      if (r >= 5) flat.push((performance.now() - from) * ask / 50);
    });
    for (const { eye, target } of sets.flat()) {
      let open = 1, count = 0, all = 0;
      forest.each(eye, target, RADIUS, tree => { all++; if (open >= 1e-3) { count++; open *= tree.visible(eye, target, RADIUS); } });
      asked += count;
      const group = Math.min(5, Math.ceil(Math.log2(all + 1)));
      if (!groups.has(group)) groups.set(group, []);
      groups.get(group).push({ forest, eye, target, all, count });
    }
    const n = sets.length * ask;
    console.log(`| ${ground} m2 | ${long} m | ${(met / n).toFixed(1)} | ${(asked / n).toFixed(1)} | ${middle(find).toFixed(2)} us | ${middle(whole).toFixed(2)} us | ${middle(whole).toFixed(1)} ms | ${middle(flat).toFixed(0)} us | ${loadavg()[0].toFixed(0)} |`);
  }
  const row = took => took.map(ms => `${ms.toFixed(3)} ms`).join(' | ');
  console.log('\n| Ground a tree | A tick asks | Median | 95th percentile | 99th | Longest | Load |\n|---|---|---|---|---|---|---|');
  for (const ground of [27, 64]) {
    const { forest, lines } = stand(entry, models, 4000, 7, ground), at = loadavg()[0].toFixed(0);
    for (const long of [100, 200]) console.log(`| ${ground} m2 | 32 lines of ${long} m | ${row(ticks(forest, Array.from({ length: 3100 }, () => lines(long, 32))))} | ${at} |`);
    const views = Array.from({ length: 700 }, () => around({ ...lines(1, 1)[0].eye, y: 2 }));
    console.log(`| ${ground} m2 | ${views[0].length} cells of 4 m, 60 m about a viewer | ${row(ticks(forest, views))} | ${at} |`);
  }
  console.log('\n| Trees met | Lines | On average | Asked | One question |\n|---|---|---|---|---|');
  for (const [group, all] of [...groups].sort(([a], [b]) => a - b)) {
    const took = [], mean = key => all.reduce((n, l) => n + l[key], 0) / all.length;
    for (let r = 0; r < 9; r++) {
      const from = performance.now();
      for (const { forest, eye, target } of all) forest.visible(eye, target, RADIUS);
      took.push((performance.now() - from) / all.length * 1000);
    }
    console.log(`| ${group ? 2 ** (group - 1) : 0}${group === 5 ? ' or more' : group > 1 ? ` to ${2 ** group - 1}` : ''} | ${all.length} | ${mean('all').toFixed(1)} | ${mean('count').toFixed(1)} | ${middle(took).toFixed(2)} us |`);
  }
}

/** How right a tree of a height `y` times its width is, for a target of
 * `radius`: the placed tree's score, and that of the unscaled tree on the same
 * lines through it, for a round ball whose outline has the area the stretched
 * one's has. What the second misses is not the scale's doing.
 * @param {typeof import('../src/sight/index')} entry
 * @param {TreeOutput} tree
 * @param {typeof import('../src/browser/leaf')} leaf */
export function stretched({ createSight, PlacedSight }, tree, leaf, y, radius, { lines = 600, rays = 192 } = {}) {
  const sight = createSight(tree), scale = { x: 1, y, z: 1 }, even = { x: 1, y: 1, z: 1 }, placed = new PlacedSight(sight, undefined, undefined, scale);
  const shots = radius ? rays : 1, all = truth(tree, leaf, { lines, rays: shots, radius, scale }), T = drawn([{ tree }], leaf), rnd = random(54321);
  const far = (a, b) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z), rounds = [], own = all.map(({ eye, target }) => {
    const from = { ...eye, y: eye.y / y }, to = { ...target, y: target.y / y }, round = radius * Math.sqrt(far(eye, target) / far(from, to) / y);
    rounds.push(round);
    return { eye: from, target: to, seen: seen(T, from, to, round, even, shots, rnd) };
  });
  let at = 0;
  return { scaled: score(all, (eye, target, r) => placed.visible(eye, target, r), radius), unscaled: score(own, (eye, target) => sight.visible(eye, target, rounds[at++])) };
}

/** `stretched` for one tree at heights of 0.5 to 2 times its width and targets
 * from a point to a ball of 1 m. */
async function uneven(entry, leaf, grow, ids, asked) {
  const heights = [0.8, 1.25, 1, 0.5, 0.7, 1.4, 2], tell = s => `${share(s.agree)} / ${s.error.toFixed(3)} / ${s.bias.toFixed(3)}`;
  console.log(`| Species | Target | ${heights.map(y => `Height ${y}`).join(' | ')} |\n|---|---|${heights.map(() => '---|').join('')}`);
  for (const id of ids) {
    const tree = await grow(id);
    for (const radius of [0, 0.3, 0.6, 1]) {
      const got = heights.map(y => stretched(entry, tree, leaf, y, radius, asked));
      console.log(`| ${id} | ${radius} m | ${got.map(g => tell(g.scaled)).join(' | ')} |\n| | the same lines, unscaled | ${got.map(g => tell(g.unscaled)).join(' | ')} |`);
    }
  }
}

/** One question along 48 m at a height of 1.8 m, among 3,788 spruces of six
 * models and of one spruce alone, and how right that one is on its lines: for
 * this build and, where a folder is named, for a second one beside it, each
 * asked in turn. The trees and the lines are the same at both scales.
 * @param {(typeof import('../src/sight/index'))[]} builds */
async function bench(builds, leaf, grow, { lines: many = 600, rays = 192 }) {
  const trees = [], rnd = random(11), at = { x: 0, y: 0, z: 0 };
  for (const age of [40, 32, 25, 16, 9, 4]) trees.push(await grow('norway-spruce', age));
  const middle = all => all.sort((a, b) => a - b)[all.length >> 1], T = drawn([{ tree: trees[2] }], leaf), wide = trees[2].foliage.bounds.max[0];
  // Each passes the one tree within its crown's reach, somewhere on its way.
  const past = Array.from({ length: many }, () => {
    const a = rnd() * 2 * Math.PI, off = (2 * rnd() - 1) * wide, from = 4 + 40 * rnd(), end = s => ({ x: off * Math.sin(a) + s * Math.cos(a), y: 1.8, z: s * Math.sin(a) - off * Math.cos(a) });
    return { eye: end(-from), target: end(48 - from) };
  });
  // A build that has no uneven scale refuses it: its cells stay empty.
  const or = (made, none) => { try { return made(); } catch (e) { if (/scale/.test(e.message)) return none; throw e; } };
  console.log(`| Scale | Target |${builds.map((_, i) => ` ${i ? 'Second build' : 'This build'}: in the forest | one tree | agrees / error, one tree |`).join('')} Load |\n|---|---|${builds.map(() => '---|---|---|').join('')}---|`);
  const models = builds.map(entry => trees.map(tree => entry.createSight(tree)));
  for (const y of [1, 1.25]) for (const radius of [0, 0.6]) {
    const scale = { x: 1, y, z: 1 }, all = past.map(line => ({ ...line, seen: seen(T, line.eye, line.target, radius, scale, radius ? rays : 1, rnd) }));
    const asked = builds.map((entry, i) => or(() => ({ forest: stand(entry, models[i], 3788, 7, 64, y !== 1), one: new entry.PlacedSight(models[i][2], at, undefined, scale), took: [[], []] })));
    const across = asked[0].forest.lines(48, 2000, 1.8, 1.8);
    for (let r = 0; r < 9; r++) for (const a of asked) if (a) [[a.forest.forest, across, 5], [a.one, past, 15]].forEach(([thing, lines, rounds], k) => a.took[k].push(time(lines, (eye, target, r) => thing.visible(eye, target, r), rounds, radius).median));
    const cells = asked.map(a => {
      if (!a) return ' refused | | |';
      const s = score(all, (eye, target, r) => a.one.visible(eye, target, r), radius);
      return ` ${a.took.map(t => `${middle(t).toFixed(3)} us`).join(' | ')} | ${share(s.agree)} / ${s.error.toFixed(3)} |`;
    });
    console.log(`| ${y === 1 ? 'even' : 'uneven'} | ${radius} m |${cells.join('')} ${loadavg()[0].toFixed(0)} |`);
  }
}

/** The kilobytes of a sight object's arrays. */
const held = sight => Math.round([sight.crown, sight.limbs].flatMap(Object.values).reduce((n, a) => n + (a.byteLength ?? 0), 0) / 1024);

const share = x => `${(100 * x).toFixed(1)} %`;

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dist = new URL('../dist/', import.meta.url), args = process.argv.slice(2);
  const take = name => { const at = args.indexOf(name); return at < 0 ? undefined : Number(args.splice(at, 2)[1]); };
  const phase = take('--phase'), rays = take('--rays'), lines = take('--lines');
  const [main, entry] = await Promise.all([import(new URL('telperion.js', dist)), import(new URL('sight.js', dist))]);
  const grow = async (id, age) => {
    const family = structuredClone(main.presetById(id)), engine = await main.TreeEngine.create();
    if (age) family.age = age;
    if (phase !== undefined) family.bloom.displayPhase = phase;
    const tree = engine.build(family, { surface: true, foliage: true, structure: true });
    engine.dispose();
    return tree;
  };
  if (args[0] === '--load') {
    const [old, grown, sapling, seedling] = (await Promise.all([40, 25, 9, 4].map(age => grow('norway-spruce', age)))).map(tree => entry.createSight(tree));
    await load(entry, [old, grown, sapling, old, grown, sapling, old, grown, seedling]);
  } else if (args[0] === '--uneven') {
    await uneven(entry, main, grow, args.length > 1 ? args.slice(1) : ['norway-spruce', 'silver-birch', 'oregon-white-oak'], { lines, rays });
  } else if (args[0] === '--bench') {
    const second = args[1] && await import(new URL('sight.js', pathToFileURL(`${resolve(args[1])}/`)));
    await bench(second ? [entry, second] : [entry], main, grow, { lines, rays });
  } else if (args[0] === '--stand') {
    const trees = await Promise.all(['silver-birch', 'oregon-white-oak', 'norway-spruce', 'scots-pine'].map(id => grow(id))), sights = trees.map(t => entry.createSight(t));
    console.log('| Two trees, trunks 5 m apart | Agrees | Error | Bias | Seen |\n|---|---|---|---|---|');
    for (const [name, a, b] of [['birch and oak', 0, 1], ['pine and pine', 3, 3], ['spruce and birch', 2, 0]]) {
      const all = truth([{ tree: trees[a], x: -2.5 }, { tree: trees[b], x: 2.5 }], main, { rays, lines });
      const forest = new entry.SightForest([a, b].map((k, i) => new entry.PlacedSight(sights[k], { x: 5 * i - 2.5, y: 0, z: 0 }))), s = score(all, (eye, target, radius) => forest.visible(eye, target, radius));
      console.log(`| ${name} | ${share(s.agree)} | ${s.error.toFixed(3)} | ${s.bias.toFixed(3)} | ${(all.reduce((n, l) => n + l.seen, 0) / all.length).toFixed(2)} |`);
    }
    console.log('\n| Trees | Line | Trees met | Finding them | The whole answer | Forest made in | Load |\n|---|---|---|---|---|---|---|');
    for (const count of [1000, 10000]) for (const long of [30, 100]) {
      const { forest, lines, made } = stand(entry, sights, count), all = lines(long);
      let met = 0;
      const visit = () => { met++; }, find = time(all, (eye, target, radius) => forest.each(eye, target, radius, visit)), found = met / (46 * 10 * all.length);
      const whole = time(all, (eye, target, radius) => forest.visible(eye, target, radius));
      console.log(`| ${count} | ${long} m | ${found.toFixed(1)} | ${find.median.toFixed(2)} us | ${whole.median.toFixed(2)} us | ${made.toFixed(0)} ms | ${loadavg()[0].toFixed(0)} |`);
    }
  } else {
    const ids = args.length ? args : ['silver-birch', 'oregon-white-oak', 'norway-spruce', 'scots-pine', 'yoshino-cherry', 'european-beech', 'weeping-willow'];
    console.log('| Species | Agrees | Error | Bias | Median / least time | A miss | Made in | Holds | Load |\n|---|---|---|---|---|---|---|---|---|');
    for (const id of ids) {
      const tree = await grow(id), from = performance.now(), sight = entry.createSight(tree), made = performance.now() - from;
      const visible = (eye, target, radius) => sight.visible(eye, target, radius);
      const all = truth(tree, main, { rays, lines }), s = score(all, visible), t = time(all, visible);
      const away = all.map(({ eye, target }) => ({ eye: { ...eye, x: eye.x + 60 }, target: { ...target, x: target.x + 60 } })), miss = time(away, visible);
      console.log(`| ${id} | ${share(s.agree)} | ${s.error.toFixed(3)} | ${s.bias.toFixed(3)} | ${t.median.toFixed(2)} / ${t.least.toFixed(2)} us | ${miss.median.toFixed(3)} us | ${made.toFixed(0)} ms | ${held(sight)} KB | ${loadavg()[0].toFixed(0)} |`);
    }
  }
}
