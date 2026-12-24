/* The page half of three-steps.mjs: one tree in full detail and each of its
 * steps, drawn from eight sides at the nearest distance the step is drawn,
 * and what the two pictures share.
 *
 * The step is read as a game draws it, and so is the tree's shape. The tree's
 * light is read from the same view drawn sharply, at `dense` pixels a metre,
 * and its cover at half that many. A needle is a tenth of a pixel wide
 * out there, and a graphics card reads the light of so thin a triangle past
 * its edge, where its normal no longer points at the camera: against the sun a
 * spruce drawn needle by needle comes out well over half too bright at 200 m,
 * and settles only as the pixels get smaller than the needles. */
import {
  DataUtils, DirectionalLight, HalfFloatType, HemisphereLight, Mesh, PCFShadowMap, PerspectiveCamera, Scene, Vector3, WebGLRenderer, WebGLRenderTarget,
} from "three";
import { TreeEngine, presetById } from "telperion";
import { buildThreeSteps, buildThreeTree } from "../../packages/three/three.ts";

const TILE = 2048;
let engine, renderer;

/** A picture `size` pixels a side, or the tile of a larger one the camera is
 * set to, as linear half floats over nothing. */
function shoot(scene, camera, size) {
  const target = new WebGLRenderTarget(size, size, { samples: 4, type: HalfFloatType }), raw = new Uint16Array(4 * size * size);
  renderer.setRenderTarget(target);
  renderer.clear();
  renderer.render(scene, camera);
  renderer.readRenderTargetPixels(target, 0, 0, size, size, raw);
  renderer.setRenderTarget(null);
  target.dispose();
  return Float32Array.from(raw, v => DataUtils.fromHalfFloat(v));
}

/** The same picture drawn `fine` times as sharp and averaged back. */
function sharp(scene, camera, size, fine) {
  const whole = size * fine, tile = Math.min(whole, Math.floor(TILE / fine) * fine), out = new Float32Array(4 * size * size);
  for (let top = 0; top < whole; top += tile) for (let left = 0; left < whole; left += tile) {
    camera.setViewOffset(whole, whole, left, top, tile, tile);
    const raw = shoot(scene, camera, tile);
    for (let y = 0; y < tile; y++) for (let x = 0; x < tile; x++) {
      const from = 4 * (y * tile + x);
      if (!raw[from + 3]) continue;
      // Rows run up from a picture's foot, tiles down from its head.
      const row = Math.floor((whole - top - tile + y) / fine), column = Math.floor((left + x) / fine);
      if (row < 0 || column >= size) continue;
      for (let c = 0; c < 4; c++) out[4 * (row * size + column) + c] += raw[from + c] / fine ** 2;
    }
  }
  camera.clearViewOffset();
  return out;
}

/** Covered pixels, the highest row, each row's ends and the mean light. */
export function read(raw, size) {
  let area = 0, light = 0, top = 0, bottom = size; const rows = [];
  for (let y = 0; y < size; y++) {
    let left = -1, right = -1;
    for (let x = 0; x < size; x++) {
      const i = 4 * (y * size + x), a = raw[i + 3];
      area += a;
      light += 0.2126 * raw[i] + 0.7152 * raw[i + 1] + 0.0722 * raw[i + 2];
      // A quarter-covered pixel is the least a person could see of an edge.
      if (a < 0.25) continue;
      if (left < 0) left = x;
      right = x;
    }
    rows.push(left < 0 ? null : [left, right]);
    if (left >= 0) { top = y; bottom = Math.min(bottom, y); }
  }
  return { area, light: light / area, top, height: top - bottom, rows };
}

