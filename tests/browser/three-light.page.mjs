import {
  AmbientLight, BufferAttribute, BufferGeometry, Color, DataTexture, DataUtils, DirectionalLight, Fog, HalfFloatType, HemisphereLight, InstancedMesh, LightProbe,
  Matrix3, Matrix4, Mesh, MeshStandardMaterial, PerspectiveCamera, PlaneGeometry, REVISION, Scene, ShaderMaterial, SpotLight, Vector3, WebGLRenderer, WebGLRenderTarget,
} from 'three';
import { OREGON_WHITE_OAK, TreeEngine } from 'telperion';
import { buildThreeTree } from '../../packages/three/three.ts';
import { hueShift } from '../../packages/three/colour.ts';
import { LIGHT_GLSL } from '../../packages/three/light.generated.ts';

/* The page half of three-light.mjs: one young oak under a scene's own sun,
 * sky, fog and shadows, drawn as it is built, with the crown's light off,
 * and merged into one mesh on the material it is built with for that. Again without shadows, under a
 * lamp with a picture. Then its mean colour near and
 * far, whole and with a quarter of its leaves at twice their size, the
 * colours of leaves and petals whose placement was varied, and the light a
 * white petal returns in the shade. */
const SIDE = 384, ROUGHNESS = 0.8;
const family = { ...structuredClone(OREGON_WHITE_OAK), age: 12 };

/** Every part of `tree` in one mesh: each vertex placed, its colours
 * multiplied into one and its placement's shade copied to it, on the one
 * material a tree built with `merged` has. */
export function merged(tree) {
  const parts = { position: [], normal: [], color: [], uv: [], aShade: [], aAlong: [], aBark: [] };
  const point = new Vector3(), tint = new Color(), own = new Color(), at = new Matrix4(), turn = new Matrix3();
  for (const mesh of tree.children) {
    const { position, normal, color, uv, aShade, aAlong, aBark } = mesh.geometry.attributes, index = mesh.geometry.index;
    for (let i = 0; i < (mesh instanceof InstancedMesh ? mesh.count : 1); i++) {
      if (mesh instanceof InstancedMesh) { mesh.getMatrixAt(i, at); mesh.getColorAt(i, tint); } else { at.identity(); tint.set(1, 1, 1); }
      turn.getNormalMatrix(at);
      for (let k = 0; k < index.count; k++) {
        const v = index.getX(k), s = mesh instanceof InstancedMesh ? i : v;
        parts.position.push(...point.fromBufferAttribute(position, v).applyMatrix4(at));
        parts.normal.push(...point.fromBufferAttribute(normal, v).applyMatrix3(turn).normalize());
        parts.color.push(...own.fromBufferAttribute(color, v).multiply(tint));
        parts.uv.push(uv.getX(v), uv.getY(v));
        parts.aShade.push(...[0, 1, 2, 3].map(k => 255 * aShade.getComponent(s, k)));
        parts.aAlong.push(aAlong?.getX(v) ?? 0, aAlong?.getY(v) ?? 0, aAlong?.itemSize > 2 ? aAlong.getZ(v) : 0);
        parts.aBark.push(...[0, 1, 2, 3].map(k => aBark ? aBark.array[4 * v + k] : 0));
      }
    }
  }
  const geometry = new BufferGeometry();
  for (const [name, size] of [['position', 3], ['normal', 3], ['color', 3], ['uv', 2], ['aAlong', 3]]) geometry.setAttribute(name, new BufferAttribute(new Float32Array(parts[name]), size));
  geometry.setAttribute('aShade', new BufferAttribute(Uint8Array.from(parts.aShade, Math.round), 4, true));
  geometry.setAttribute('aBark', new BufferAttribute(Uint16Array.from(parts.aBark), 4, true));
  return new Mesh(geometry, tree.children[0].material);
}

/** `tree` on a dark ground, the sun behind it, under every kind of light. */
function stage(tree) {
  const scene = new Scene();
  scene.fog = new Fog(0x8899aa, 5, 60);
  const sun = new DirectionalLight(0xffffff, 3), spot = new SpotLight(0xffeecc, 20);
  sun.position.set(-8, 9, -6);
  sun.castShadow = true;
  sun.shadow.normalBias = 0.02;
  Object.assign(sun.shadow.camera, { left: -9, right: 9, top: 9, bottom: -9, near: 0.1, far: 40 });
  sun.shadow.mapSize.set(1024, 1024);
  spot.position.set(5, 6, 5);
  // From 0.188 on Three.js lights nothing with a LightProbe and warns of one:
  // there the same light, equal from every side, is an ambient one.
  const even = [0.2, 0.2, 0.25], probe = parseInt(REVISION) < 188 ? new LightProbe() : new AmbientLight(new Color(...even.map(c => 0.886227 * c)));
  probe.sh?.coefficients[0].set(...even);
  const ground = new Mesh(new PlaneGeometry(40, 40).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x303030 }));
  ground.receiveShadow = true;
  tree.traverse(mesh => { mesh.castShadow = mesh.receiveShadow = true; });
  scene.add(sun, spot, probe, new HemisphereLight(0xbbccff, 0x445533, 1), new AmbientLight(0xffffff, 0.2), ground, tree);
  return scene;
}

