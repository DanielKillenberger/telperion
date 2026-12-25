/* The forest of the package's README: 4,000 whole trees grown from six models
 * and 450 seedlings, drawn by `telperion/forest`. `?api=webgpu` draws it with
 * WebGPURenderer, `?view=ground` starts at a walker's eye, `?shadows=0` leaves
 * the shadows out, `?trees=0.1` plants a tenth, `?finest=` sets the finest step, `?quality=low` a quality, `?group=`
 * and `?leaf=` one limit each in its place.
 * `?preset=silver-birch` plants 4,000 trees of that one kind.
 * `?rows=1440` chooses detail for a picture that high whatever its size.
 * Hold W or S, or drag and scroll, to move. */
import {
  Color, DirectionalLight, HemisphereLight, MathUtils, Matrix4, Mesh, MeshStandardMaterial, PCFShadowMap, PerspectiveCamera, PlaneGeometry,
  Quaternion, Scene, Vector3, WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { TreeEngine, presetById } from "telperion";
import { ThreeForest, type ForestModel, type ForestQuality } from "telperion/forest";

const asked = new URLSearchParams(location.search), number = (name: string, or: number) => Number(asked.get(name) ?? or);
const limit = (name: string) => asked.has(name) ? Number(asked.get(name)) : undefined;
/** Preset, age, seed after the preset's own, and how many stand in the forest. */
const MIX: [string, number, number, number][] = asked.has("preset") ? [
  [asked.get("preset")!, 40, 0, 1100], [asked.get("preset")!, 25, 1, 1500], [asked.get("preset")!, 9, 2, 1400],
] : [
  ["norway-spruce", 40, 0, 700], ["norway-spruce", 25, 1, 900], ["norway-spruce", 9, 2, 800],
  ["scots-pine", 40, 0, 400], ["scots-pine", 25, 1, 600], ["scots-pine", 9, 2, 600], ["norway-spruce", 4, 3, 450],
];
/** Metres a side of the ground the trees stand on. */
const SITE = 330, SHADOW_LAYER = 1;
const say = (text: string) => { document.querySelector("#status")!.textContent = text; };

async function grown(): Promise<{ models: ForestModel[]; took: { preset: string; age: number; growMs: number; stepsMs: number }[] }> {
  const engine = await TreeEngine.create(), took = [], models = [];
  for (const [preset, age, seed] of MIX) {
    say(`Growing ${preset}, ${age} years`);
    await new Promise(requestAnimationFrame);
    const family = structuredClone(presetById(preset));
    family.age = age;
    family.skeleton.seed += seed;
    const output = engine.build(family, { surface: true, foliage: true, steps: { finest: number("finest", 0.07) } });
    took.push({ preset, age, growMs: output.diagnostics.timings.coreMs, stepsMs: output.diagnostics.timings.stepsMs });
    models.push({ output, family });
  }
  engine.dispose();
  return { models, took };
}

function planted(forest: ThreeForest): void {
  let seed = 7;
  const random = () => (seed = seed * 48271 % 2147483647) / 2147483647;
  const at = new Vector3(), turn = new Quaternion(), up = new Vector3(0, 1, 0), size = new Vector3();
  MIX.forEach(([, , , count], model) => {
    for (let i = 0; i < count * number("trees", 1); i++) {
      const scale = 0.85 + 0.3 * random();
      turn.setFromAxisAngle(up, 2 * Math.PI * random());
      do at.set((random() - 0.5) * SITE, 0, (random() - 0.5) * SITE); while (at.length() < 3.5);
      forest.plant(model, new Matrix4().compose(at, turn, size.setScalar(scale)));
    }
  });
}

async function start() {
  const antialias = asked.get("antialias") !== "0", crownLight = asked.get("light") !== "0";
  const webgpu = asked.get("api") === "webgpu", shadows = asked.get("shadows") !== "0";
  const tsl = webgpu ? await import("three/tsl") : undefined;
  const renderer = webgpu ? new (await import("three/webgpu")).WebGPURenderer({ antialias }) : new WebGLRenderer({ antialias });
  if ("init" in renderer) await renderer.init();
  renderer.shadowMap.enabled = shadows;
  renderer.shadowMap.type = PCFShadowMap;
  document.body.append(renderer.domElement);

  const { models, took } = await grown();
  say("Preparing the forest");
  const before = performance.now();
  const forest = new ThreeForest(models, { tsl, crownLight, quality: (asked.get("quality") ?? undefined) as ForestQuality | undefined, group: limit("group"), leaf: limit("leaf"), shadowLayer: shadows ? SHADOW_LAYER : undefined });
  planted(forest);
  const prepareMs = performance.now() - before;

  const scene = new Scene(), sky = new Color(0.62, 0.72, 0.84), sun = new DirectionalLight(0xfff2dd, 3);
  scene.background = sky;
  sun.castShadow = shadows;
  sun.shadow.mapSize.set(4096, 4096);
  sun.shadow.bias = -5e-4;
  sun.shadow.camera.layers.enable(SHADOW_LAYER);
  const ground = new Mesh(new PlaneGeometry(900, 900).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x4d5a33, roughness: 1 }));
  ground.receiveShadow = true;
  scene.add(forest, ground, sun, sun.target, new HemisphereLight(0xcfe0ff, 0x4a4433, 1.6));

  const camera = new PerspectiveCamera(50, 1, 0.1, 2000), controls = new OrbitControls(camera, renderer.domElement), look = new Vector3();
  const [from, to] = asked.get("view") === "ground" ? [[0, 1.7, 0], [30, 5, -60]] : [[0, 60, 175], [0, 0, 60]];
  camera.position.fromArray(from);
  controls.target.fromArray(to);
  controls.update();
  const fit = () => {
    renderer.setPixelRatio(devicePixelRatio);
    renderer.setSize(innerWidth, innerHeight);
    camera.aspect = innerWidth / innerHeight;
    camera.updateProjectionMatrix();
  };
  window.addEventListener("resize", fit);
  fit();
  let walk = 0;
  window.addEventListener("keydown", e => { walk = e.key === "w" ? 1 : e.key === "s" ? -1 : walk; });
  window.addEventListener("keyup", () => { walk = 0; });

  /** One frame: the sun's shadows follow the view, the forest chooses its detail. */
  const frame = (seconds: number) => {
    camera.getWorldDirection(look);
    if (walk) {
      const step = look.clone().setY(0).normalize().multiplyScalar(MathUtils.clamp(seconds, 0, 0.1) * walk * 4);
      camera.position.add(step);
      controls.target.add(step);
    }
    // The map holds 70 m each way from the ground, and all in view from high up: no edge of it shows.
    const reach = number("reach", 70 + 3 * Math.max(0, camera.position.y - 2));
    sun.target.position.copy(camera.position).addScaledVector(look, reach - 10).setY(0);
    sun.position.set(60, 90, 40).setLength(2 * reach).add(sun.target.position);
    Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 4 * reach });
    sun.shadow.camera.updateProjectionMatrix();
    const from = performance.now();
    forest.update(camera, number("rows", renderer.domElement.height), shadows ? sun : undefined);
    const updateMs = performance.now() - from;
    renderer.render(scene, camera);
    return updateMs;
  };
  await forest.ready;
  let last = performance.now(), shown = last, frames = 0;
  renderer.setAnimationLoop(now => {
    const updateMs = frame((now - last) / 1000);
    last = now;
    frames++;
    if (now - shown < 500) return;
    say(`${(frames * 1000 / (now - shown)).toFixed(0)} pictures a second, ${(renderer.info.render.triangles / 1e6).toFixed(1)} million triangles, choosing took ${updateMs.toFixed(1)} ms`);
    shown = now;
    frames = 0;
  });
  return { forest, scene, camera, controls, renderer, frame, took, prepareMs };
}

const page = start();
page.catch(error => say(String(error)));
/** For a script that measures the page. */
Object.assign(globalThis, { forestPage: page });
