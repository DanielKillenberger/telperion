import { AgXToneMapping, PerspectiveCamera, Vector3 } from "three";
import { WebGPURenderer } from "three/webgpu";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import type { GPUErrorEvent } from "./gpu";
import { Grove, seedling, wood } from "./grove";
import { stage } from "./stage";
import { NativeTrees } from "./trees";

const asked = new URLSearchParams(location.search), number = (name: string, or: number) => Number(asked.get(name) ?? or);
const say = (text: string) => { document.querySelector("#status")!.textContent = text; };

/** Two views a game has: over the wood, and a player's between the trunks. */
const VIEWS = { high: [[0, 95, 150], [0, 0, 0]], ground: [[1, 1.7, 13], [-4, 4, -40]] } as const;

async function start() {
  const antialias = asked.get("antialias") !== "0", count = number("trees", 1000);
  const trees = await NativeTrees.create(antialias ? 4 : 1);
  const errors: string[] = [];
  const renderer = new WebGPURenderer({
    antialias, device: trees.device, reversedDepthBuffer: asked.get("depth") === "reversed", logarithmicDepthBuffer: asked.get("depth") === "log",
  });
  await renderer.init();
  trees.device.addEventListener("uncapturederror", e => { errors.push((e as GPUErrorEvent).error.message); });
  renderer.toneMapping = AgXToneMapping;
  document.body.append(renderer.domElement);

  const reach = Math.max(12, 2.8 * Math.sqrt(count)), { scene, sun, sky, boxes, move } = stage(number("boxes", 24), reach);
  scene.add(trees.attach(renderer));
  const camera = new PerspectiveCamera(50, 1, 0.1, 2000), controls = new OrbitControls(camera, renderer.domElement);
  const look = (view: keyof typeof VIEWS) => {
    camera.position.fromArray(VIEWS[view][0]);
    controls.target.fromArray(VIEWS[view][1]);
    controls.update();
  };
  look(asked.get("view") === "ground" ? "ground" : "high");

  const fit = () => {
    renderer.setPixelRatio(devicePixelRatio);
    renderer.setSize(innerWidth, innerHeight);
    trees.resize(renderer.domElement.width, renderer.domElement.height);
    camera.aspect = innerWidth / innerHeight;
    camera.updateProjectionMatrix();
  };
  window.addEventListener("resize", fit);
  fit();

  trees.wind = { strength: number("wind", 0.5), direction: 45, gust: 0.35 };
  trees.light(sun, sky);
  if (asked.get("shadows") !== "0") trees.shareSun(renderer, scene, camera, sun, [-reach, 0, -reach, reach, 9, reach]);

  const grove = new Grove(trees.forest), started = performance.now();
  const state = { frames: 0, stats: {}, move: true, grownMs: 0 };
  const grown = grove.plantAll(wood(count, number("clearing", 16))).then(() => { state.grownMs = performance.now() - started; });
  grown.catch(error => { errors.push(String(error)); });

  /** One whole picture: the game's casters, the trees, then the game. */
  const picture = (now: number) => {
    if (!trees.forest.ready()) return;
    if (state.move) move(now / 1000);
    trees.light(sun, sky);
    grove.tend(false);
    state.stats = trees.draw(scene, camera, now / 1000);
    renderer.render(scene, camera);
    state.frames++;
  };
  renderer.setAnimationLoop(picture);
  setInterval(() => { say(`${grove.size} of ${count} trees, each from its own seed`); }, 250);
  Object.assign(globalThis, { nativeState: state });
  return { trees, renderer, scene, camera, controls, boxes, sun, sky, state, errors, grove, grown, seedling, look, picture, Vector3 };
}

const page = start();
page.catch(error => { console.error(error); say(String(error)); });
/** For a script that measures the page. */
Object.assign(globalThis, { nativePage: page });
