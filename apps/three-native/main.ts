import {
  AgXToneMapping, BoxGeometry, Color, DirectionalLight, HemisphereLight, Mesh, MeshStandardMaterial, PerspectiveCamera, PlaneGeometry, Scene, Vector3,
} from "three";
import { WebGPURenderer } from "three/webgpu";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import type { GPUErrorEvent } from "./gpu";
import { NativeTrees } from "./trees";

const asked = new URLSearchParams(location.search), number = (name: string, or: number) => Number(asked.get(name) ?? or);
const say = (text: string) => { document.querySelector("#status")!.textContent = text; };

async function start() {
  const trees = await NativeTrees.create(asked.get("antialias") === "0" ? 1 : 4);
  const errors: string[] = [];
  const renderer = new WebGPURenderer({ antialias: asked.get("antialias") !== "0", device: trees.device });
  await renderer.init();
  trees.device.addEventListener("uncapturederror", e => { errors.push((e as GPUErrorEvent).error.message); });
  renderer.toneMapping = AgXToneMapping;
  document.body.append(renderer.domElement);

  const scene = new Scene();
  scene.background = new Color(0.62, 0.72, 0.84);
  const sun = new DirectionalLight(0xfff2dd, 9), sky = new HemisphereLight(0xcfe0ff, 0x4a4433, 2);
  sun.position.set(60, 90, 40);
  const ground = new Mesh(new PlaneGeometry(900, 900).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x4d5a33, roughness: 1 }));
  const box = new Mesh(new BoxGeometry(1.5, 1.5, 1.5), new MeshStandardMaterial({ color: 0xc8402a, roughness: 0.6 }));
  box.position.set(1.4, 3, 0);
  scene.add(ground, box, sun, sun.target, sky, trees.attach(renderer));

  const family = presetById(asked.get("preset") ?? "silver-birch");
  family.age = number("age", 25);
  say(trees.forest.addTree(wire(family), 0, 0, 0, 0));

  const camera = new PerspectiveCamera(50, 1, 0.1, 2000), controls = new OrbitControls(camera, renderer.domElement);
  camera.position.set(0, 5, 16);
  controls.target.set(0, 5, 0);
  controls.update();
  const fit = () => {
    renderer.setPixelRatio(devicePixelRatio);
    renderer.setSize(innerWidth, innerHeight);
    trees.resize(renderer.domElement.width, renderer.domElement.height);
    camera.aspect = innerWidth / innerHeight;
    camera.updateProjectionMatrix();
  };
  window.addEventListener("resize", fit);
  fit();
  const state = { frames: 0, stats: {}, move: true };
  Object.assign(globalThis, { nativeState: state });
  renderer.setAnimationLoop(now => {
    if (state.move) box.position.x = 3 * Math.sin(now / 1500);
    trees.light(sun, sky);
    state.stats = trees.draw(camera, now / 1000);
    renderer.render(scene, camera);
    state.frames++;
  });
  return { trees, renderer, scene, camera, controls, box, sun, sky, state, errors, Vector3 };
}

const page = start();
page.catch(error => { console.error(error); say(String(error)); });
/** For a script that measures the page. */
Object.assign(globalThis, { nativePage: page });
