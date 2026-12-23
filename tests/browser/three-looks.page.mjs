import {
  AgXToneMapping, CircleGeometry, CustomToneMapping, DataTexture, DirectionalLight, EquirectangularReflectionMapping, FloatType, InstancedMesh, LinearFilter,
  Matrix4, Mesh, MeshStandardMaterial, PCFShadowMap, PerspectiveCamera, RGBAFormat, Scene, ShaderChunk, Vector3, WebGLRenderer,
} from 'three';
import { TreeEngine, presetById } from 'telperion';
import { buildThreeTree } from '../../packages/three/three.ts';

/* The page half of three-looks.mjs: a tree from the public package in a plain
 * three.js scene under the Studio's own default day (`scene/row.rs`): its sun,
 * its sky's radiance (`common.wgsl`, sky_radiance) as the environment, its
 * ground, its exposure under AgX. The tree alone differs from the Studio's. */
const SUN = [3.064, 2.854, 2.374], ZENITH = [0.11, 0.22, 0.56], HORIZON = [0.6, 0.7, 0.84], GROUND = [0.111, 0.1275, 0.0675];
const GLOW = 0.6, EXPOSURE = 0.86;
const towards = (azimuth, elevation) => {
  const a = azimuth * Math.PI / 180, e = elevation * Math.PI / 180;
  return new Vector3(Math.cos(e) * Math.sin(a), Math.sin(e), Math.cos(e) * Math.cos(a));
};
const sunward = towards(135, 30);

function sky(direction) {
  const y = Math.min(1, Math.max(0, direction.y)), air = 1 / (y + 0.025 * Math.exp(-11 * y));
  const depth = 1 - Math.exp(-0.1 * (air - 1)), cosine = direction.dot(sunward);
  const phase = 1 + 0.5 * ((1 + cosine * cosine) / (1 + sunward.y * sunward.y) - 1);
  const d = 1 + 0.76 * 0.76 - 1.52 * cosine, glow = GLOW * 0.045 * (1 - 0.76 * 0.76) / (4 * Math.PI * d * Math.sqrt(d));
  return SUN.map((s, c) => (ZENITH[c] + (HORIZON[c] - ZENITH[c]) * depth) * phase + s * glow);
}

/** What the Studio scales its sky's light by, so that level ground takes the
 * mean of the zenith and the horizon (`sky_ibl.wgsl`, gather). */
function balance() {
  const sum = [0, 0, 0], at = new Vector3(), steps = 64;
  for (let j = 0; j < steps; j++) for (let i = 0; i < steps; i++) {
    const up = Math.sqrt((j + 0.5) / steps), flat = Math.sqrt(1 - up * up), turn = 2 * Math.PI * (i + 0.5) / steps;
    sky(at.set(flat * Math.cos(turn), up, flat * Math.sin(turn))).forEach((v, c) => { sum[c] += v / steps ** 2; });
  }
  return sum.map((v, c) => 0.5 * (ZENITH[c] + HORIZON[c]) / v);
}

/** The sky as an equirectangular picture, over the ground it lights. */
function around(width, lit) {
  const height = width / 2, texels = new Float32Array(4 * width * height), scale = lit ? balance() : [1, 1, 1], at = new Vector3();
  for (let j = 0; j < height; j++) for (let i = 0; i < width; i++) {
    const polar = ((j + 0.5) / height - 0.5) * Math.PI, turn = ((i + 0.5) / width - 0.5) * 2 * Math.PI;
    at.set(Math.cos(polar) * Math.cos(turn), Math.sin(polar), Math.cos(polar) * Math.sin(turn));
    const below = lit && at.y < 0;
    const rgb = below ? GROUND.map((g, c) => g * (SUN[c] * sunward.y + 0.5 * (ZENITH[c] + HORIZON[c]))) : sky(at).map((v, c) => v * scale[c]);
    texels.set([...rgb, 1], 4 * (j * width + i));
  }
  const made = new DataTexture(texels, width, height, RGBAFormat, FloatType, EquirectangularReflectionMapping);
  made.minFilter = made.magFilter = LinearFilter;
  made.needsUpdate = true;
  return made;
}

