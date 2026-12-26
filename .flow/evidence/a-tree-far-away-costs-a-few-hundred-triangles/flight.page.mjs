/* The page half of flight.mjs: 3,000 spruces of six models, instanced as the
 * README shows, with today's ladder ("old") and with the added steps ("new"). */
import {
  Color, DataUtils, DirectionalLight, HalfFloatType, HemisphereLight, InstancedMesh, MathUtils, Matrix4, Mesh, MeshStandardMaterial, PCFShadowMap, PerspectiveCamera,
  PlaneGeometry, Quaternion, Scene, Vector3, WebGLRenderer, WebGLRenderTarget,
} from "three";
import { TreeEngine, presetById } from "telperion";
import { buildThreeSteps } from "telperion/three";

const WIDTH = 1920, HEIGHT = 1080, SITE = 700, GROUP = 6, PITCH = 30, SKY = [0.62, 0.72, 0.84];
const MODELS = [[5, 0], [12, 1], [20, 2], [30, 3], [45, 4], [60, 5]], EACH = 500;
let renderer, scene, sun, camera, target, ground, models, trees;

export async function open() {
  renderer = new WebGLRenderer({ antialias: false, powerPreference: "high-performance" });
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  target = new WebGLRenderTarget(WIDTH, HEIGHT, { samples: 4, type: HalfFloatType });
  scene = new Scene();
  sun = new DirectionalLight(0xfff2dd, 3);
  sun.castShadow = true;
  sun.shadow.mapSize.set(4096, 4096);
  sun.shadow.bias = -5e-4;
  sun.shadow.camera.layers.enable(1);
  camera = new PerspectiveCamera(45, WIDTH / HEIGHT, 1, 3000);
  ground = new Mesh(new PlaneGeometry(6000, 6000).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x4d5a33, roughness: 1 }));
  ground.receiveShadow = true;
  scene.add(ground, sun, sun.target, new HemisphereLight(0xcfe0ff, 0x4a4433, 1.6));
  const engine = await TreeEngine.create();
  models = MODELS.map(([age, seed]) => {
    const family = structuredClone(presetById("norway-spruce"));
    family.age = age;
    family.skeleton.seed += seed;
    const output = engine.build(family, { foliage: true, steps: true });
    engine.release();
    const { steps, foliage, wood } = buildThreeSteps(output, family), first = output.steps.levels.findIndex(l => !l.far);
    const meshes = layer => steps.map(step => [[step.foliage, foliage], [step.wood, wood]].map(([geometry, material]) => {
      const mesh = new InstancedMesh(geometry, material, EACH);
      mesh.frustumCulled = false;
      mesh.castShadow = layer > 0;
      mesh.receiveShadow = layer === 0;
      mesh.layers.set(layer);
      scene.add(mesh);
      return mesh;
    }));
    return { age, steps, first, drawn: meshes(0), cast: meshes(1) };
  });
  engine.dispose();
  let seed = 7;
  const random = () => (seed = seed * 48271 % 2147483647) / 2147483647, up = new Vector3(0, 1, 0);
  trees = models.flatMap((_, model) => Array.from({ length: EACH }, () => {
    const at = new Vector3((random() - 0.5) * SITE, 0, (random() - 0.5) * SITE), turn = new Quaternion().setFromAxisAngle(up, 2 * Math.PI * random());
    return { model, at, matrix: new Matrix4().compose(at, turn, new Vector3(1, 1, 1)) };
  }));
  // Every change of step: the model, the coarser of the two, and how far off it happens.
  const pixels = HEIGHT / (2 * Math.tan(MathUtils.degToRad(camera.fov / 2)));
  return models.flatMap(({ age, steps, first }, model) => steps.slice(1).map((s, k) => ({
    model, age, k, first, errors: [steps[k].error, s.error], away: steps[k].error * pixels / GROUP,
    triangles: [steps[k], s].map(({ foliage, wood }) => (foliage.index.count + wood.index.count) / 3),
  })));
}

/** Looks at the map's middle from `away` metres, `slid` pixels aside, with the
 * sun `behind` or against. `rule(tree, k, distance)` may say another step than
 * the README's `k`, or -1 for none. */
function place(away, behind, ladder, { slid = 0, rule = (_, k) => k } = {}) {
  const pixels = HEIGHT / (2 * Math.tan(MathUtils.degToRad(camera.fov / 2))), aside = slid * away / pixels;
  camera.position.set(aside, away * Math.sin(MathUtils.degToRad(PITCH)), away * Math.cos(MathUtils.degToRad(PITCH)));
  camera.lookAt(aside, 0, 0);
  camera.updateMatrixWorld();
  const reach = 0.75 * SITE;
  sun.position.set(0.35, 0.85, behind ? 1 : -1).setLength(2 * reach);
  Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 4 * reach });
  sun.shadow.camera.updateProjectionMatrix();
  const all = models.flatMap(m => [...m.drawn, ...m.cast].flat());
  for (const mesh of all) mesh.count = 0;
  for (const tree of trees) {
    const { steps, first, drawn, cast } = models[tree.model], distance = camera.position.distanceTo(tree.at);
    const found = steps.findIndex(step => step.error * pixels / distance <= GROUP), own = found < 0 ? steps.length - 1 : found;
    const k = rule(tree, ladder === "old" ? Math.max(first, own) : own, distance);
    if (k < 0) continue;
    for (const mesh of drawn[k]) mesh.setMatrixAt(mesh.count++, tree.matrix);
    // The same shadow whatever is drawn: the added steps are what is judged.
    for (const mesh of cast[Math.max(first, own)]) mesh.setMatrixAt(mesh.count++, tree.matrix);
  }
  for (const mesh of all) { mesh.instanceMatrix.needsUpdate = true; mesh.visible = mesh.count > 0; }
}

