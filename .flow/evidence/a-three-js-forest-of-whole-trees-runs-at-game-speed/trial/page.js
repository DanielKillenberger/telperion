// R1 trial page: throwaway, never shipped. Today's adapter, and the ways of drawing a forest we compared.
import * as G from "three";
import * as W from "three/webgpu";
import { TreeEngine, presetById, leafTransform, leafWords } from "telperion";
import { buildThreeTree } from "telperion/three";

const q = new URLSearchParams(location.search), api = q.get("api"), gpu = api === "webgpu", T = gpu ? W : G;
const width = 2560, height = 1440, FOV = 50, FOCAL = height / 2 / Math.tan(FOV * Math.PI / 360);
let renderer, engine;
async function start() {
  renderer = gpu ? new W.WebGPURenderer({ antialias: true }) : new G.WebGLRenderer({ antialias: true });
  if (gpu) { await renderer.init(); if (!renderer.backend.isWebGPUBackend) throw Error("INCONCLUSIVE no WebGPU"); }
  renderer.setPixelRatio(1); renderer.setSize(width, height); document.body.append(renderer.domElement);
  renderer.shadowMap.enabled = true; renderer.shadowMap.type = T.PCFShadowMap;
  if (gpu) { const i = renderer.backend.device.adapterInfo; return `${i?.vendor} ${i?.architecture} ${i?.description}`; }
  const gl = renderer.getContext(), x = gl.getExtension("WEBGL_debug_renderer_info");
  return gl.getParameter(x.UNMASKED_RENDERER_WEBGL);
}
const pixel = new Uint8Array(4);
async function fence() {
  if (gpu) return renderer.backend.device.queue.onSubmittedWorkDone();
  const gl = renderer.getContext(); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
}
const at = (v, p) => [...v].sort((a, b) => a - b)[Math.min(v.length - 1, Math.floor(v.length * p))], mid = v => at(v, .5);
const r2 = v => Math.round(v * 100) / 100;
/** Fenced frames: each is submitted, then waited for, so CPU and card run one after the other. */
async function time(scene, camera, frames = 40, update) {
  const cpu = [], all = [], up = []; let seen;
  for (let i = -5; i < frames; i++) {
    const t0 = performance.now(); if (update) update(i);
    // three.js counts a WebGPU frame, and so draws a shadow map again, once an animation callback: count each of ours.
    if (gpu) { renderer._nodes.nodeFrame.update(); renderer.info.reset(); }
    const t1 = performance.now(); renderer.render(scene, camera);
    const t2 = performance.now(); if (gpu) seen = { calls: renderer.info.render.drawCalls, triangles: renderer.info.render.triangles }; await fence(); const t3 = performance.now();
    if (i >= 0) { up.push(t1 - t0); cpu.push(t2 - t1); all.push(t3 - t0); }
    if (i >= 2 && i % 10 === 2 && all.reduce((a, b) => a + b, 0) > 6000) break;
    if (i % 8 === 0) await new Promise(r => setTimeout(r));
  }
  const info = seen ?? renderer.info.render;
  return { ms: r2(mid(all)), p99: r2(at(all, .99)), submit: r2(mid(cpu)), ...(update ? { update: r2(mid(up)) } : {}), n: all.length, calls: info.calls, Mtri: r2(info.triangles / 1e6) };
}
function stage(shadows, reach = 60) {
  const scene = new T.Scene(); scene.background = new T.Color(.62, .72, .84);
  scene.add(new T.HemisphereLight(0xcfe0ff, 0x4a4433, 1.6));
  const sun = new T.DirectionalLight(0xfff2dd, 3); sun.position.set(60, 90, 40); scene.add(sun, sun.target);
  sun.castShadow = shadows; sun.shadow.mapSize.set(4096, 4096); sun.shadow.bias = -5e-4;
  Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 260 });
  const ground = new T.Mesh(new T.PlaneGeometry(900, 900).rotateX(-Math.PI / 2), new T.MeshStandardMaterial({ color: 0x4d5a33, roughness: 1 }));
  ground.receiveShadow = true; scene.add(ground);
  return { scene, sun };
}
const eye = (p, t) => { const c = new T.PerspectiveCamera(FOV, width / height, .1, 2000); c.position.set(...p); c.lookAt(...t); c.updateMatrixWorld(); return c; };

/** Today's adapter: one tree and its clones, until a frame takes over `stop` ms. */
async function baseline({ id = "norway-spruce", counts = [1, 2, 4, 10, 20, 40], shadows = false, stop = 1500 }) {
  engine ??= await TreeEngine.create();
  const family = presetById(id), t0 = performance.now(), output = engine.build(family, { surface: true, foliage: true });
  const t1 = performance.now(), tree = buildThreeTree(output, family), t2 = performance.now();
  tree.traverse(o => { o.castShadow = o.receiveShadow = true; });
  const { scene } = stage(shadows), camera = eye([0, 22, 45], [0, 5, -6]), rows = [], added = [];
  for (const count of counts) {
    while (added.length < count) {
      const k = added.length, c = k ? tree.clone() : tree;
      c.position.set(((k + 3) % 7 - 3) * 6, 0, -Math.floor(k / 7) * 6); c.rotation.y = k * 2.4; scene.add(c); added.push(c);
    }
    const row = await time(scene, camera, 12);
    rows.push({ api, id, count, shadows, ...row });
    if (row.ms > stop) break;
  }
  window.held = { scene, cam: camera };
  for (const t of added.reverse()) t.dispose();
  return { grow: r2(t1 - t0), adapt: r2(t2 - t1), rows };
}