let engine, renderer, scene, tree, held, tsl;
async function stage(gpu, tone, size) {
  renderer = gpu ? new (await import('three/webgpu')).WebGPURenderer({ antialias: true }) : new WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  if (gpu) { await renderer.init(); tsl = await import('three/tsl'); }
  renderer.setSize(...size);
  Object.assign(renderer, { toneMapping: tone ? CustomToneMapping : AgXToneMapping, toneMappingExposure: EXPOSURE });
  if (tone) ShaderChunk.tonemapping_pars_fragment = ShaderChunk.tonemapping_pars_fragment.replace('vec3 CustomToneMapping( vec3 color ) { return color; }', tone);
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  document.body.append(renderer.domElement);
  engine = await TreeEngine.create();
  scene = new Scene();
  scene.background = around(2048, false);
  scene.environment = around(256, true);
  const ground = new Mesh(new CircleGeometry(400, 96).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0xffffff, roughness: 0.95 }));
  ground.material.color.setRGB(...GROUND);
  ground.receiveShadow = true;
  scene.add(ground);
}

/** Draws the wood as an instance turned, scaled and moved, inside a group that undoes it. */
function instance(tree) {
  const at = new Matrix4().makeRotationY(0.6).scale(new Vector3(1.5, 1.5, 1.5)).setPosition(3, 1, -2);
  for (const mesh of tree.children.filter(part => part.name.startsWith('wood '))) {
    const placed = new InstancedMesh(mesh.geometry, mesh.material, 1);
    placed.setMatrixAt(0, at);
    placed.applyMatrix4(at.clone().invert());
    placed.frustumCulled = false;
    tree.remove(mesh);
    tree.add(placed);
  }
}

function plant(id, options) {
  const family = structuredClone(presetById(id));
  family.skeleton.seed = 42;
  Object.assign(family.material, options?.material);
  const output = engine.build(family, { surface: true, foliage: true, ...options?.outputs });
  if (tree) { scene.remove(tree, tree.light, tree.light.target); tree.dispose(); }
  tree = buildThreeTree(output, family, { tsl, ...options?.look });
  if (options?.look?.instanced) instance(tree);
  tree.traverse(part => { part.castShadow = part.receiveShadow = true; });
  const { min, max } = output.surface.bounds, reach = Math.hypot(max[0] - min[0], max[1] - min[1], max[2] - min[2]) * 0.62;
  const middle = new Vector3(...min).add(new Vector3(...max)).multiplyScalar(0.5);
  // The Studio's sun is a radiance per unit albedo; three.js divides by pi.
  const light = new DirectionalLight(0xffffff, Math.PI);
  light.color.setRGB(...SUN);
  light.position.copy(middle).addScaledVector(sunward, 2 * reach);
  light.target.position.copy(middle);
  light.castShadow = true;
  light.shadow.mapSize.set(4096, 4096);
  light.shadow.normalBias = 0.01;
  light.shadow.bias = -0.0004;
  Object.assign(light.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 0.1, far: 4 * reach });
  tree.light = light;
  scene.add(tree, light, light.target);
  held = id;
}

export async function draw({ gpu, id, camera: pose, frames, options, tone, size = [1200, 1200] }) {
  if (!renderer) await stage(gpu, tone, size);
  if (held !== id) plant(id, options);
  if (!options?.early) await tree.ready;
  const camera = new PerspectiveCamera(pose.fov, size[0] / size[1], 0.05, 1200);
  camera.position.set(...pose.position);
  camera.lookAt(...pose.target);
  const once = async () => { await (gpu ? renderer.renderAsync(scene, camera) : renderer.render(scene, camera)); };
  const settle = async () => {
    if (gpu) return renderer.backend.device.queue.onSubmittedWorkDone();
    const gl = renderer.getContext();
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
  };
  await once(); await once(); await settle();
  await tree.ready;
  if (options?.early) { await new Promise(done => setTimeout(done, 400)); await once(); }
  // A cold graphics process can drop its first context: draw again once three.js has it back.
  while (!gpu && renderer.getContext().isContextLost()) {
    await new Promise(done => renderer.domElement.addEventListener('webglcontextrestored', () => setTimeout(done), { once: true }));
    await once(); await once(); await settle();
  }
  let ms = null, cpu = null;
  if (frames) {
    renderer.shadowMap.autoUpdate = false;
    const times = [], asked = [];
    for (let i = 0; i < frames; i++) { const from = performance.now(); await once(); asked.push(performance.now() - from); await settle(); times.push(performance.now() - from); }
    renderer.shadowMap.autoUpdate = true;
    [ms, cpu] = [times, asked].map(taken => taken.sort((a, b) => a - b)[frames >> 1]);
  }
  const picture = await new Promise(done => {
    if (gpu) { renderer.renderAsync(scene, camera).then(() => renderer.domElement.toBlob(done)); } else renderer.domElement.toBlob(done);
  });
  const bytes = new Uint8Array(await picture.arrayBuffer());
  let text = '';
  for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
  if (!gpu && !renderer.info.render.calls) throw new Error('nothing was drawn');
  return { ms, cpu, png: btoa(text), info: { ...renderer.info.render } };
}
