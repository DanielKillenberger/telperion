/* The page half of three-steps.mjs: one tree in full detail and each of its
 * steps, drawn from eight sides at the nearest distance the step is drawn,
 * and what the two pictures share.
 *
 * The step is read as a game draws it, the tree's cover and light from the
 * same view drawn `fine` times as sharp. A needle is a tenth of a pixel wide out there, and a graphics card
 * reads the light of so thin a triangle past its edge, where its normal no
 * longer points at the camera: against the sun a spruce drawn needle by needle
 * comes out 2.7 times too bright at 200 m, and settles only as the pixels get
 * smaller than the needles. */
import {
  DirectionalLight, HalfFloatType, HemisphereLight, Mesh, PerspectiveCamera, PCFShadowMap, Scene, Vector3, WebGLRenderer, WebGLRenderTarget,
  DataUtils,
} from "three";
import { TreeEngine, presetById } from "telperion";
import { buildThreeSteps, buildThreeTree } from "telperion/three";

let engine, renderer;

/** A square picture `size` pixels a side, read as linear colour over nothing. */
function shoot(scene, camera, target) {
  renderer.setRenderTarget(target);
  renderer.clear();
  renderer.render(scene, camera);
  const n = target.width, raw = new Uint16Array(4 * n * n);
  renderer.readRenderTargetPixels(target, 0, 0, n, n, raw);
  renderer.setRenderTarget(null);
  return raw;
}

/** Covered pixels, the highest row, each row's ends and the mean colour. */
function read(raw, n) {
  let area = 0, top = 0, bottom = n; const sum = [0, 0, 0], rows = [];
  for (let y = 0; y < n; y++) {
    let left = -1, right = -1;
    for (let x = 0; x < n; x++) {
      const i = 4 * (y * n + x);
      if (!raw[i + 3]) continue;
      const a = DataUtils.fromHalfFloat(raw[i + 3]);
      area += a;
      for (let c = 0; c < 3; c++) sum[c] += DataUtils.fromHalfFloat(raw[i + c]);
      // A quarter-covered pixel is the least a person could see of an edge.
      if (a < 0.25) continue;
      if (left < 0) left = x;
      right = x;
    }
    rows.push(left < 0 ? null : [left, right]);
    if (left >= 0) { top = y; bottom = Math.min(bottom, y); }
  }
  return { area, top, height: top - bottom, rows, colour: sum.map(s => s / area) };
}

/** What is drawn covers, in pixels of a picture `n` a side, and its mean light,
 * drawn `fine` times as sharp in tiles the card can hold. */
function sharp(scene, camera, n, fine) {
  const whole = n * fine, tile = Math.min(whole, 2048), sum = [0, 0, 0, 0];
  const target = new WebGLRenderTarget(tile, tile, { samples: 4, type: HalfFloatType });
  for (let y = 0; y < whole; y += tile) for (let x = 0; x < whole; x += tile) {
    camera.setViewOffset(whole, whole, x, y, tile, tile);
    const { area, colour } = read(shoot(scene, camera, target), tile);
    if (area) [...colour.map(c => c * area), area].forEach((v, k) => { sum[k] += v; });
  }
  camera.clearViewOffset();
  target.dispose();
  return { area: sum[3] / fine ** 2, light: luminance(sum) / sum[3] };
}

/** `presetId` at `age`: how far each step strays from the whole tree when a
 * group is `pixels` wide, the sun behind the camera and before it. `lit` of
 * the sides have their cover and light measured. */