// ---- Models written by crates/telperion-render/examples/trial_dump.rs ----
const models = new Map();
async function load(name) {
  if (models.has(name)) return models.get(name);
  const base = "../raw/data_new/";
  const [m, buf] = await Promise.all([fetch(`${base}${name}.json`).then(r => r.json()), fetch(`${base}${name}.bin`).then(r => r.arrayBuffer())]);
  const f32 = ([a, n]) => new Float32Array(buf, a, n), u32 = ([a, n]) => new Uint32Array(buf, a, n);
  const kind = k => k && {
    positions: f32(k.positions), reference: { min: k.min, extent: k.extent },
    steps: k.steps.filter(s => s.deviation < 1e3).map(s => ({ deviation: s.deviation, indices: u32(s.indices) })),
    groups: k.groups.map(g => ({ radius: g.radius, words: u32(g.words) })),
  };
  const wood = m.wood.map(w => ({ positions: f32(w.positions), normals: f32(w.normals), indices: u32(w.indices) })).filter(w => w.indices.length);
  const out = { name, leaf: m.leaf, bark: m.bark, leaves: kind(m.leaves), organ: kind(m.organ), wood };
  const x = matrices(out.leaves, 0); let t = 0;
  for (let i = 0; i < x.length; i += 16) t += Math.hypot(x[i], x[i + 1], x[i + 2]);
  out.scale = t / (x.length / 16); models.set(name, out); return out;
}
/** A step's own vertices, with normals as the adapter computes them. */
function piece(kind, s) {
  const { indices } = kind.steps[s], map = new Map(), idx = new Uint32Array(indices.length), pos = [];
  indices.forEach((v, i) => {
    let k = map.get(v);
    if (k === undefined) { map.set(v, k = map.size); pos.push(kind.positions[3 * v], kind.positions[3 * v + 1], kind.positions[3 * v + 2]); }
    idx[i] = k;
  });
  const g = new T.BufferGeometry(); g.setAttribute("position", new T.BufferAttribute(new Float32Array(pos), 3));
  g.setIndex(new T.BufferAttribute(idx, 1)); g.computeVertexNormals(); return g;
}
function matrices(kind, g) {
  const { words } = kind.groups[g], n = words.length / 3, out = new Float32Array(16 * n);
  for (let i = 0; i < n; i++) out.set(leafTransform(leafWords(words, i), kind.reference), 16 * i);
  return out;
}
// ---- The proposed rule: one piece takes the centre, directions and spread of the shoots it stands for ----
/** Mean, axes (columns, longest first) and spread of points, by Jacobi turns. */
function moments(P) {
  const n = P.length / 3, c = [0, 0, 0], A = [[0, 0, 0], [0, 0, 0], [0, 0, 0]], V = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
  for (let i = 0; i < P.length; i++) c[i % 3] += P[i] / n;
  for (let i = 0; i < n; i++) for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) A[a][b] += (P[3 * i + a] - c[a]) * (P[3 * i + b] - c[b]) / n;
  for (let turn = 0; turn < 12; turn++) for (const [p, q] of [[0, 1], [0, 2], [1, 2]]) {
    if (Math.abs(A[p][q]) < 1e-14) continue;
    const t = .5 * Math.atan2(2 * A[p][q], A[q][q] - A[p][p]), C = Math.cos(t), S = Math.sin(t);
    for (let k = 0; k < 3; k++) { const x = A[k][p], y = A[k][q]; A[k][p] = C * x - S * y; A[k][q] = S * x + C * y; }
    for (let k = 0; k < 3; k++) { const x = A[p][k], y = A[q][k]; A[p][k] = C * x - S * y; A[q][k] = S * x + C * y; }
    for (let k = 0; k < 3; k++) { const x = V[k][p], y = V[k][q]; V[k][p] = C * x - S * y; V[k][q] = S * x + C * y; }
  }
  const o = [0, 1, 2].sort((a, b) => A[b][b] - A[a][a]), axes = o.map(k => [V[0][k], V[1][k], V[2][k]]);
  const cross = [axes[0][1] * axes[1][2] - axes[0][2] * axes[1][1], axes[0][2] * axes[1][0] - axes[0][0] * axes[1][2], axes[0][0] * axes[1][1] - axes[0][1] * axes[1][0]];
  axes[2] = cross; return { c, axes, s: o.map(k => Math.sqrt(Math.max(0, A[k][k]))) };
}
const cloud = kind => { const q = piece(kind, 0).attributes.position.array, i = kind.steps[0].indices; return i.length ? q : q; };
/** Grouping `g` refitted: `wide` scales each piece across its length. */
function fitted(kind, g, wide = 1, size) {
  const all = matrices(kind, 0), n = all.length / 16, own = cloud(kind), E = moments(own), v = own.length / 3;
  const out = [], limit = size ?? 2 * kind.groups[g].radius, mid = i => [0, 1, 2].map(c => all[16 * i + c] * E.c[0] + all[16 * i + 4 + c] * E.c[1] + all[16 * i + 8 + c] * E.c[2] + all[16 * i + 12 + c]);
  const at = Array.from({ length: n }, (_, i) => mid(i)), sets = [], stack = [at.map((_, i) => i)];
  // Halve the longest side until a group's box is under the limit: groups are compact and as fine at the tip as elsewhere.
  while (stack.length) {
    const ids = stack.pop(), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (const i of ids) for (let c = 0; c < 3; c++) { lo[c] = Math.min(lo[c], at[i][c]); hi[c] = Math.max(hi[c], at[i][c]); }
    const d = hi.map((h, c) => h - lo[c]), c = d.indexOf(Math.max(...d));
    if (ids.length === 1 || Math.hypot(...d) <= limit) { sets.push(ids); continue; }
    const cut = (lo[c] + hi[c]) / 2; stack.push(ids.filter(i => at[i][c] <= cut), ids.filter(i => at[i][c] > cut));
  }
  for (const members of sets) {
    const P = [];
    for (const i of members) { const a = 16 * i; for (let k = 0; k < v; k++) for (let c = 0; c < 3; c++) P.push(all[a + c] * own[3 * k] + all[a + 4 + c] * own[3 * k + 1] + all[a + 8 + c] * own[3 * k + 2] + all[a + 12 + c]); }
    const G = moments(P), M = [0, 1, 2].map(k => (k ? wide : 1) * (E.s[k] > .02 * E.s[0] ? G.s[k] / E.s[k] : G.s[0] / E.s[0]));
    // x -> G.c + sum_k M_k G.axes_k (E.axes_k . (x - E.c))
    const m = new Array(16).fill(0); m[15] = 1;
    for (let c = 0; c < 3; c++) for (let r = 0; r < 3; r++) for (let k = 0; k < 3; k++) m[4 * c + r] += M[k] * G.axes[k][r] * E.axes[k][c];
    for (let r = 0; r < 3; r++) m[12 + r] = G.c[r] - (m[r] * E.c[0] + m[4 + r] * E.c[1] + m[8 + r] * E.c[2]);
    out.push(...m);
  }
  return new Float32Array(out);
}
/** A whole crown as one plain mesh: step `s` at every placement of grouping `g`. */
function crown(kind, g, s, given) {
  const p = piece(kind, s), m = given ?? matrices(kind, g), n = m.length / 16;
  const pp = p.attributes.position.array, pn = p.attributes.normal.array, pi = p.index.array, v = pp.length / 3;
  const pos = new Float32Array(3 * n * v), nor = new Int8Array(4 * n * v), col = new Uint8Array(4 * n * v), idx = new Uint32Array(n * pi.length);
  for (let i = 0; i < n; i++) {
    const a = 16 * i, shade = 220 + 35 * ((i * .618034) % 1), S = Math.hypot(m[a], m[a + 1], m[a + 2]) || 1;
    for (let k = 0; k < v; k++) {
      const o = i * v + k, x = pp[3 * k], y = pp[3 * k + 1], z = pp[3 * k + 2], X = pn[3 * k], Y = pn[3 * k + 1], Z = pn[3 * k + 2];
      for (let c = 0; c < 3; c++) {
        pos[3 * o + c] = m[a + c] * x + m[a + 4 + c] * y + m[a + 8 + c] * z + m[a + 12 + c];
        nor[4 * o + c] = Math.round(127 * (m[a + c] * X + m[a + 4 + c] * Y + m[a + 8 + c] * Z) / S); col[4 * o + c] = shade;
      }
      col[4 * o + 3] = 255;
    }
    for (let k = 0; k < pi.length; k++) idx[i * pi.length + k] = pi[k] + i * v;
  }
  const out = new T.BufferGeometry(); out.setAttribute("position", new T.BufferAttribute(pos, 3));
  out.setAttribute("normal", new T.BufferAttribute(nor, 4, true)); out.setAttribute("color", new T.BufferAttribute(col, 4, true));
  out.setIndex(new T.BufferAttribute(idx, 1)); return out;
}
function timber(w) {
  const g = new T.BufferGeometry(); g.setAttribute("position", new T.BufferAttribute(w.positions, 3));
  g.setAttribute("normal", new T.BufferAttribute(w.normals, 3)); g.setIndex(new T.BufferAttribute(w.indices, 1)); return g;
}
const bytes = g => Object.values(g.attributes).reduce((a, x) => a + x.array.byteLength, g.index?.array.byteLength ?? 0);
const green = (m, extra) => new T.MeshStandardMaterial({ color: new T.Color(...m.leaf), roughness: .7, side: T.DoubleSide, ...extra });
const brown = m => new T.MeshStandardMaterial({ color: new T.Color(...m.bark), roughness: .9 });