/** `presetId` at `age` in full and in its steps, in a scene with a sun. */
export async function stage({ presetId, age, seed, bare = false, shadows = true }) {
  engine ??= await TreeEngine.create();
  renderer ??= new WebGLRenderer({ alpha: true, antialias: false });
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  renderer.setClearColor(0, 0);
  const family = structuredClone(presetById(presetId));
  if (age) family.age = age;
  if (seed) family.skeleton.seed += seed;
  const output = engine.build(family, { surface: true, foliage: !bare, steps: true });
  engine.release();
  if (bare) for (const s of output.steps.levels) s.foliage.indices = new Uint32Array();
  const whole = buildThreeTree(output, family), made = buildThreeSteps(output, family);
  // The tree as it stands once its bark and its leaves have their maps.
  await whole.ready;
  const box = output.diagnostics.surfaceBounds, height = box.max[1], reach = Math.max(...[0, 2].flatMap(k => [-box.min[k], box.max[k]]));
  const extent = Math.max(height / 2, reach * 1.2) * 1.1, middle = new Vector3(0, height / 2, 0);
  const scene = new Scene(), sun = new DirectionalLight(0xffffff, 3), camera = new PerspectiveCamera();
  sun.castShadow = shadows; sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -2 * extent, right: 2 * extent, top: 2 * extent, bottom: -2 * extent, near: 0.1, far: 8 * extent });
  sun.shadow.normalBias = 0.05;
  sun.target.position.copy(middle);
  scene.add(sun, sun.target, new HemisphereLight(0xbfd4ff, 0x55503a, 1));
  const steps = made.steps.map(({ error, foliage, wood }) => ({ error, parts: [new Mesh(foliage, made.foliage), new Mesh(wood, made.wood)] }));
  for (const part of [whole, ...steps.flatMap(s => s.parts)]) part.traverse(o => { o.castShadow = o.receiveShadow = true; });
  /** Looks from turn `k` of `sides`, the sun behind the camera or, at -1,
   * before it, `metre` pixels a metre, from as far as a usual game camera sees
   * that many. Returns the picture's side in pixels. A picture of a part of
   * the tree is `half` metres to its edge. */
  const look = (k, sides, side, metre, half = extent) => {
    const turn = (k + 0.3) / sides * 2 * Math.PI, toward = new Vector3(Math.cos(turn), 0, Math.sin(turn)), away = 1500 / metre;
    Object.assign(camera, { fov: 2 * Math.atan(half / away) * 180 / Math.PI, near: Math.max(away - 3 * extent, away / 20), far: away + 3 * extent }).updateProjectionMatrix();
    camera.position.copy(middle).addScaledVector(toward, away);
    camera.lookAt(middle);
    sun.position.copy(middle).addScaledVector(toward, side * 3 * extent).add(new Vector3(0, 2.4 * extent, 0));
    return Math.ceil(2 * half * metre);
  };
  const draw = (drawn, size, fine = 1) => {
    scene.add(...drawn);
    const raw = fine > 1 ? sharp(scene, camera, size, fine) : shoot(scene, camera, size);
    scene.remove(...drawn);
    return raw;
  };
  /** The tree itself, each leaf straying at most `error` metres. */
  const near = error => {
    const tree = buildThreeTree(output, family, { error });
    tree.traverse(o => { o.castShadow = o.receiveShadow = true; });
    return tree;
  };
  const dispose = () => { whole.dispose(); made.dispose(); sun.shadow.map?.dispose(); };
  const gl = renderer.getContext();
  return { family, height, extent, output, scene, camera, renderer, sun, near, steps, whole: [whole], look, draw, dispose, timings: output.diagnostics.timings, adapter: gl.getParameter(gl.RENDERER) };
}

/** How far each step strays from the whole tree when a group is `pixels`
 * wide. Its light is read from `lit` of the `sides`, with the sun behind the
 * camera and before it; a bare tree's is not. */
export async function measure({ pixels = 6, sides = 8, lit = 2, dense = 240, largest = TILE, ...tree }) {
  const { family, steps, whole, look, draw, dispose, timings, adapter } = await stage(tree), report = [];
  for (const { error, parts } of steps) {
    const metre = pixels / error, fine = Math.max(1, Math.round(dense / metre)), half = Math.ceil(fine / 2), size = look(0, sides, 1, metre);
    if (size > largest) break;
    const [crown, wood] = parts.map(p => p.geometry.index.count / 3);
    const row = { error, away: 1500 / metre, crown, wood, cover: 0, least: 9, height: 0, top: 0, outline: 0, light: [], full: [] };
    for (let k = 0; k < sides; k++) {
      look(k, sides, 1, metre);
      const [a, b] = [whole, parts].map(drawn => read(draw(drawn, size), size));
      const share = b.area / read(draw(whole, size, half), size).area;
      row.cover += share / sides;
      row.least = Math.min(row.least, share);
      row.height = Math.max(row.height, a.height);
      row.top = Math.max(row.top, Math.abs(a.top - b.top));
      const ends = a.rows.flatMap((r, y) => r && b.rows[y] ? r.map((x, i) => Math.abs(x - b.rows[y][i])) : []);
      row.outline = Math.max(row.outline, ends.reduce((sum, off) => sum + off, 0) / ends.length);
    }
    for (const side of tree.bare ? [] : [1, -1]) {
      const light = [0, 0, 0];
      for (let k = 0; k < sides; k += sides / lit) {
        look(k, sides, side, metre);
        const seen = [draw(whole, size, fine), draw(parts, size), draw(whole, size)].map(raw => read(raw, size));
        seen.forEach((s, i) => { light[i] += s.light; });
      }
      row.light.push(light[1] / light[0]);
      row.full.push(light[2] / light[0]);
    }
    report.push(row);
  }
  dispose();
  return { presetId: tree.presetId, age: family.age, bare: tree.bare, stepsMs: timings.stepsMs, coreMs: timings.coreMs, adapter, report };
}
