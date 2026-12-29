/* The page half of scripts/bench-game.mjs: the map, drawn with whichever build
 * of the package the page's import map names. */
import {
  Color, DirectionalLight, Frustum, HemisphereLight, InstancedMesh, MathUtils, Matrix4, Mesh, MeshStandardMaterial, PCFShadowMap, PerspectiveCamera,
  PlaneGeometry, Quaternion, Scene, Sphere, Vector3, WebGLRenderer, WebGLRenderTarget,
} from "three";
import { TreeEngine, presetById } from "telperion";
import { buildThreeSteps } from "telperion/three";

const WIDTH = 1920, HEIGHT = 1080, FRAMES = 150, WARM = 30, SITE = 780, GROUP = 6, SHADOW_LAYER = 1;
/** The spruces' age, their seed after the preset's own, and how many stand on the map. */
const MODELS = [[5, 0, 500], [12, 1, 800], [20, 2, 800], [30, 3, 788], [45, 4, 500], [60, 5, 400]];

/** Which of a tree's steps casts the shadow of one drawn at step `k`. */
const caster = (steps, k) => k;

let renderer, gl, clock, scene, sun, camera, target, models, trees;

/** Typed arrays and all, as one file: what JSON holds, then the arrays' bytes. */
function pack(value) {
  const arrays = [];
  let at = 0;
  const json = new TextEncoder().encode(JSON.stringify(value, (_, v) => {
    if (!ArrayBuffer.isView(v)) return v;
    const held = { array: v.constructor.name, at, length: v.length };
    arrays.push(v);
    at += Math.ceil(v.byteLength / 8) * 8;
    return held;
  }));
  const start = 8 + Math.ceil(json.length / 8) * 8, out = new Uint8Array(start + at);
  new Uint32Array(out.buffer, 0, 1)[0] = json.length;
  out.set(json, 8);
  at = start;
  for (const a of arrays) { out.set(new Uint8Array(a.buffer, a.byteOffset, a.byteLength), at); at += Math.ceil(a.byteLength / 8) * 8; }
  return out;
}

function unpack(buffer) {
  const length = new Uint32Array(buffer, 0, 1)[0], start = 8 + Math.ceil(length / 8) * 8;
  return JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 8, length)), (_, v) => v?.array ? new globalThis[v.array](buffer, start + v.at, v.length).slice() : v);
}

/** The steps of each model, from the disk or grown and put there. */
async function grown(build) {
  const out = [];
  let engine, grownMs = 0;
  for (const [age, seed] of MODELS) {
    const family = structuredClone(presetById("norway-spruce")), file = `/trees/${build}-${age}-${seed}.bin`;
    family.age = age;
    family.skeleton.seed += seed;
    const held = await fetch(file);
    if (held.ok) { out.push({ family, output: unpack(await held.arrayBuffer()) }); continue; }
    engine ??= await TreeEngine.create();
    const { steps, maps, diagnostics } = engine.build(family, { foliage: true, steps: true });
    engine.release();
    grownMs += diagnostics.timings.coreMs;
    const output = { steps: { levels: steps.levels, mask: steps.mask, leaf: steps.leaf }, maps: { margin: maps.margin } };
    await fetch(file, { method: "PUT", body: pack(output) });
    out.push({ family, output });
  }
  engine?.dispose();
  return { out, grownMs };
}

export async function open(build) {
  renderer = new WebGLRenderer({ antialias: false, powerPreference: "high-performance" });
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  gl = renderer.getContext();
  clock = gl.getExtension("EXT_disjoint_timer_query_webgl2");
  target = new WebGLRenderTarget(WIDTH, HEIGHT, { samples: 4 });
  scene = new Scene();
  scene.background = new Color(0.62, 0.72, 0.84);
  sun = new DirectionalLight(0xfff2dd, 3);
  sun.castShadow = true;
  sun.shadow.mapSize.set(4096, 4096);
  sun.shadow.bias = -5e-4;
  sun.shadow.camera.layers.enable(SHADOW_LAYER);
  camera = new PerspectiveCamera(45, WIDTH / HEIGHT, 1, 3000);
  const ground = new Mesh(new PlaneGeometry(4000, 4000).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x4d5a33, roughness: 1 }));
  ground.receiveShadow = true;
  scene.add(ground, sun, sun.target, new HemisphereLight(0xcfe0ff, 0x4a4433, 1.6));

  const { out, grownMs } = await grown(build);
  let bytes = 0;
  models = out.map(({ family, output }, m) => {
    const { steps, foliage, wood } = buildThreeSteps(output, family), most = MODELS[m][2];
    for (const g of steps.flatMap(s => [s.foliage, s.wood])) for (const a of new Set([...Object.values(g.attributes), g.index])) bytes += a.array.byteLength;
    // Two meshes a step for the eye, and two for the sun.
    const meshes = layer => steps.map(step => [[step.foliage, foliage], [step.wood, wood]].map(([geometry, material]) => {
      const mesh = new InstancedMesh(geometry, material, most);
      mesh.frustumCulled = false;
      mesh.castShadow = layer > 0;
      mesh.receiveShadow = layer === 0;
      mesh.layers.set(layer);
      scene.add(mesh);
      return mesh;
    }));
    steps[0].foliage.computeBoundingBox();
    return { steps, drawn: meshes(0), cast: meshes(SHADOW_LAYER), height: steps[0].foliage.boundingBox.max.y };
  });
  let seed = 7;
  const random = () => (seed = seed * 48271 % 2147483647) / 2147483647, up = new Vector3(0, 1, 0);
  trees = MODELS.flatMap(([, , count], model) => Array.from({ length: count }, () => {
    const at = new Vector3((random() - 0.5) * SITE, 0, (random() - 0.5) * SITE), turn = new Quaternion().setFromAxisAngle(up, 2 * Math.PI * random());
    const { height } = models[model];
    return { model, at, matrix: new Matrix4().compose(at, turn, new Vector3(1, 1, 1)), ball: new Sphere(at.clone().setY(height / 2), 0.7 * height) };
  }));
  const info = gl.getExtension("WEBGL_debug_renderer_info");
  return { grownMs: Math.round(grownMs), meshesMB: bytes / 1e6, timed: clock !== null, card: gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER) };
}

