import {
  AmbientLight, BufferAttribute, BufferGeometry, Color, DirectionalLight, Fog, HemisphereLight, InstancedMesh, LightProbe, Matrix3, Matrix4,
  Mesh, MeshStandardMaterial, PerspectiveCamera, PlaneGeometry, Scene, SpotLight, Vector3, WebGLRenderer,
} from 'three';
import { OREGON_WHITE_OAK, TreeEngine } from 'telperion';
import { buildThreeTree } from '../../packages/three/three.ts';
import { lightTree } from '../../packages/three/light.ts';

/* The page half of three-light.mjs: one young oak under a scene's own sun,
 * sky, fog and shadows, drawn as it is built, with the crown's light off,
 * and merged into one mesh on one material. */
const SIDE = 384, ROUGHNESS = 0.8;
const family = { ...structuredClone(OREGON_WHITE_OAK), age: 12 };

/** Every part of `tree` in one mesh: each vertex placed, its colours
 * multiplied into one and its placement's shade copied to it. */
export function merged(tree) {
  const parts = { position: [], normal: [], color: [], aShade: [] };
  const point = new Vector3(), tint = new Color(), own = new Color(), at = new Matrix4(), turn = new Matrix3();
  for (const mesh of tree.children) {
    const { position, normal, color, aShade } = mesh.geometry.attributes, index = mesh.geometry.index;
    for (let i = 0; i < (mesh instanceof InstancedMesh ? mesh.count : 1); i++) {
      if (mesh instanceof InstancedMesh) { mesh.getMatrixAt(i, at); mesh.getColorAt(i, tint); } else { at.identity(); tint.set(1, 1, 1); }
      turn.getNormalMatrix(at);
      for (let k = 0; k < index.count; k++) {
        const v = index.getX(k), s = mesh instanceof InstancedMesh ? i : v;
        parts.position.push(...point.fromBufferAttribute(position, v).applyMatrix4(at));
        parts.normal.push(...point.fromBufferAttribute(normal, v).applyMatrix3(turn).normalize());
        parts.color.push(...(color ? own.fromBufferAttribute(color, v).multiply(tint) : tint));
        parts.aShade.push(255 * aShade.getX(s), 255 * aShade.getY(s));
      }
    }
  }
  const geometry = new BufferGeometry();
  for (const name of ['position', 'normal', 'color']) geometry.setAttribute(name, new BufferAttribute(new Float32Array(parts[name]), 3));
  geometry.setAttribute('aShade', new BufferAttribute(Uint8Array.from(parts.aShade, Math.round), 2, true));
  const material = new MeshStandardMaterial({ vertexColors: true, side: 2, roughness: ROUGHNESS });
  lightTree(material, family);
  return new Mesh(geometry, material);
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
  const probe = new LightProbe();
  probe.sh.coefficients[0].set(0.2, 0.2, 0.25);
  const ground = new Mesh(new PlaneGeometry(40, 40).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x303030 }));
  ground.receiveShadow = true;
  tree.traverse(mesh => { mesh.castShadow = mesh.receiveShadow = true; });
  scene.add(sun, spot, probe, new HemisphereLight(0xbbccff, 0x445533, 1), new AmbientLight(0xffffff, 0.2), ground, tree);
  return scene;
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
  // Without the outline's mask every part takes the same material.
  const output = (await TreeEngine.create()).build(family, { surface: true, foliage: true, mask: false });
  const built = options => {
    const tree = buildThreeTree(output, family, options);
    for (const mesh of tree.children) mesh.material.roughness = ROUGHNESS;
    return tree;
  };
  const tree = built(), frames = { empty: frame(new Mesh()), plain: frame(built({ crownLight: false })), lit: frame(tree), merged: frame(merged(tree)) };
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
  return { errors, crown: apart(frames.lit, frames.plain), merged: apart(frames.lit, frames.merged) };
}