// A spruce against the sun is some two of 255 in linear light: bytes round it away.
const FLOATS = Float32Array.from({ length: 65536 }, (_, i) => DataUtils.fromHalfFloat(i));
const srgb = v => v <= 0.0031308 ? 3294.6 * v : 255 * Math.min(1, 1.055 * v ** (1 / 2.4) - 0.055), SHOWN = FLOATS.map(v => Number.isFinite(v) ? srgb(Math.max(0, v)) : 255);

/** Linear light in half floats, upside down, of the scene or of its trees alone. */
function draw(alone = false) {
  ground.visible = !alone;
  scene.background = alone ? null : new Color(...SKY);
  renderer.setClearColor(0, 0);
  renderer.setRenderTarget(target);
  renderer.render(scene, camera);
  const raw = new Uint16Array(4 * WIDTH * HEIGHT);
  renderer.readRenderTargetPixels(target, 0, 0, WIDTH, HEIGHT, raw);
  renderer.setRenderTarget(null);
  return raw;
}

const light = (raw, i) => 0.2126 * FLOATS[raw[i]] + 0.7152 * FLOATS[raw[i + 1]] + 0.0722 * FLOATS[raw[i + 2]];
function sums(raw) {
  let shone = 0, covered = 0;
  for (let i = 0; i < raw.length; i += 4) { shone += light(raw, i); covered += FLOATS[raw[i + 3]]; }
  return { shone, covered };
}

/** A part of a picture as the eye sees it, `by` times as large. */
function crop(raw, [x0, y0, w, h] = [0, 0, WIDTH, HEIGHT], by = 1) {
  const canvas = new OffscreenCanvas(w, h), data = new ImageData(w, h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const from = 4 * ((HEIGHT - 1 - y - y0) * WIDTH + x + x0), to = 4 * (y * w + x);
    for (let c = 0; c < 3; c++) data.data[to + c] = SHOWN[raw[from + c]];
    data.data[to + 3] = 255;
  }
  canvas.getContext("2d").putImageData(data, 0, 0);
  if (by === 1) return canvas;
  const large = new OffscreenCanvas(w * by, h * by), context = large.getContext("2d");
  context.imageSmoothingEnabled = false;
  context.drawImage(canvas, 0, 0, w * by, h * by);
  return large;
}
async function text(canvas, type = "image/jpeg") {
  const bytes = new Uint8Array(await (await canvas.convertToBlob({ type, quality: 0.93 })).arrayBuffer());
  let out = "";
  for (let i = 0; i < bytes.length; i += 32768) out += String.fromCharCode(...bytes.subarray(i, i + 32768));
  return btoa(out);
}

/** One picture of the flight, and how bright it is. */
export async function frame(away, behind, ladder) {
  place(away, behind, ladder);
  const raw = draw();
  return { bright: sums(raw).shone / (WIDTH * HEIGHT), picture: await text(crop(raw)) };
}

/** Green over the ground's, as the eye sees it. */
const shownOver = (raw, i) => srgb(FLOATS[raw[i + 1]] + 0.1 * (1 - FLOATS[raw[i + 3]]));

/** The trees at which a change happens, before and after it: how much brighter
 * and larger they are after it, how far a pixel of theirs moves in the 0 to
 * 255 the eye sees, and both pictures. */
export async function change({ model, k, away }, behind) {
  const at = d => Math.abs(d / away - 1) < 0.15, sees = [k, k + 1].map(step => {
    place(away, behind, "new", { rule: (t, _, d) => t.model === model && at(d) ? step : -1 });
    return draw(true);
  }), [one, two] = sees.map(sums);
  let moved = 0;
  for (let i = 0; i < sees[0].length; i += 4) moved += Math.abs(shownOver(sees[0], i) - shownOver(sees[1], i));
  const [before, after] = [k, k + 1].map(step => {
    place(away, behind, "new", { rule: (t, own, d) => t.model === model && at(d) ? step : own });
    return crop(draw(), [WIDTH / 2 - 160, HEIGHT / 2 - 90, 320, 180], 3);
  });
  const sheet = new OffscreenCanvas(2 * 960 + 8, 540), context = sheet.getContext("2d");
  context.drawImage(before, 0, 0);
  context.drawImage(after, 968, 0);
  return { bright: two.shone / one.shone, covered: two.covered / one.covered, moved: moved / one.covered, picture: await text(sheet) };
}

/** How much a pixel changes from one picture to the next while the camera
 * slides a quarter of a pixel a picture: the mean over the map, and the
 * brightest hundredth. In the 0 to 255 the eye sees. */
export function sparkle(away, behind, ladder, pictures = 12) {
  let last;
  const counted = new Float64Array(256);
  for (let i = 0; i < pictures; i++) {
    place(away, behind, ladder, { slid: i / 4 });
    const raw = draw();
    if (last) for (let y = 270; y < 810; y++) for (let x = 480; x < 1440; x++) {
      const p = 4 * (y * WIDTH + x);
      counted[Math.min(255, Math.round(Math.abs(SHOWN[raw[p + 1]] - SHOWN[last[p + 1]])))]++;
    }
    last = raw;
  }
  const all = counted.reduce((a, b) => a + b);
  let sum = 0, seen = 0, high = 0;
  counted.forEach((n, v) => { sum += n * v; });
  for (let v = 255; v >= 0 && seen < all / 100; v--) { seen += counted[v]; high = v; }
  return { mean: sum / all, high };
}