/** `tree` keeping one leaf in four, each at twice its size: the same leaf area. */
export function thinned(tree) {
  const at = new Matrix4(), own = new Color(), twice = new Matrix4().makeScale(2, 2, 2);
  for (const mesh of tree.children.filter(part => part instanceof InstancedMesh)) {
    const { aShade } = mesh.geometry.attributes, count = mesh.count >> 2;
    for (let i = 0; i < count; i++) {
      mesh.getMatrixAt(4 * i, at);
      mesh.setMatrixAt(i, at.multiply(twice));
      mesh.getColorAt(4 * i, own);
      mesh.setColorAt(i, own);
      aShade.array.copyWithin(4 * i, 16 * i, 16 * i + 4);
    }
    mesh.count = count;
  }
  return tree;
}

/** The mean linear colour of what covers the picture, before any tone curve. */
export function mean(renderer, scene, camera) {
  const target = new WebGLRenderTarget(SIDE, SIDE, { type: HalfFloatType, samples: 4 }), texels = new Uint16Array(4 * SIDE * SIDE), sum = [0, 0, 0, 0];
  renderer.setRenderTarget(target);
  renderer.setClearColor(0, 0);
  renderer.render(scene, camera);
  renderer.readRenderTargetPixels(target, 0, 0, SIDE, SIDE, texels);
  renderer.setRenderTarget(null);
  target.dispose();
  texels.forEach((half, i) => { sum[i % 4] += DataUtils.fromHalfFloat(half); });
  return sum.slice(0, 3).map(c => c / sum[3]);
}

/** How far the shader's leaf or petal is from the family's own rule: the face
 * the eye sees, the eye over it, then the placement's hue and brightness. */
function pigments(renderer) {
  const cases = [
    { front: [0.05, 0.09, 0.02], back: [0.1, 0.14, 0.07], hue: 0.03, bright: 0.2 },
    { front: [0.5, 0.5, 0.5], back: [0, 0, 0], bright: 0.2 },
    { front: [0.9, 0, 0], back: [0, 0, 0], hue: 0.03 },
    { front: [0, 0, 0], back: [0.2, 0.1, 0.05] },
    // A petal at its base, where the eye covers it, and at its tip.
    { front: [1, 0, 0], back: [0.01, 0.01, 0.01], eye: [0, 0, 1], hue: -0.03, along: 0 },
    { front: [0.8, 0.2, 0.2], back: [0.2, 0.8, 0.8], eye: [0.2, 0.8, 0.8], hue: 0.03, bright: -0.1, along: 1 },
  ];
  const target = new WebGLRenderTarget(1, 1, { type: HalfFloatType }), texel = new Uint16Array(4), scene = new Scene(), quad = new Mesh(new PlaneGeometry(2, 2));
  scene.add(quad);
  const vec = (...c) => `vec${c.length}(${c.map(x => x.toFixed(8))})`;
  const off = cases.flatMap(({ front, back, eye, hue = 0, bright = 0, along = 0 }) => [true, false].flatMap(seen => {
    const face = eye && along === 0 ? eye : seen ? front : back, sides = `${vec(...front)}, ${vec(...back)}`;
    quad.material = new ShaderMaterial({
      vertexShader: 'void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }',
      fragmentShader: `${LIGHT_GLSL}\nvoid main() { gl_FragColor = vec4(tree_pigment(${eye ? 0.5 : '1.0'}, ${seen}, ${sides}, ${sides}, ${vec(...eye ?? [0, 0, 0], 0.3)}, ${along.toFixed(1)}, 0.0, vec2(0.5), ${vec(hue, hue, bright, bright)}, 0.0, 0.0), 1.0); }`,
    });
    renderer.setRenderTarget(target);
    renderer.render(scene, new PerspectiveCamera());
    renderer.readRenderTargetPixels(target, 0, 0, 1, 1, texel);
    renderer.setRenderTarget(null);
    return hueShift(face, hue).map((c, i) => Math.abs(DataUtils.fromHalfFloat(texel[i]) - Math.min(1, Math.max(0, c * (1 + bright)))));
  }));
  return Math.max(...off);
}

