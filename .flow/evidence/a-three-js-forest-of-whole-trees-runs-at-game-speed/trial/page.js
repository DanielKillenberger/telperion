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
    const t1 = performance.now(); renderer.render(scene, camera);
    const t2 = performance.now(); if (gpu) seen = { calls: renderer.info.render.drawCalls, triangles: renderer.info.render.triangles }; await fence(); const t3 = performance.now();
    if (i >= 0) { up.push(t1 - t0); cpu.push(t2 - t1); all.push(t3 - t0); }
    if (i >= 2 && all.reduce((a, b) => a + b, 0) > 6000) break;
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
  const base = "../raw/data/";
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
/** A whole crown as one plain mesh: step `s` at every placement of grouping `g`. */
function crown(kind, g, s) {
  const p = piece(kind, s), m = matrices(kind, g), n = m.length / 16;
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
async function still() { renderer.render(held.scene, held.cam); const url = renderer.domElement.toDataURL("image/png"); return url; }
window.trial = { start, baseline, forest, ways, cover, still }; window.ready = true;