// ---- The forest scene: 4,000 trees of six models and 450 seedlings ----
const MIX = [["spruce", 700], ["spruce-b", 900], ["spruce-sapling", 800], ["pine", 400], ["pine-b", 600], ["pine-sapling", 600], ["seedling", 450]];
let seed = 7; const rnd = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
function placements(size = 330) {
  seed = 7; const out = [];
  MIX.forEach(([, n], model) => {
    for (let i = 0; i < n; i++) {
      const s = .85 + .3 * rnd(), a = rnd() * 6.283; let x, z;
      do { x = (rnd() - .5) * size; z = (rnd() - .5) * size; } while (Math.hypot(x, z) < 3.5);
      out.push({ model, x, z, s, a });
    }
  });
  return out;
}
const CAMERAS = { high: () => eye([0, 60, 175], [0, 0, 60]), ground: () => eye([0, 1.7, 0], [30, 5, -60]) };
/** Grouping / step of the piece, coarse to fine. */
const LADDER = [[5, 0], [4, 0], [3, 0], [2, 0], [1, 0], [0, 0], [0, 1], [0, 2]];
/** The coarsest rung whose groups' radius stays under `group` pixels and whose piece strays under `edge` pixels. */
function pick(m, ppm, group, edge) {
  const L = m.leaves;
  for (let i = 0; i < LADDER.length; i++) {
    const [g, s] = LADDER[i];
    if (!L.groups[g] || L.groups[g].words.length < 24) continue;
    if (L.groups[g].radius * ppm <= group && L.steps[s].deviation * m.scale * ppm <= edge) return i;
  }
  return LADDER.length - 1;
}
/** Far trees: one stock InstancedMesh a model and rung, its instances the trees, its geometry a whole crown.
 * Near trees: one InstancedMesh of pieces a tree, all sharing the model's one matrix buffer. */