/** The light a white petal and a white leaf return under a grey sky, half
 * hidden by the crown: a petal passes on its own white, a leaf its green. */
function shaded(renderer) {
  const target = new WebGLRenderTarget(1, 1, { type: HalfFloatType }), texel = new Uint16Array(4), scene = new Scene(), quad = new Mesh(new PlaneGeometry(2, 2));
  scene.add(quad);
  const [petal, leaf] = ['0.5', '1.0'].map(kind => {
    quad.material = new ShaderMaterial({
      vertexShader: 'void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }',
      fragmentShader: `${LIGHT_GLSL}\nvoid main() { vec3 white = vec3(0.8), sky = vec3(0.5); gl_FragColor = vec4(tree_ambient(${kind}, 0.5, 0.0, white, vec3(0.3), white, vec4(0.5, 0.5, 0.3, 0.3), 0.5, 0.04, sky, sky, 0.2 * sky, sky, 0.0), 1.0); }`,
    });
    renderer.setRenderTarget(target);
    renderer.render(scene, new PerspectiveCamera());
    renderer.readRenderTargetPixels(target, 0, 0, 1, 1, texel);
    renderer.setRenderTarget(null);
    return [...texel.slice(0, 3)].map(half => DataUtils.fromHalfFloat(half));
  });
  return { petal, leaf };
}

export async function run() {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = SIDE;
  if (!canvas.getContext('webgl2', { preserveDrawingBuffer: true })) return null;
  const renderer = new WebGLRenderer({ canvas, context: canvas.getContext('webgl2') });
  const errors = [];
  renderer.debug.onShaderError = (gl, program, vertex, fragment) => errors.push([gl.getProgramInfoLog(program), gl.getShaderInfoLog(vertex), gl.getShaderInfoLog(fragment)].join(' '));
  renderer.shadowMap.enabled = true;
  const camera = new PerspectiveCamera(40, 1, 0.1, 100);
  camera.position.set(6.5, 3, 6.5);
  camera.lookAt(0, 2.8, 0);
  const frame = object => {
    renderer.render(stage(object), camera);
    const gl = renderer.getContext(), pixels = new Uint8Array(SIDE * SIDE * 4);
    gl.readPixels(0, 0, SIDE, SIDE, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    const shown = Object.assign(document.createElement('canvas'), { width: SIDE, height: SIDE });
    shown.getContext('2d').drawImage(canvas, 0, 0);
    document.body.append(shown);
    return pixels;
  };
  const output = (await TreeEngine.create()).build(family, { surface: true, foliage: true });
  const built = options => {
    const tree = buildThreeTree(output, family, options);
    for (const mesh of tree.children) mesh.material.roughness = ROUGHNESS;
    return tree;
  };
  const tree = built(), one = built({ merged: true });
  await Promise.all([tree.ready, one.ready]);
  const plain = built({ maps: false });
  const frames = { empty: frame(new Mesh()), plain: frame(built({ crownLight: false })), lit: frame(tree), merged: frame(merged(one)), bare: frame(plain) };
  /** The mean difference of two frames over the pixels the tree covers, of 255. */
  const apart = (a, b) => {
    let sum = 0, covered = 0;
    for (let i = 0; i < a.length; i += 4) {
      if (![0, 1, 2].some(c => frames.lit[i + c] !== frames.empty[i + c])) continue;
      covered++;
      for (let c = 0; c < 3; c++) sum += Math.abs(a[i + c] - b[i + c]) / 3;
    }
    return { mean: sum / Math.max(covered, 1), covered };
  };
  const from = (object, times) => {
    const scene = stage(object), away = camera.clone();
    scene.fog = null;
    scene.remove(scene.children.find(part => part.geometry instanceof PlaneGeometry));
    away.position.sub(new Vector3(0, 2.8, 0)).multiplyScalar(times).add(new Vector3(0, 2.8, 0));
    return mean(renderer, scene, away);
  };
  const few = thinned(built());
  await few.ready;
  // A lamp that throws a picture, beside a sun that would cast but may not.
  renderer.shadowMap.enabled = false;
  const slides = stage(built()), lamp = slides.children.find(part => part.isSpotLight);
  lamp.map = new DataTexture(new Uint8Array(4).fill(255), 1, 1);
  lamp.map.needsUpdate = true;
  renderer.render(slides, camera);
  renderer.shadowMap.enabled = true;
  const colours = { near: from(tree, 1), far: from(tree, 8), step: from(few, 8), bare: from(plain, 8) };
  return { revision: parseInt(REVISION), errors, colours, pigments: pigments(renderer), shaded: shaded(renderer), crown: apart(frames.bare, frames.plain), close: apart(frames.lit, frames.bare), merged: apart(frames.lit, frames.merged) };
}
