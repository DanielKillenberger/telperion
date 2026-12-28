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
  DirectionalLight, HalfFloatType, HemisphereLight, Mesh, PCFShadowMap, PerspectiveCamera, RenderTarget, Scene, Vector3, WebGLRenderer, WebGLRenderTarget,
} from "three";
import * as tsl from "three/tsl";
import { WebGPURenderer } from "three/webgpu";
import { TreeEngine, presetById } from "telperion";
import { buildThreeSteps, buildThreeTree } from "../../packages/three/three.ts";

const TILE = 2048;
const renderers = {};
let engine;

/** What draws, by its own name: Chrome calls all of them "WebKit WebGL". */
const drawnBy = gl => gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info")?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER);

/** Who draws: `webgl` is WebGLRenderer, `webgpu` is WebGPURenderer, and `nodes`
 * the latter on the WebGL 2 it falls back to. */
async function rendererOf(api) {
  if (renderers[api]) return renderers[api];
  const made = api === "webgl" ? new WebGLRenderer({ alpha: true, antialias: false }) : new WebGPURenderer({ alpha: true, antialias: false, forceWebGL: api === "nodes" });
  await made.init?.();
  if (api === "webgpu" && !made.backend.isWebGPUBackend) throw Error("inconclusive: this browser gave no WebGPU adapter");
  made.shadowMap.enabled = true;
  made.shadowMap.type = PCFShadowMap;
  made.setClearColor(0, 0);
  return renderers[api] = made;
}

/** A picture `size` pixels a side, or the tile of a larger one the camera is
 * set to, as linear half floats over nothing, its rows running up. */
async function shoot(renderer, scene, camera, size) {
  const target = new (renderer.isWebGPURenderer ? RenderTarget : WebGLRenderTarget)(size, size, { samples: 4, type: HalfFloatType });
  let raw = new Uint16Array(4 * size * size);
  renderer.setRenderTarget(target);
  renderer.render(scene, camera);
  if (renderer.isWebGPURenderer) raw = await renderer.readRenderTargetPixelsAsync(target, 0, 0, size, size);
  else renderer.readRenderTargetPixels(target, 0, 0, size, size, raw);
  renderer.setRenderTarget(null);
  target.dispose();
  const out = new Float32Array(new Float16Array(raw.buffer, raw.byteOffset, raw.length));
  // WebGPU's rows run down.
  if (renderer.backend?.isWebGPUBackend) for (let y = 0, row = 4 * size; y < size >> 1; y++) {
    const from = y * row, to = (size - 1 - y) * row, kept = out.slice(from, from + row);
    out.copyWithin(from, to, to + row);
    out.set(kept, to);
  }
  return out;
}

/** The same picture drawn `fine` times as sharp, in even tiles of at most `most`
 * pixels a side, which hardly reach past it, and averaged back. */