async function forest({ shadows = true, camera = "high", group = 12, edge = 1, frames = 40, move = false, cull = true, floor = LADDER.length - 1 }) {
  const { scene, sun } = stage(shadows, 70), cam = CAMERAS[camera](), trees = placements(), parts = [], lists = new Map();
  const look = new T.Vector3(); cam.getWorldDirection(look);
  sun.target.position.copy(cam.position).addScaledVector(look, 60).setY(0); sun.position.copy(sun.target.position).add(new T.Vector3(60, 90, 40));
  const M = []; for (const [n] of MIX) M.push(await load(n));
  const slot = (mi, i) => {
    const key = mi * 16 + i; if (lists.has(key)) return lists.get(key);
    const m = M[mi], [g, s] = LADDER[i], cap = MIX[mi][1], l = { n: 0, made: [], fine: null }; lists.set(key, l);
    const w = m.wood[Math.max(0, m.wood.length - 1 - (g >= 3 ? 0 : g >= 1 ? 1 : 2))];
    const add = (geometry, material) => {
      const mesh = new T.InstancedMesh(geometry, material, cap); mesh.instanceMatrix.setUsage(T.DynamicDrawUsage);
      mesh.frustumCulled = false; mesh.castShadow = mesh.receiveShadow = true; scene.add(mesh); l.made.push(mesh); parts.push(mesh);
    };
    if (s === 0) add(crown(m.leaves, g, s), green(m, { vertexColors: true }));
    else l.fine = { geometry: piece(m.leaves, s), matrix: new T.InstancedBufferAttribute(matrices(m.leaves, g), 16), material: green(m), pool: [] };
    add(timber(w), brown(m)); return l;
  };
  const fr = new T.Frustum(), pv = new T.Matrix4(), sphere = new T.Sphere(), shown = {}, up = new T.Vector3(0, 1, 0);
  const TM = trees.map(t => new T.Matrix4().compose(new T.Vector3(t.x, 0, t.z), new T.Quaternion().setFromAxisAngle(up, t.a), new T.Vector3(t.s, t.s, t.s)));
  const R = M.map(m => Math.hypot(...m.leaves.reference.extent) / 2);
  const update = () => {
    for (const l of lists.values()) l.n = 0;
    for (const k in shown) shown[k] = 0;
    fr.setFromProjectionMatrix(pv.multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse), cam.coordinateSystem);
    const p = cam.position;
    for (let i = 0; i < trees.length; i++) {
      const t = trees[i], r = R[t.model] * t.s; sphere.center.set(t.x, r * .8, t.z); sphere.radius = r + (shadows ? 8 : 0);
      if (cull && !fr.intersectsSphere(sphere)) continue;
      const d = Math.max(1, Math.hypot(t.x - p.x, p.y - Math.min(p.y, r * 1.2), t.z - p.z) - r * .3);
      const k = Math.min(floor, pick(M[t.model], FOCAL * t.s / d, group, edge)), l = slot(t.model, k);
      for (const mesh of l.made) mesh.instanceMatrix.array.set(TM[i].elements, 16 * l.n);
      if (l.fine) {
        let mesh = l.fine.pool[l.n];
        if (!mesh) {
          mesh = l.fine.pool[l.n] = new T.InstancedMesh(l.fine.geometry, l.fine.material, l.fine.matrix.count);
          mesh.instanceMatrix = l.fine.matrix; mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.castShadow = mesh.receiveShadow = true; scene.add(mesh);
        }
        mesh.matrix.copy(TM[i]); mesh.matrixWorldNeedsUpdate = true; mesh.visible = true;
      }
      l.n++; shown[k] = (shown[k] ?? 0) + 1;
    }
    for (const l of lists.values()) {
      for (const mesh of l.made) {
        mesh.count = l.n; mesh.visible = l.n > 0; if (!l.n) continue;
        mesh.instanceMatrix.clearUpdateRanges(); mesh.instanceMatrix.addUpdateRange(0, 16 * l.n); mesh.instanceMatrix.needsUpdate = true;
      }
      if (l.fine) for (let i = l.n; i < l.fine.pool.length; i++) l.fine.pool[i].visible = false;
    }
  };
  update();
  const row = await time(scene, cam, frames, move ? () => { cam.position.x += .03; cam.updateMatrixWorld(); update(); } : update);
  let mem = 0; for (const p of parts) mem += bytes(p.geometry);
  window.held = { scene, cam };
  return { api, camera, shadows, group, edge, move, ...row, shown: Object.fromEntries(Object.entries(shown).filter(([, v]) => v).map(([k, v]) => [LADDER[k].join("/"), v])), geometryMB: r2(mem / 1048576) };
}
// ---- The proposal: groups cut by size, whole-tree meshes from there down to the 6-triangle shoot, cells of shoots close up ----
const SIZES = [3.2, 1.6, .8, .4, .2], WHOLE = SIZES.length;
/** Whole-tree steps, coarse to fine: groups of each size, each as wide as covers what the full crown covers, then every shoot at its coarsest. */
async function steps(m) {
  if (m.steps) return m.steps;
  const L = m.leaves, top = L.reference.min[1] + L.reference.extent[1], full = matrices(L, 0), n = full.length / 16, t0 = performance.now(), fits = [];
  const scene = new T.Scene(); scene.background = new T.Color(0, 0, 1); const flat = new T.MeshBasicMaterial({ color: new T.Color(1, 1, 0), side: T.DoubleSide });
  const size = 512, target = new T.WebGLRenderTarget(size, size, { samples: 4 }), px = new Uint8Array(4 * size * size);
  const measure = async m16 => {
    const mesh = new T.InstancedMesh(piece(L, 0), flat, m16.length / 16); mesh.instanceMatrix.array.set(m16); mesh.frustumCulled = false; scene.add(mesh); let a = 0;
    const half = Math.max(top, Math.hypot(L.reference.extent[0], L.reference.extent[2])) * .6;
    for (const yaw of [0, .8, 1.6, 2.4]) {
      const cam = new T.OrthographicCamera(-half, half, half, -half, .1, 200); cam.position.set(60 * Math.sin(yaw), top / 2, 60 * Math.cos(yaw)); cam.lookAt(0, top / 2, 0); cam.updateMatrixWorld();
      let read = px;
      if (gpu) { renderer.setRenderTarget(target); renderer.render(scene, cam); renderer.setRenderTarget(null); read = await renderer.readRenderTargetPixelsAsync(target, 0, 0, size, size); }
      else { renderer.setRenderTarget(target); renderer.render(scene, cam); renderer.readRenderTargetPixels(target, 0, 0, size, size, px); renderer.setRenderTarget(null); }
      for (let i = 0; i < size * size * 4; i += 4) a += read[i] / 255;
    }
    scene.remove(mesh); mesh.geometry.dispose(); mesh.dispose(); return a;
  };
  const want = await measure(full);
  for (const D of SIZES) {
    let a = .15, b = 4, wide = 1, m16 = null; const base = fitted(L, 0, 1, D);
    if (base.length / 16 > .6 * n || (fits.length && base.length === fits.at(-1).m16.length)) { fits.push({ size: D, m16: null }); continue; }
    for (let t = 0; t < 7; t++) { wide = Math.sqrt(a * b); m16 = fitted(L, 0, wide, D); (await measure(m16)) < want ? a = wide : b = wide; }
    fits.push({ size: D, m16, wide });
  }
  target.dispose();
  const wood = d => m.wood.findLastIndex(w => w) < 0 ? null : m.wood[Math.min(m.wood.length - 1, d)];
  m.steps = [...fits.map((f, i) => f.m16 && { error: f.size, tris: 6 * f.m16.length / 16, m16: f.m16, geometry: crown(L, 0, 0, f.m16), wood: timber(wood([5, 5, 5, 4, 4][i])) }), { error: 0, tris: 6 * n, geometry: crown(L, 0, 0), wood: timber(wood(3)) }];
  m.prepare = r2(performance.now() - t0); return m.steps;
}
/** The crown's shoots in cells no wider than `size`. */
function cells(m, size) {
  if (m.cells) return m.cells;
  const all = matrices(m.leaves, 0), out = [], stack = [Array.from({ length: all.length / 16 }, (_, i) => i)];
  while (stack.length) {
    const ids = stack.pop(), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (const i of ids) for (let c = 0; c < 3; c++) { lo[c] = Math.min(lo[c], all[16 * i + 12 + c]); hi[c] = Math.max(hi[c], all[16 * i + 12 + c]); }
    const d = hi.map((h, c) => h - lo[c]), c = d.indexOf(Math.max(...d));
    if (d[c] > size) { const cut = (lo[c] + hi[c]) / 2; stack.push(ids.filter(i => all[16 * i + 12 + c] <= cut), ids.filter(i => all[16 * i + 12 + c] > cut)); continue; }
    const a = new Float32Array(16 * ids.length); ids.forEach((i, k) => a.set(all.subarray(16 * i, 16 * i + 16), 16 * k));
    out.push({ matrix: new T.InstancedBufferAttribute(a, 16), n: ids.length, centre: new T.Vector3(...lo.map((l, c) => (l + hi[c]) / 2)), r: Math.hypot(...d) / 2 + .3 });
  }
  return m.cells = out;
}
/** `group`: a group's box on the picture; `edge`: how far a shoot's step may stray; `shade`: how much coarser shadows are. */
async function proposal({ shadows = true, camera = "high", group = 8, edge = .5, frames = 60, move = true, shade = 2, cell = 4, mix, own }) {
  const { scene, sun } = stage(shadows, 70), cam = own ? eye(...own) : CAMERAS[camera](), trees = placements(), lists = new Map(), M = [], pool = [], fr = new T.Frustum(), pv = new T.Matrix4(), ball = new T.Sphere(), up = new T.Vector3(0, 1, 0);
  const look = new T.Vector3(); cam.getWorldDirection(look); sun.target.position.copy(cam.position).addScaledVector(look, 60).setY(0); sun.position.copy(sun.target.position).add(new T.Vector3(60, 90, 40));
  sun.shadow.camera.layers.enable(1);
  for (const [n] of MIX) { const m = await load(n); await steps(m); M.push(m); }
  const TM = trees.map(t => new T.Matrix4().compose(new T.Vector3(t.x, 0, t.z), new T.Quaternion().setFromAxisAngle(up, t.a), new T.Vector3(t.s, t.s, t.s)));
  const R = M.map(m => Math.hypot(...m.leaves.reference.extent) / 2), fine = M.map(m => m.leaves.steps.map((_, s) => piece(m.leaves, s))), mats = M.map(m => [green(m, { vertexColors: true }), brown(m), green(m)]);
  const list = (mi, step, dark) => {
    const key = mi * 32 + step * 2 + (dark ? 1 : 0); let l = lists.get(key); if (l) return l;
    const S = M[mi].steps[step]; l = { n: 0, meshes: [] }; lists.set(key, l); const matrix = new T.InstancedBufferAttribute(new Float32Array(16 * MIX[mi][1]), 16); matrix.setUsage(T.DynamicDrawUsage); l.matrix = matrix;
    for (const [geometry, k] of [[S.geometry, 0], [S.wood, 1]]) {
      const mesh = new T.InstancedMesh(geometry, mats[mi][k], 1); mesh.instanceMatrix = matrix; mesh.frustumCulled = false; mesh.receiveShadow = !dark; mesh.castShadow = dark;
      if (dark) mesh.layers.set(1); // only the sun's shadow camera sees layer 1
      scene.add(mesh); l.meshes.push(mesh);
    }
    return l;
  };
  const near = (mi, c, s, tm, k) => {
    let mesh = pool[k]; const C = M[mi].cells[c];
    if (!mesh) { mesh = pool[k] = new T.InstancedMesh(fine[mi][s], mats[mi][2], 1); mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.receiveShadow = true; scene.add(mesh); }
    mesh.geometry = fine[mi][s]; mesh.material = mats[mi][2]; mesh.instanceMatrix = C.matrix; mesh.count = C.n; mesh.matrix.copy(tm); mesh.matrixWorldNeedsUpdate = true; mesh.visible = true;
  };
  for (const m of M) cells(m, cell);
  const woodsFine = M.map((m, mi) => { const g = timber(m.wood[Math.min(1, m.wood.length - 1)]), x = new T.InstancedMesh(g, mats[mi][1], 64); x.frustumCulled = false; x.receiveShadow = true; scene.add(x); return x; });
  let shown = {}; const p = new T.Vector3();
  const update = () => {
    for (const l of lists.values()) l.n = 0; let used = 0; shown = {}; for (const w of woodsFine) w.count = 0;
    fr.setFromProjectionMatrix(pv.multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse), cam.coordinateSystem);
    for (let i = 0; i < trees.length; i++) {
      const t = trees[i], m = M[t.model], S = m.steps, r = R[t.model] * t.s, h = r * .8; ball.center.set(t.x, h, t.z); ball.radius = r;
      const inside = fr.intersectsSphere(ball); if (!inside) { ball.radius = r + 14; if (!shadows || !fr.intersectsSphere(ball)) continue; }
      const d = Math.max(.5, Math.hypot(t.x - cam.position.x, h - cam.position.y, t.z - cam.position.z) - r), ppm = FOCAL * t.s / d;
      let k = 0; while (k < WHOLE && (!S[k] || S[k].error * ppm > group)) k++;
      if (shadows) { let q = Math.max(0, Math.min(k, WHOLE) - shade); while (!S[q]) q++; const l = list(t.model, q, true); l.matrix.array.set(TM[i].elements, 16 * l.n++); }
      if (!inside) continue;
      const D = m.leaves.steps, bad = ppm * m.scale * D[0].deviation > edge;
      if (k < WHOLE || !bad) { const l = list(t.model, k, false); l.matrix.array.set(TM[i].elements, 16 * l.n++); shown[k] = (shown[k] ?? 0) + 1; continue; }
      const w = woodsFine[t.model]; if (w.count < 64) { w.setMatrixAt(w.count++, TM[i]); w.instanceMatrix.needsUpdate = true; }
      shown.cells = (shown.cells ?? 0) + 1;
      m.cells.forEach((C, c) => {
        p.copy(C.centre).applyMatrix4(TM[i]); ball.center.copy(p); ball.radius = C.r * t.s; if (!fr.intersectsSphere(ball)) return;
        const q = FOCAL * t.s * m.scale / Math.max(.2, p.distanceTo(cam.position) - ball.radius); let s = 0; while (s < D.length - 1 && D[s].deviation * q > edge) s++;
        near(t.model, c, s, TM[i], used++); shown[`s${s}`] = (shown[`s${s}`] ?? 0) + 1;
      });
    }
    for (const l of lists.values()) { for (const mesh of l.meshes) { mesh.count = l.n; mesh.visible = l.n > 0; } if (l.n) { l.matrix.clearUpdateRanges(); l.matrix.addUpdateRange(0, 16 * l.n); l.matrix.needsUpdate = true; } }
    for (const w of woodsFine) w.visible = w.count > 0; for (let i = used; i < pool.length; i++) pool[i].visible = false;
  };
  update(); const row = await time(scene, cam, frames, move ? () => { cam.position.x += .03; cam.updateMatrixWorld(); update(); } : update);
  let mem = 0; for (const m of M) for (const S of m.steps) if (S) mem += bytes(S.geometry) + bytes(S.wood);
  let pieces = 0; for (const m of M) for (const C of m.cells) pieces += 64 * C.n;
  window.held = { scene, cam };
  return { api, camera, shadows, group, edge, shade, ...row, shown, prepare: M.map(m => m.prepare), tris: M.map(m => m.steps.map(S => S ? S.tris + S.wood.index.count / 3 : 0)), stepMB: M.map(m => m.steps.map(S => S ? r2((bytes(S.geometry) + bytes(S.wood)) / 1048576) : 0)), wholeMB: r2(mem / 1048576), shootMB: r2(pieces / 1048576) };
}
/** The picture's triangles, shadows left out, for each way of splitting the detail. */
async function sums({ camera = "high", group = 8, edge = .5, cell = 4 }) {
  const cam = CAMERAS[camera](), fr = new T.Frustum().setFromProjectionMatrix(new T.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse), cam.coordinateSystem), ball = new T.Sphere(), up = new T.Vector3(0, 1, 0), p = new T.Vector3();
  const M = []; for (const [n] of MIX) { const m = await load(n); await steps(m); cells(m, cell); M.push(m); }
  const out = { trees: 0, "full detail": 0, "one shoot step a tree, no groups": 0, "present groups, 12 px": 0, "whole trees, one shoot step near": 0, "whole trees, cells near": 0, "of that cells": 0 };
  for (const t of placements()) {
    const m = M[t.model], L = m.leaves, n = L.groups[0].words.length / 3, r = Math.hypot(...L.reference.extent) / 2 * t.s, h = r * .8; ball.center.set(t.x, h, t.z); ball.radius = r; if (!fr.intersectsSphere(ball)) continue;
    const d = Math.max(.5, Math.hypot(t.x - cam.position.x, h - cam.position.y, t.z - cam.position.z) - r), ppm = FOCAL * t.s / d, tri = s => L.steps[s].indices.length / 3, W = i => m.wood[Math.min(i, m.wood.length - 1)].indices.length / 3;
    let s = 0; while (s < L.steps.length - 1 && L.steps[s].deviation * m.scale * ppm > edge) s++;
    out.trees++; out["full detail"] += n * tri(L.steps.length - 1) + W(0); out["one shoot step a tree, no groups"] += n * tri(s) + W(3);
    const [g, e] = LADDER[Math.max(0, pick(m, ppm, 12, 1))]; out["present groups, 12 px"] += L.groups[g].words.length / 3 * tri(e) + W(g >= 3 ? 5 : g ? 4 : 3);
    let k = 0; while (k < WHOLE && (!m.steps[k] || m.steps[k].error * ppm > group)) k++;
    if (k < WHOLE || !s) { const v = m.steps[k].tris + m.steps[k].wood.index.count / 3; out["whole trees, one shoot step near"] += v; out["whole trees, cells near"] += v; continue; }
    out["whole trees, one shoot step near"] += n * tri(s) + W(1); let near = W(1);
    const tm = new T.Matrix4().compose(new T.Vector3(t.x, 0, t.z), new T.Quaternion().setFromAxisAngle(up, t.a), new T.Vector3(t.s, t.s, t.s));
    for (const C of m.cells) { p.copy(C.centre).applyMatrix4(tm); ball.center.copy(p); ball.radius = C.r * t.s; if (!fr.intersectsSphere(ball)) continue; const q = FOCAL * t.s * m.scale / Math.max(.2, p.distanceTo(cam.position) - ball.radius); let z = 0; while (z < L.steps.length - 1 && L.steps[z].deviation * q > edge) z++; near += C.n * tri(z); }
    out["whole trees, cells near"] += near; out["of that cells"] += near;
  }
  for (const k in out) if (k !== "trees") out[k] = r2(out[k] / 1e6); return { api, camera, group, edge, ...out };
}
/** The bar for height, outline and cover, on the proposal's own steps at the nearest distance each is drawn. */
async function bar({ models = ["spruce", "spruce-b", "spruce-sapling", "pine", "oak", "birch"], group = 8 }) {
  const out = [];
  for (const model of models) {
    const m = await load(model), S = await steps(m), L = m.leaves, top = L.reference.min[1] + L.reference.extent[1], scene = new T.Scene(); scene.background = new T.Color(0, 0, 1);
    const flat = new T.MeshBasicMaterial({ color: new T.Color(1, 1, 0), side: T.DoubleSide }), c = document.createElement("canvas"), x = c.getContext("2d", { willReadFrequently: true }); c.width = width; c.height = height;
    const full = [new T.InstancedMesh(piece(L, L.steps.length - 1), flat, L.groups[0].words.length / 3), new T.Mesh(timber(m.wood[0]), flat)]; full[0].instanceMatrix.array.set(matrices(L, 0));
    const read = async (meshes, d, yaw) => {
      const h = new T.Group(); h.rotation.y = yaw; h.add(...meshes); for (const q of meshes) q.frustumCulled = false; scene.add(h); renderer.render(scene, eye([0, top / 2, d], [0, top / 2, 0])); await fence(); scene.remove(h); h.remove(...meshes);
      x.drawImage(renderer.domElement, 0, 0); const n = Math.min(1400, Math.ceil(top * 1.4 * FOCAL / d)), b = x.getImageData((width - n) >> 1, (height - n) >> 1, n, n).data; let area = 0, first = n, last = 0; const l = Array(n).fill(NaN), r = Array(n).fill(NaN);
      for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const a = 1 - b[4 * (j * n + i) + 2] / 255; area += a; if (a > .25) { if (j < first) first = j; last = j; if (!(l[j] <= i)) l[j] = i; if (!(r[j] >= i)) r[j] = i; } }
      return { area, first, last, l, r };
    };
    for (const s of S) {
      if (!s || !s.error) continue;
      const d = Math.max(top * 1.2 / (height / FOCAL), s.error * FOCAL / group), H = top * FOCAL / d, mine = [new T.Mesh(s.geometry, flat), new T.Mesh(s.wood, flat)], cover = []; let head = 0, sum = 0, n = 0; const sides = [];
      for (let y = 0; y < 8; y++) {
        const A = await read(full, d, y * Math.PI / 4), B = await read(mine, d, y * Math.PI / 4); cover.push(B.area / A.area); if (Math.abs(A.first - B.first) > Math.abs(head)) head = A.first - B.first;
        let e = 0, k = 0; for (let q = 0; q < 24; q++) for (const [f, g, best] of [[A.l, B.l, Math.min], [A.r, B.r, Math.max]]) {
          const from = Math.floor(A.first + (A.last - A.first) * q / 24), to = Math.max(from + 1, Math.floor(A.first + (A.last - A.first) * (q + 1) / 24)), u = f.slice(from, to).filter(Number.isFinite), v = g.slice(from, to).filter(Number.isFinite);
          if (!u.length) continue; e += v.length ? Math.abs(best(...u) - best(...v)) : H; k++; }
        sides.push(e / k); sum += e; n += k;
      }
      out.push({ api, model, size: s.error, from: r2(d), tallPx: Math.round(H), leafTris: s.tris, woodTris: s.wood.index.count / 3, cover: r2(cover.reduce((a, b) => a + b) / 8), low: r2(Math.min(...cover)), high: r2(Math.max(...cover)), headPx: head, headPct: r2(100 * head / H), outlinePx: r2(sum / n), outlinePct: r2(100 * sum / n / H), worstSidePct: r2(100 * Math.max(...sides) / H) });
    }
  }
  return out;
}
/** One tree at each distance: full detail, the proposal, the present groups; native pixels, cut to the tree. */
async function look({ model = "spruce", distances = [30, 60, 100, 200], group = 8, edge = .5, pitch = .35 }) {
  const m = await load(model), S = await steps(m), L = m.leaves, last = L.steps.length - 1, top = L.reference.min[1] + L.reference.extent[1], sheet = document.createElement("canvas"), x = sheet.getContext("2d"), rows = [];
  const tall = distances.map(d => Math.min(1300, Math.ceil(top * 1.35 * FOCAL / d))); sheet.width = 3 * tall[0]; sheet.height = tall.reduce((a, b) => a + b);
  let y = 0;
  for (const [i, d] of distances.entries()) {
    const ppm = FOCAL / d; let k = 0; while (k < WHOLE && (!S[k] || S[k].error * ppm > group)) k++;
    let g = 0; for (let j = 1; j < L.groups.length; j++) if (L.groups[j].radius * ppm <= 12) g = j;
    let fine = 0; while (fine < last && L.steps[fine].deviation * m.scale * ppm > edge) fine++;
    const inst = (s, m16) => { const mesh = new T.InstancedMesh(piece(L, s), green(m), m16.length / 16); mesh.instanceMatrix.array.set(m16); return mesh; };
    const ways = [[inst(last, matrices(L, 0)), new T.Mesh(timber(m.wood[0]), brown(m))],
      k < WHOLE ? [new T.Mesh(S[k].geometry, green(m, { vertexColors: true })), new T.Mesh(S[k].wood, brown(m))] : [inst(fine, matrices(L, 0)), new T.Mesh(timber(m.wood[Math.min(2, m.wood.length - 1)]), brown(m))],
      [inst(g ? 0 : fine, matrices(L, g)), new T.Mesh(timber(m.wood[Math.max(0, m.wood.length - 1 - (g >= 3 ? 0 : g >= 1 ? 1 : 2))]), brown(m))]];
    for (const [w, meshes] of ways.entries()) {
      const { scene } = stage(true, 25), cam = eye([0, top / 2 + d * Math.sin(pitch), d * Math.cos(pitch)], [0, top / 2, 0]);
      for (const mesh of meshes) { mesh.castShadow = mesh.receiveShadow = true; mesh.frustumCulled = false; scene.add(mesh); }
      renderer.render(scene, cam); await fence(); x.drawImage(renderer.domElement, (width - tall[i]) / 2, (height - tall[i]) / 2, tall[i], tall[i], w * tall[0] + (tall[0] - tall[i]) / 2, y, tall[i], tall[i]);
    }
    y += tall[i]; rows.push({ model, distance: d, step: k < WHOLE ? S[k].error : `shoots/${fine}`, tris: k < WHOLE ? S[k].tris : L.groups[0].words.length / 3 * L.steps[fine].indices.length / 3, present: `${g}/${g ? 0 : fine}` });
  }
  window.sheet = sheet; return rows;
}
/** One crown step at many trees, drawn four ways inside one hold. */
async function ways({ model = "spruce", g = 3, s = 0, count = 1000, shadows = false, only }) {
  const m = await load(model), rows = [], cam = eye([0, 60, 175], [0, 0, 40]); seed = 3;
  const up = new T.Vector3(0, 1, 0), TM = Array.from({ length: count }, () => new T.Matrix4().compose(new T.Vector3((rnd() - .5) * 240, 0, (rnd() - .5) * 240), new T.Quaternion().setFromAxisAngle(up, rnd() * 6), new T.Vector3(1, 1, 1)));
  const run = async (way, build) => {
    if (only && !only.includes(way)) return;
    const { scene } = stage(shadows), note = await build(scene) ?? {};
    scene.traverse(o => { if (o.isMesh) o.castShadow = o.receiveShadow = shadows; });
    rows.push({ api, way, model, step: `${g}/${s}`, count, shadows, ...await time(scene, cam, 30), ...note });
    scene.traverse(o => { if (o === scene) return; o.geometry?.dispose(); o.dispose?.(); });
  };
  await run("InstancedMesh, whole crowns", scene => {
    const mesh = new T.InstancedMesh(crown(m.leaves, g, s), green(m, { vertexColors: true }), count);
    TM.forEach((x, i) => mesh.setMatrixAt(i, x)); mesh.frustumCulled = false; scene.add(mesh); return { MB: r2(bytes(mesh.geometry) / 1048576) };
  });
  await run("BatchedMesh, whole crowns", scene => {
    const geo = crown(m.leaves, g, s), mesh = new T.BatchedMesh(count, geo.attributes.position.count, geo.index.count, green(m, { vertexColors: true }));
    const id = mesh.addGeometry(geo); TM.forEach(x => mesh.setMatrixAt(mesh.addInstance(id), x)); mesh.sortObjects = false; mesh.frustumCulled = false; scene.add(mesh);
  });
  await run("InstancedMesh, pieces, one mesh a tree", scene => {
    const geo = piece(m.leaves, s), one = new T.InstancedBufferAttribute(matrices(m.leaves, g), 16), mat = green(m);
    for (const x of TM) { const mesh = new T.InstancedMesh(geo, mat, one.count); mesh.instanceMatrix = one; mesh.matrixAutoUpdate = false; mesh.matrix.copy(x); mesh.frustumCulled = false; scene.add(mesh); }
  });
  await run("InstancedMesh, pieces, one mesh for all trees", scene => {
    const base = matrices(m.leaves, g), n = base.length / 16, mesh = new T.InstancedMesh(piece(m.leaves, s), green(m), n * count), a = new T.Matrix4(), b = new T.Matrix4();
    TM.forEach((x, i) => { for (let k = 0; k < n; k++) mesh.setMatrixAt(i * n + k, b.multiplyMatrices(x, a.fromArray(base, 16 * k))); });
    mesh.frustumCulled = false; scene.add(mesh); return { MB: r2(64 * n * count / 1048576) };
  });
  if (gpu) await run("storage buffers, pieces, indirect count from compute", async scene => {
    const { instanceIndex, storage, positionLocal, normalLocal, Fn, uint, vec4 } = await import("three/tsl");
    const geo = piece(m.leaves, s), base = matrices(m.leaves, g), n = base.length / 16, all = new Float32Array(16 * count);
    TM.forEach((x, i) => all.set(x.elements, 16 * i));
    const A = storage(new T.StorageBufferAttribute(base, 16), "mat4", n), B = storage(new T.StorageBufferAttribute(all, 16), "mat4", count);
    const args = new T.IndirectStorageBufferAttribute(new Uint32Array([geo.index.count, 0, 0, 0, 0]), 5), X = storage(args, "uint", 5); geo.setIndirect(args);
    const mat = new T.MeshStandardNodeMaterial({ color: new T.Color(...m.leaf), side: T.DoubleSide, roughness: .7 });
    mat.positionNode = Fn(() => {
      const t = B.element(instanceIndex.div(uint(n))).toVar(), l = A.element(instanceIndex.mod(uint(n))).toVar();
      normalLocal.assign(t.mul(l.mul(vec4(normalLocal, 0))).xyz.normalize()); return t.mul(l.mul(vec4(positionLocal, 1))).xyz;
    })();
    const mesh = new T.Mesh(geo, mat); mesh.frustumCulled = false; mesh.count = n * count; scene.add(mesh);
    renderer.compute(Fn(() => { X.element(uint(1)).assign(uint(n * count)); })().compute(1));
  });
  return rows;
}
/** One tree at a distance in every step: how much sky it hides and how bright it is, against full detail. */
async function cover({ model = "spruce", distance = 60, steps, organ = false, picture = false }) {
  const m = await load(model), kind = organ ? m.organ : m.leaves, out = [], full = kind.steps.length - 1;
  const scene = new T.Scene(); scene.background = new T.Color(0, 0, 1); scene.add(new T.HemisphereLight(0xffffff, 0x666655, 2));
  const sun = new T.DirectionalLight(0xffffff, 2.5); sun.position.set(3, 5, 4); scene.add(sun);
  const top = kind.reference.min[1] + kind.reference.extent[1], cam = eye([0, 1.7 + top * .35, distance], [0, top * .5, 0]);
  const c = document.createElement("canvas"); c.width = width; c.height = height; const x2 = c.getContext("2d", { willReadFrequently: true });
  const shot = async (g, s, w) => {
    const group = new T.Group(), geo = piece(kind, s), m16 = matrices(kind, g), leaf = green(m), bark = brown(m); leaf.color.b = bark.color.b = 0;
    const mesh = new T.InstancedMesh(geo, leaf, m16.length / 16); mesh.instanceMatrix.array.set(m16); mesh.frustumCulled = false;
    group.add(mesh, new T.Mesh(timber(m.wood[w]), bark)); scene.add(group); renderer.render(scene, cam); await fence();
    x2.drawImage(renderer.domElement, 0, 0); const d = x2.getImageData(0, 0, width, height).data; scene.remove(group); geo.dispose(); mesh.dispose(); return d;
  };
  const stat = d => { let a = 0, l = 0; for (let i = 0; i < d.length; i += 4) { a += 1 - d[i + 2] / 255; l += d[i] + d[i + 1]; } return { a, l: l / Math.max(a, 1) }; };
  const ref = await shot(0, full, 0), R = stat(ref);
  for (const [g, s, w] of steps) {
    if (!kind.groups[g] || !kind.steps[s]) continue;
    const d = await shot(g, s, Math.min(w, m.wood.length - 1)), S = stat(d); let e = 0;
    for (let i = 0; i < d.length; i += 4) e += Math.abs(d[i] + d[i + 1] - ref[i] - ref[i + 1]) / 2;
    out.push({ api, model, organ, distance, step: `${g}/${s}`, wood: w, tris: kind.groups[g].words.length / 3 * kind.steps[s].indices.length / 3, cover: r2(S.a / R.a), light: r2(S.l / R.l), diff: r2(e / R.a), groupPx: r2(kind.groups[g].radius * FOCAL / distance), edgePx: r2(kind.steps[s].deviation * m.scale * FOCAL / distance) });
  }
  return out;
}
/** Every rung at the nearest distance it is drawn, from 8 sides: covered area, height and outline against full detail.
 * The outline is the left and right edge of the picture in 24 bands of height; its error is a share of the tree's height. */