/** Looks at the map's middle from `away` metres, and chooses each tree's step
 * as the README does. Returns the triangles of the two passes. */
function place(away) {
  camera.position.set(0, away * Math.sin(MathUtils.degToRad(55)), away * Math.cos(MathUtils.degToRad(55)));
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld();
  const reach = Math.min(0.75 * SITE, 1.6 * away);
  sun.position.set(60, 90, 40).setLength(2 * reach);
  Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 4 * reach });
  sun.shadow.camera.updateProjectionMatrix();
  sun.updateMatrixWorld();
  sun.shadow.updateMatrices(sun);
  const pixels = HEIGHT / (2 * Math.tan(MathUtils.degToRad(camera.fov / 2)));
  const view = new Frustum().setFromProjectionMatrix(new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)), lit = sun.shadow.getFrustum();
  const all = models.flatMap(m => [...m.drawn, ...m.cast].flat());
  for (const mesh of all) mesh.count = 0;
  for (const { model, at, matrix, ball } of trees) {
    const { steps, drawn, cast } = models[model], distance = camera.position.distanceTo(at);
    const found = steps.findIndex(step => step.error * pixels / distance <= GROUP), k = found < 0 ? steps.length - 1 : found;
    if (view.intersectsSphere(ball)) for (const mesh of drawn[k]) mesh.setMatrixAt(mesh.count++, matrix);
    if (lit.intersectsSphere(ball)) for (const mesh of cast[caster(steps, k)]) mesh.setMatrixAt(mesh.count++, matrix);
  }
  for (const mesh of all) { mesh.instanceMatrix.needsUpdate = true; mesh.visible = mesh.count > 0; }
  const sum = of => models.flatMap(m => m[of].flat()).reduce((n, mesh) => n + mesh.count * mesh.geometry.index.count / 3, 0);
  return { colour: sum("drawn"), shadow: sum("cast") };
}

function draw() {
  renderer.setRenderTarget(target);
  renderer.render(scene, camera);
  renderer.setRenderTarget(null);
}

/** The triangles and a picture of one view. */
export async function look(away) {
  const triangles = place(away), raw = new Uint8Array(4 * WIDTH * HEIGHT);
  draw();
  renderer.readRenderTargetPixels(target, 0, 0, WIDTH, HEIGHT, raw);
  const canvas = new OffscreenCanvas(WIDTH, HEIGHT), data = new ImageData(WIDTH, HEIGHT), srgb = v => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
  for (let y = 0; y < HEIGHT; y++) for (let x = 0; x < WIDTH; x++) for (let c = 0; c < 4; c++) {
    const v = raw[4 * ((HEIGHT - 1 - y) * WIDTH + x) + c];
    data.data[4 * (y * WIDTH + x) + c] = c === 3 ? 255 : srgb(v / 255);
  }
  canvas.getContext("2d").putImageData(data, 0, 0);
  const bytes = new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
  let text = "";
  for (const b of bytes) text += String.fromCharCode(b);
  return { triangles, picture: btoa(text) };
}

/** The card's milliseconds for each pass of `FRAMES` pictures of one view, or
 * null where it told too few. */
export async function time(away) {
  place(away);
  const out = { colour: [], shadow: [] }, open = [], map = renderer.shadowMap, own = map.render;
  const from = pass => { const query = gl.createQuery(); gl.beginQuery(clock.TIME_ELAPSED_EXT, query); open.push({ pass, query }); };
  // The renderer draws the sun's shadows first, then what the eye sees.
  map.render = (...args) => { from("shadow"); own.apply(map, args); gl.endQuery(clock.TIME_ELAPSED_EXT); from("colour"); };
  const read = () => {
    // A card that changed its clock meanwhile has no time to tell.
    if (gl.getParameter(clock.GPU_DISJOINT_EXT)) for (const { query } of open.splice(0)) gl.deleteQuery(query);
    while (open.length && gl.getQueryParameter(open[0].query, gl.QUERY_RESULT_AVAILABLE)) {
      const { pass, query } = open.shift();
      out[pass].push(gl.getQueryParameter(query, gl.QUERY_RESULT) / 1e6);
      gl.deleteQuery(query);
    }
  };
  for (let i = 0; i < 4 * FRAMES && out.colour.length < FRAMES + WARM; i++) {
    draw();
    gl.endQuery(clock.TIME_ELAPSED_EXT);
    gl.flush();
    // Two more pictures always wait their turn: a card that idles within one
    // counts that as its time.
    do { await new Promise(done => setTimeout(done)); read(); } while (open.length > 4);
  }
  map.render = own;
  for (const { query } of open) gl.deleteQuery(query);
  for (const pass of Object.keys(out)) out[pass] = out[pass].slice(WARM);
  return out.colour.length < FRAMES / 2 ? null : out;
}