async function sharp(renderer, scene, camera, size, fine, most) {
  const whole = size * fine, tile = Math.ceil(size / Math.ceil(size / Math.floor(most / fine))) * fine, out = new Float32Array(4 * size * size);
  for (let top = 0; top < whole; top += tile) for (let left = 0; left < whole; left += tile) {
    camera.setViewOffset(whole, whole, left, top, tile, tile);
    const raw = await shoot(renderer, scene, camera, tile);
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

/** `presetId` at `age`, or the tree of a `recipe`, in full and in its steps, in
 * a scene with a sun. A sharp picture is drawn in tiles of `tile` pixels. */
export async function stage({ presetId, recipe, age, seed, bare = false, shadows = true, api = "webgl", maps, finest, tile = TILE }) {
  engine ??= await TreeEngine.create();
  const renderer = await rendererOf(api), options = { maps, ...(api !== "webgl" && { tsl }) };
  const family = structuredClone(presetById(recipe ? "ordinary" : presetId));
  for (const [part, own] of Object.entries(recipe ?? {})) family[part] = own instanceof Object ? { ...family[part], ...own } : own;
  if (age) family.age = age;
  if (seed) family.skeleton.seed += seed;
  if (bare) family.bloom.displayPhase = 0; // Midwinter: the steps always carry the leaves of their season, so no game gets a summer tree's without them.
  const output = engine.build(family, { surface: true, foliage: true, steps: finest === undefined ? true : { finest } });
  engine.release();
  if (bare && output.steps.levels.some(s => s.foliage.indices.length)) throw Error(`${presetId} has leaves in winter`);
  const whole = buildThreeTree(output, family, options), made = buildThreeSteps(output, family, options);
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
  const steps = made.steps.map(({ error, foliage, wood }, i) => ({ error, far: output.steps.levels[i].far, parts: [new Mesh(foliage, made.foliage), new Mesh(wood, made.wood)] }));
  for (const part of [whole, ...steps.flatMap(s => s.parts)]) part.traverse(o => { o.castShadow = o.receiveShadow = true; });
  /** Looks from turn `k` of `sides`, the sun behind the camera or, at -1,
   * before it, `metre` pixels a metre, from as far as a usual game camera sees
   * that many, or `above` it from straight overhead. Returns the picture's side
   * in pixels. A picture of a part of the tree is `half` metres to its edge. */
  const look = (k, sides, side, metre, half = extent, above = false) => {
    const turn = (k + 0.3) / sides * 2 * Math.PI, toward = new Vector3(Math.cos(turn), 0, Math.sin(turn)), away = 1500 / metre;
    Object.assign(camera, { fov: 2 * Math.atan(half / away) * 180 / Math.PI, near: Math.max(away - 3 * extent, away / 20), far: away + 3 * extent }).updateProjectionMatrix();
    camera.up.set(0, 1, 0);
    if (above) camera.up.copy(toward).negate();
    camera.position.copy(middle).addScaledVector(above ? new Vector3(0, 1, 0) : toward, away);
    camera.lookAt(middle);
    sun.position.copy(middle).addScaledVector(toward, side * 3 * extent).add(new Vector3(0, 2.4 * extent, 0));
    return Math.ceil(2 * half * metre);
  };
  const draw = async (drawn, size, fine = 1) => {
    scene.add(...drawn);
    // One view's shadows are drawn once, however many tiles it has:
    // WebGPURenderer draws them again only after a frame of the page.
    if (renderer.isWebGPURenderer) for (let i = 0; i < 2; i++) await new Promise(requestAnimationFrame);
    else Object.assign(renderer.shadowMap, { autoUpdate: false, needsUpdate: true });
    const raw = fine > 1 ? await sharp(renderer, scene, camera, size, fine, tile) : await shoot(renderer, scene, camera, size);
    scene.remove(...drawn);
    return raw;
  };
  /** The tree itself, each leaf straying at most `error` metres. */
  const near = error => {
    const tree = buildThreeTree(output, family, { ...options, error });
    tree.traverse(o => { o.castShadow = o.receiveShadow = true; });
    return tree;
  };
  const dispose = () => { whole.dispose(); made.dispose(); sun.shadow.map?.dispose(); };
  return { family, height, extent, output, scene, camera, renderer, sun, near, steps, whole: [whole], look, draw, dispose, timings: output.diagnostics.timings, adapter: api === "webgl" ? drawnBy(renderer.getContext()) : api };
}

/** How far each step strays from the whole tree when a group is `pixels`
 * wide. Its light is read from `lit` of the `sides`, with the sun behind the
 * camera and before it; a bare tree's is not. A step whose groups are wider
 * than an eighth of the tree is looked at from overhead too. The tree's own
 * light, and its cover from the sides, are read once for all of those: they
 * are as sharp for each. A step asked from `above` is looked at from overhead
 * whatever its size. With `chance` only the far steps and the others down
 * to that many metres are read, and of them what a few triangles leave to chance: how much they
 * cover and how bright they are. With `near` no far step is read, and with a
 * number only the step whose groups are that wide, however small the tree; `suns` are 1 behind the
 * camera and -1 before it. */
export async function measure({ pixels = 6, sides = 8, lit = 2, suns = [1, -1], near, dense = 240, largest = TILE, chance = 0, above = false, ...tree }) {
  const { family, steps, whole, look, draw, dispose, timings, adapter } = await stage(tree), report = [], own = {};
  for (const { error, far: wide, parts } of steps) {
    const far = wide && typeof near !== 'number';
    if (near && (far || near !== true && Math.abs(error / near - 1) > 0.05)) continue;
    // An area needs a less sharp picture than the light.
    const metre = pixels / error, fine = Math.max(1, Math.round(dense / metre)), half = Math.max(1, Math.round(120 / metre)), size = look(0, sides, 1, metre);
    if (size > largest || !far && error < chance) break;
    const [crown, wood] = parts.map(p => p.geometry.index.count / 3);
    const row = { error, far, away: 1500 / metre, crown, wood, cover: 0, least: 9, height: 0, top: 0, outline: 0, light: [], full: [] };
    // The same share of the picture in every step, whose edges are as far from
    // the tree. Not so from above, where the nearer camera sees the top larger.
    const covered = async () => read(await draw(whole, size, half), size).area / size ** 2, seen = k => far ? `side ${k}` : `${error} side ${k}`;
    for (let k = 0; k < sides; k++) {
      look(k, sides, 1, metre);
      const b = read(await draw(parts, size), size);
      const share = b.area / size ** 2 / (own[seen(k)] ??= await covered());
      row.cover += share / sides;
      row.least = Math.min(row.least, share);
      if (chance) continue;
      const a = read(await draw(whole, size), size);
      row.height = Math.max(row.height, a.height);
      row.top = Math.max(row.top, Math.abs(a.top - b.top));
      const ends = a.rows.flatMap((r, y) => r && b.rows[y] ? r.map((x, i) => Math.abs(x - b.rows[y][i])) : []);
      row.outline = Math.max(row.outline, ends.reduce((sum, off) => sum + off, 0) / ends.length);
    }
    if (far || above) {
      look(0, sides, 1, metre, undefined, true);
      row.above = read(await draw(parts, size), size).area / size ** 2 / await covered();
    }
    for (const [side, above] of tree.bare ? [] : [...suns.map(sun => [sun]), ...far ? [[1, true]] : []]) {
      const light = async (drawn, sharper) => {
        let sum = 0;
        for (let k = 0; k < sides; k += sides / lit) {
          look(k, sides, side, metre, undefined, above);
          sum += read(await draw(drawn, size, sharper), size).light;
        }
        return sum;
      };
      const of = far ? `${side} ${above}` : `${error} ${side}`;
      own[of] ??= await light(whole, fine);
      row.light.push(await light(parts) / own[of]);
      // Said beside the figures alone, and each picture of a whole tree is seconds in software.
      if (!far && !chance && !near) row.full.push(await light(whole) / own[of]);
    }
    report.push(row);
  }
  dispose();
  return { presetId: tree.presetId, age: family.age, bare: tree.bare, stepsMs: timings.stepsMs, coreMs: timings.coreMs, adapter, report };
}