async function whole({ model = "spruce", group = 12, edge = 1, sheet = false, rungs, wood, organ = false, at: fixed, fit }) {
  const m = await load(model), kind = m.leaves, out = [], full = kind.steps.length - 1, top = kind.reference.min[1] + kind.reference.extent[1];
  const scene = new T.Scene(); scene.background = new T.Color(0, 0, 1); scene.add(new T.HemisphereLight(0xffffff, 0x666655, 2));
  const sun = new T.DirectionalLight(0xffffff, 2.5); sun.position.set(3, 5, 4); scene.add(sun);
  const c = document.createElement("canvas"), x2 = c.getContext("2d", { willReadFrequently: true }); c.width = width; c.height = height;
  const make = (g, s, w, wide) => {
    const holder = new T.Group(), geo = piece(kind, s), m16 = wide && g ? fitted(kind, g, wide) : matrices(kind, g), leaf = green(m), bark = brown(m); leaf.color.b = bark.color.b = 0;
    const mesh = new T.InstancedMesh(geo, leaf, m16.length / 16); mesh.instanceMatrix.array.set(m16); mesh.frustumCulled = false;
    holder.add(mesh, new T.Mesh(timber(m.wood[w]), bark)); return holder;
  };
  const read = async (holder, distance, yaw) => {
    const cam = eye([0, top * .5, distance], [0, top * .5, 0]); holder.rotation.y = yaw; scene.add(holder); renderer.render(scene, cam); await fence(); scene.remove(holder);
    x2.drawImage(renderer.domElement, 0, 0); const px = Math.min(1300, Math.ceil(top * 1.3 * FOCAL / distance)), x0 = (width - px) >> 1, y0 = (height - px) >> 1, d = x2.getImageData(x0, y0, px, px).data;
    let area = 0, light = 0, first = px, last = 0; const L = new Float32Array(px).fill(NaN), R = new Float32Array(px).fill(NaN);
    for (let y = 0; y < px; y++) for (let x = 0; x < px; x++) {
      const i = 4 * (y * px + x), a = 1 - d[i + 2] / 255; area += a; light += d[i] + d[i + 1];
      if (a > .25) { if (first > y) first = y; last = y; if (!(L[y] <= x)) L[y] = x; if (!(R[y] >= x)) R[y] = x; }
    }
    return { area, light: light / Math.max(1, area), first, last, L, R, px, H: top * FOCAL / distance };
  };
  const bands = (v, a, b, best) => Array.from({ length: 24 }, (_, k) => { let r = NaN; for (let y = Math.floor(a + (b - a) * k / 24); y < a + (b - a) * (k + 1) / 24; y++) if (Number.isFinite(v[y])) r = Number.isFinite(r) ? best(r, v[y]) : v[y]; return r; });
  const ref = make(0, full, 0), rows = LADDER.map((r, i) => [r, i]).filter(([[g, s], i]) => (!rungs || rungs.includes(i)) && kind.groups[g] && kind.steps[s] && s < full + 1);
  const pics = document.createElement("canvas"); pics.width = 2 * 420; pics.height = 420 * rows.length; const x3 = pics.getContext("2d");
  for (const [k, [[g, s], i]] of rows.entries()) {
    const near = fixed ?? Math.max(top * 1.15 / (height / FOCAL), kind.groups[g].radius * FOCAL / group, kind.steps[s].deviation * m.scale * FOCAL / edge), w = wood?.[i] ?? Math.max(0, m.wood.length - 1 - (g >= 3 ? 0 : g >= 1 ? 1 : 2)), free = h => h.traverse(o => { if (o.isMesh) { o.geometry.dispose(); o.dispose?.(); } });
    let wide = fit ? 1 : 0;
    // The width that covers what the full crown covers, by five tries.
    if (fit && g) { let want = 0; for (const y of [0, 1]) want += (await read(ref, near, y * 1.1)).area;
      let a = .1, b = 3; for (let t = 0; t < 7; t++) { wide = Math.sqrt(a * b); const h = make(g, s, w, wide); let got = 0; for (const y of [0, 1]) got += (await read(h, near, y * 1.1)).area; free(h); got < want ? a = wide : b = wide; } }
    const mine = make(g, s, w, wide);
    let cover = 0, light = 0, head = 0, worst = 0, sum = 0, n = 0; const covers = [];
    for (let y = 0; y < 8; y++) {
      const A = await read(ref, near, y * Math.PI / 4);
      if (sheet && !y) x3.drawImage(c, (width - A.px) / 2, (height - A.px) / 2, A.px, A.px, 0, 420 * k, 420, 420);
      const B = await read(mine, near, y * Math.PI / 4);
      if (sheet && !y) x3.drawImage(c, (width - A.px) / 2, (height - A.px) / 2, A.px, A.px, 420, 420 * k, 420, 420);
      covers.push(B.area / A.area); cover += B.area / A.area / 8; light += B.light / A.light / 8;
      const h = (A.first - B.first) / A.H; if (Math.abs(h) > Math.abs(head)) head = h;
      const e = [[bands(A.L, A.first, A.last, Math.min), bands(B.L, A.first, A.last, Math.min)], [bands(A.R, A.first, A.last, Math.max), bands(B.R, A.first, A.last, Math.max)]];
      for (const [a, b] of e) a.forEach((v, j) => { const q = Number.isFinite(b[j]) ? Math.abs(v - b[j]) / A.H : 1; if (!Number.isFinite(v)) return; worst = Math.max(worst, q); sum += q; n++; });
    }
    out.push({ api, model, step: `${g}/${s}`, wide: r2(wide), wood: w, from: r2(near), tall: Math.round(top * FOCAL / near), leafTris: (mine.children[0].count) * kind.steps[s].indices.length / 3, woodTris: m.wood[w].indices.length / 3, cover: r2(cover), low: r2(Math.min(...covers)), light: r2(light), headPct: r2(100 * head), outlinePct: r2(100 * sum / n), worstPct: r2(100 * worst) });
    mine.traverse(o => { if (o.isMesh) { o.geometry.dispose(); o.dispose?.(); } });
  }
  window.sheet = sheet && pics; ref.traverse(o => { if (o.isMesh) o.geometry.dispose(); });
  return out;
}
async function still() { if (window.sheet) { const u = window.sheet.toDataURL("image/png"); window.sheet = null; return u; } renderer.render(held.scene, held.cam); const url = renderer.domElement.toDataURL("image/png"); return url; }
window.trial = { start, baseline, forest, proposal, look, bar, sums, ways, cover, whole, still }; window.ready = true;
