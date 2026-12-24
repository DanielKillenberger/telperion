import {
  AmbientLight, DataTexture, DirectionalLight, EquirectangularReflectionMapping, FloatType, HemisphereLight, Mesh, MeshStandardMaterial, PerspectiveCamera, PlaneGeometry, REVISION, Scene, WebGLRenderer,
} from 'three';
import * as tsl from 'three/tsl';
import { WebGPURenderer } from 'three/webgpu';
import { TreeEngine, presetById } from 'telperion';
import { buildThreeTree } from '../../packages/three/three.ts';

/* The page half of three-versions.mjs: one young oak under the sun, once
 * beside a sky and a level light and once beside an environment alone, and a
 * young cherry with pores in its bark and flowers on stalks, drawn by
 * WebGLRenderer and by WebGPURenderer with this page's three. */
const SIDE = 384;

/** Blue above, brown below, and a bright patch at one side. */
function environment() {
  const [w, h] = [64, 32], texels = new Float32Array(4 * w * h);
  for (let i = 0; i < w * h; i++) {
    const up = Math.floor(i / w) >= h / 2, bright = i % w < 8 ? 3 : 1;
    texels.set([...(up ? [0.5, 0.7, 1] : [0.25, 0.2, 0.12]).map(c => c * bright), 1], 4 * i);
  }
  const map = new DataTexture(texels, w, h, undefined, FloatType);
  map.mapping = EquirectangularReflectionMapping;
  map.needsUpdate = true;
  return map;
}

function stage(tree, lit) {
  const scene = new Scene(), sun = new DirectionalLight(0xffffff, 3);
  sun.position.set(-8, 9, -6);
  sun.castShadow = true;
  sun.shadow.normalBias = 0.02;
  Object.assign(sun.shadow.camera, { left: -9, right: 9, top: 9, bottom: -9, near: 0.1, far: 40 });
  sun.shadow.mapSize.set(1024, 1024);
  const ground = new Mesh(new PlaneGeometry(40, 40).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x303030 }));
  ground.receiveShadow = true;
  scene.add(sun, ground);
  if (tree) scene.add(tree);
  tree?.traverse(mesh => { mesh.castShadow = mesh.receiveShadow = true; });
  if (lit === 'sky') scene.add(new HemisphereLight(0xbbccff, 0x445533, 2), new AmbientLight(0xffffff, 0.4));
  else scene.environment = environment();
  return scene;
}

/** What is drawn: a stage without its tree under each light, and the tree
 * with and without the crown's light. */
const OAK = 'oregon-white-oak', CHERRY = 'yoshino-cherry', PLAIN = { crownLight: false };
const PARTS = [['no tree, sky'], ['no tree, environment'], ['crown, sky', OAK], ['crown, environment', OAK],
  ['plain, sky', OAK, PLAIN], ['plain, environment', OAK, PLAIN], ['flowers, sky', CHERRY], ['flowers, environment', CHERRY]];

/** Every picture as bytes, by renderer and part. `gpu` asks for WebGPU
 * itself in place of the WebGL 2 that WebGPURenderer falls back to. */
export async function run(gpu) {
  const camera = new PerspectiveCamera(40, 1, 0.1, 100);
  camera.position.set(6.5, 3, 6.5);
  camera.lookAt(0, 2.8, 0);
  const engine = await TreeEngine.create();
  const grown = Object.fromEntries([OAK, CHERRY].map(id => {
    const family = { ...presetById(id), age: 12 };
    return [id, { family, output: engine.build(family, { surface: true, foliage: true }) }];
  }));
  const pictures = {}, errors = [];
  for (const [name, make] of [['WebGLRenderer', o => new WebGLRenderer(o)], ['WebGPURenderer', o => new WebGPURenderer({ ...o, forceWebGL: !gpu })]]) {
    const canvas = Object.assign(document.createElement('canvas'), { width: SIDE, height: SIDE });
    const renderer = make({ canvas, antialias: false });
    await renderer.init?.();
    if (gpu && name === 'WebGPURenderer' && !renderer.backend.isWebGPUBackend) return null;
    if (renderer.debug) renderer.debug.onShaderError = (gl, program, vertex, fragment) => errors.push([gl.getProgramInfoLog(program), gl.getShaderInfoLog(vertex), gl.getShaderInfoLog(fragment)].join(' '));
    renderer.shadowMap.enabled = true;
    for (const [part, id, options] of PARTS) {
      const { family, output } = grown[id] ?? {}, tree = id && buildThreeTree(output, family, name === 'WebGPURenderer' ? { ...options, tsl } : options);
      await tree?.ready;
      tree?.scale.multiplyScalar(5.6 / output.surface.bounds.max[1]);
      const scene = stage(tree, part.split(', ')[1]), shown = Object.assign(document.createElement('canvas'), { width: SIDE, height: SIDE });
      // The first frame may still be compiling its shaders or its environment.
      for (let i = 0; i < 3; i++) { renderer.render(scene, camera); await new Promise(requestAnimationFrame); }
      renderer.render(scene, camera);
      const context = shown.getContext('2d', { willReadFrequently: true });
      context.drawImage(canvas, 0, 0);
      document.body.append(shown);
      (pictures[name] ??= {})[part] = [...context.getImageData(0, 0, SIDE, SIDE).data];
    }
  }
  return { revision: REVISION, pictures, errors };
}