export async function measure({ presetId, age, seed, pixels = 12, sides = 8, lit = 2, fine = 32, bare = false, largest = 2048, shadows = true, normalBias = 0.05, stills = false }) {
  engine ??= await TreeEngine.create();
  renderer ??= new WebGLRenderer({ alpha: true, antialias: false });
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  renderer.setClearColor(0, 0);
  const family = structuredClone(presetById(presetId));
  if (age) family.age = age;
  if (seed) family.skeleton.seed += seed;
  const output = engine.build(family, { surface: true, foliage: !bare, steps: true });
  const { stepsMs, coreMs } = output.diagnostics.timings;
  if (bare) for (const s of output.steps.levels) s.foliage.indices = new Uint32Array();
  engine.release();
  const whole = buildThreeTree(output, family), made = buildThreeSteps(output, family);
  const box = output.diagnostics.surfaceBounds, height = box.max[1], reach = Math.max(...[0, 2].flatMap(k => [-box.min[k], box.max[k]]));
  const extent = Math.max(height / 2, reach * 1.2) * 1.1, middle = new Vector3(0, height / 2, 0);
  const scene = new Scene(), sun = new DirectionalLight(0xffffff, 3);
  sun.castShadow = shadows; sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -2 * extent, right: 2 * extent, top: 2 * extent, bottom: -2 * extent, near: 0.1, far: 8 * extent });
  sun.shadow.normalBias = normalBias;
  scene.add(sun, sun.target, new HemisphereLight(0xbfd4ff, 0x55503a, 1));
  sun.target.position.copy(middle);
  whole.traverse(o => { o.castShadow = o.receiveShadow = true; });
  const report = [], pictures = [];
  for (const step of made.steps) {
    const ppm = pixels / step.error, n = Math.ceil(2 * extent * ppm);
    if (n > largest) break;
    // As far off as a usual game camera would see this many pixels a metre.
    const distance = 1500 / ppm, camera = new PerspectiveCamera(2 * Math.atan(extent / distance) * 180 / Math.PI, 1, distance / 20, distance * 3);
    const target = new WebGLRenderTarget(n, n, { samples: 4, type: HalfFloatType });
    const coarse = [new Mesh(step.foliage, made.foliage), new Mesh(step.wood, made.wood)];
    coarse.forEach(o => { o.castShadow = o.receiveShadow = true; });
    const of = (drawn, see) => { scene.add(...drawn); const seen = see(); scene.remove(...drawn); return seen; };
    const picture = () => shoot(scene, camera, target), both = () => [[whole], coarse].map(drawn => of(drawn, picture));
    const facing = (k, side) => {
      const turn = (k + 0.3) / sides * 2 * Math.PI, toward = new Vector3(Math.cos(turn), 0, Math.sin(turn));
      camera.position.copy(middle).addScaledVector(toward, distance);
      camera.lookAt(middle);
      sun.position.copy(middle).addScaledVector(toward, side * 3 * extent).add(new Vector3(0, 2.4 * extent, 0));
    };
    const row = { error: step.error, away: distance, side: n, crown: step.foliage.index.count / 3, wood: step.wood.index.count / 3, cover: 0, least: 9, height: 0, top: 0, outline: 0, light: [], pixels: [] };
    for (let k = 0; k < sides; k++) {
      facing(k, 1);
      const [full, drawn] = both(), [a, b] = [full, drawn].map(raw => read(raw, n));
      if (stills && !k) pictures.push([full, n], [drawn, n]);
      row.height = Math.max(row.height, a.height);
      row.top = Math.max(row.top, Math.abs(a.top - b.top));
      let off = 0, count = 0;
      a.rows.forEach((r, y) => { const s = b.rows[y]; if (r && s) { off += Math.abs(r[0] - s[0]) + Math.abs(r[1] - s[1]); count += 2; } });
      row.outline = Math.max(row.outline, off / count);
    }
    if (stills) { facing(0, -1); pictures.push(...both().map(raw => [raw, n])); }
    for (const side of [1, -1]) {
      const mean = [0, 0, 0, 0];
      for (let k = 0; k < sides; k += sides / lit) {
        facing(k, side);
        const [a, b] = [[whole], coarse].map(drawn => of(drawn, () => sharp(scene, camera, n, fine)));
        const [full, drawn] = both().map(raw => read(raw, n));
        [a.light, b.light, luminance(drawn.colour), luminance(full.colour)].forEach((l, i) => { mean[i] += l; });
        row.cover += drawn.area / a.area / lit / 2;
        row.least = Math.min(row.least, drawn.area / a.area);
      }
      row.light.push(mean[1] / mean[0]);
      row.pixels.push(mean[2] / mean[0], mean[3] / mean[0]);
    }
    target.dispose();
    report.push(row);
  }
  whole.dispose(); made.dispose(); sun.shadow.map?.dispose();
  return { presetId, age: family.age, bare, stepsMs, coreMs, adapter: renderer.getContext().getParameter(renderer.getContext().RENDERER), report, still: stills ? sheet(pictures) : null };
}
const luminance = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;

/** The pictures side by side over a pale sky, four to a row. */
function sheet(pictures) {
  const canvas = document.createElement("canvas"), widest = Math.max(...pictures.map(([, n]) => n));
  const tops = []; let height = 0;
  for (let i = 0; i < pictures.length; i += 4) { tops.push(height); height += pictures[i][1]; }
  canvas.width = 4 * widest; canvas.height = height;
  const on = canvas.getContext("2d");
  on.fillStyle = "#b9c8d6"; on.fillRect(0, 0, canvas.width, height);
  pictures.forEach(([raw, n], i) => {
    const image = on.createImageData(n, n), sky = [0.485, 0.578, 0.672];
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      const from = 4 * ((n - 1 - y) * n + x), to = 4 * (y * n + x), a = DataUtils.fromHalfFloat(raw[from + 3]);
      for (let c = 0; c < 3; c++) image.data[to + c] = 255 * Math.min(1, DataUtils.fromHalfFloat(raw[from + c]) + sky[c] * (1 - a)) ** (1 / 2.2);
      image.data[to + 3] = 255;
    }
    on.putImageData(image, (i % 4) * widest, tops[Math.floor(i / 4)]);
  });
  return canvas.toDataURL("image/png");
}
