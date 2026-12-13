import { DirectionalLight, HemisphereLight, Mesh, MeshStandardMaterial, PlaneGeometry, PerspectiveCamera, Scene, WebGLRenderer } from 'three';
import { OREGON_WHITE_OAK, POSE_FLOATS, TreeEngine, deformPoint, leafTransform, leafWords } from 'telperion';
import { bendVertexShader } from '../../packages/three/bend.ts';
import { buildThreeTree } from '../../packages/three/three.ts';

/* The page half of three-motion.mjs: a moving oak drawn by WebGLRenderer,
 * and the bend's GLSL run on the GPU against `deformPoint` on the CPU.
 * Everything is measured here and judged in the Node half. */
const SIDE = 384;
const family = { ...structuredClone(OREGON_WHITE_OAK), age: 12 };
const OUTPUTS = { surface: true, foliage: true };

/** A square canvas on the page, the one the run's screenshot shows. */
function canvas() {
  const made = document.createElement('canvas');
  made.width = made.height = SIDE;
  document.body.append(made);
  return made;
}

/** A sunlit ground under `tree`, which casts and receives shadow. */
function stage(tree) {
  const scene = new Scene();
  const sun = new DirectionalLight(0xffffff, 3);
  sun.position.set(6, 12, 4);
  sun.castShadow = true;
  Object.assign(sun.shadow.camera, { left: -9, right: 9, top: 9, bottom: -9, near: 0.1, far: 40 });
  sun.shadow.mapSize.set(1024, 1024);
  const ground = new Mesh(new PlaneGeometry(40, 40).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x888888 }));
  ground.receiveShadow = true;
  for (const mesh of tree.children) mesh.castShadow = mesh.receiveShadow = true;
  scene.add(sun, new HemisphereLight(0xffffff, 0x444444, 1), ground, tree);
  return scene;
}

/** Pixels that differ between two frames. */
const differing = (a, b) => { let n = 0; for (let i = 0; i < a.length; i += 4) if (a[i] !== b[i] || a[i + 1] !== b[i + 1] || a[i + 2] !== b[i + 2]) n++; return n; };

/** The drawn tree: what compiles, what wind and calm do to the frame and
 * to the shadow alone, and whether a moving tree at rest is the still one. */
async function drawn() {
  const renderer = new WebGLRenderer({ canvas: canvas(), antialias: false, preserveDrawingBuffer: true });
  const errors = [];
  renderer.debug.onShaderError = (gl, program, vertex) => errors.push(`${gl.getProgramInfoLog(program)} ${gl.getShaderInfoLog(vertex)}`);
  renderer.shadowMap.enabled = true;
  const camera = new PerspectiveCamera(40, 1, 0.1, 100);
  camera.position.set(6.5, 4.5, 6.5);
  camera.lookAt(0, 2.8, 0);
  const frame = scene => {
    renderer.render(scene, camera);
    const gl = renderer.getContext(), pixels = new Uint8Array(SIDE * SIDE * 4);
    gl.readPixels(0, 0, SIDE, SIDE, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    return pixels;
  };
  const still = buildThreeTree((await TreeEngine.create()).build(family, OUTPUTS), family);
  const stillFrame = frame(stage(still));
  const empty = frame(stage(new Mesh()));

  const engine = await TreeEngine.create();
  const tree = buildThreeTree(engine.build(family, { ...OUTPUTS, motion: true }), family);
  const scene = stage(tree);
  /** The frame with the tree's own colour and depth off: its shadow alone. */
  const shadow = () => {
    const materials = [...new Set(tree.children.map(mesh => mesh.material))];
    for (const material of materials) material.colorWrite = material.depthWrite = false;
    const pixels = frame(scene);
    for (const material of materials) material.colorWrite = material.depthWrite = true;
    return pixels;
  };
  const rest = frame(scene), restShadow = shadow();
  tree.setWind(0.8, 0, 0.3);
  let moving = false;
  for (let k = 1; k <= 120; k++) moving = tree.updateMotion(k / 60);
  const windyShadow = shadow(), windy = frame(scene);
  // The screenshot: the tree in wind on the left, at rest again on the right.
  canvas().getContext('2d').drawImage(renderer.domElement, 0, 0);
  document.body.append(renderer.domElement);
  tree.setWind(0);
  const calmed = !tree.updateMotion(121 / 60);
  const calm = frame(scene);
  return {
    errors, programs: renderer.info.programs.length, moving, calmed,
    treePixels: differing(stillFrame, empty),
    stillVsRest: differing(stillFrame, rest), windVsRest: differing(windy, rest),
    shadowWindVsRest: differing(windyShadow, restShadow), shadowVsEmpty: differing(restShadow, empty),
    calmVsRest: differing(calm, rest),
  };
}

/* The bend alone, as the adapter writes it into a stock shader, around a
 * stub that names the same anchors: transform feedback returns where the
 * GPU put each vertex. */
const STUB = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
#define attribute in
in vec3 position;
#ifdef USE_INSTANCING
in mat4 instanceMatrix;
#endif
out vec3 vMoved;
out vec3 vNormal;
#include <common>
void main() {
	vec3 objectNormal = vec3( 0.0, 1.0, 0.0 );
#include <beginnormal_vertex>
	vec3 transformed = position;
#include <begin_vertex>
	#ifdef USE_INSTANCING
		vMoved = ( instanceMatrix * vec4( transformed, 1.0 ) ).xyz;
		vNormal = mat3( instanceMatrix ) * objectNormal;
	#else
		vMoved = transformed;
		vNormal = objectNormal;
	#endif
}`;

function program(gl, instanced) {
  const source = bendVertexShader(STUB).replace(/^#include <\w+>$/gm, '').replace('#version 300 es', `#version 300 es\n${instanced ? '#define USE_INSTANCING' : ''}`);
  const compile = (type, text) => {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, text);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw Error(`the bend does not compile: ${gl.getShaderInfoLog(shader)}`);
    return shader;
  };
  const made = gl.createProgram();
  gl.attachShader(made, compile(gl.VERTEX_SHADER, source));
  gl.attachShader(made, compile(gl.FRAGMENT_SHADER, '#version 300 es\nvoid main() {}'));
  gl.transformFeedbackVaryings(made, ['vMoved', 'vNormal'], gl.INTERLEAVED_ATTRIBS);
  gl.linkProgram(made);
  if (!gl.getProgramParameter(made, gl.LINK_STATUS)) throw Error(`the bend does not link: ${gl.getProgramInfoLog(made)}`);
  return made;
}

/** Where the GPU puts `count` vertices, six floats each: moved point, normal. */
function feedback(gl, made, poses, count, attributes) {
  gl.useProgram(made);
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, POSE_FLOATS / 4, poses.length / POSE_FLOATS, 0, gl.RGBA, gl.FLOAT, poses);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.uniform1i(gl.getUniformLocation(made, 'telperionPoses'), 0);
  gl.uniform1i(gl.getUniformLocation(made, 'telperionMoving'), 1);
  gl.bindVertexArray(gl.createVertexArray());
  for (const [name, data, size] of attributes) {
    const at = gl.getAttribLocation(made, name);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (let column = 0; column < size / Math.min(size, 4); column++) {
      gl.enableVertexAttribArray(at + column);
      if (data instanceof Uint32Array) gl.vertexAttribIPointer(at + column, size, gl.UNSIGNED_INT, 0, 0);
      else gl.vertexAttribPointer(at + column, Math.min(size, 4), gl.FLOAT, false, size * 4, column * 16);
    }
  }
  const out = gl.createBuffer();
  gl.bindBuffer(gl.TRANSFORM_FEEDBACK_BUFFER, out);
  gl.bufferData(gl.TRANSFORM_FEEDBACK_BUFFER, count * 24, gl.STATIC_READ);
  gl.bindBufferBase(gl.TRANSFORM_FEEDBACK_BUFFER, 0, out);
  gl.enable(gl.RASTERIZER_DISCARD);
  gl.beginTransformFeedback(gl.POINTS);
  gl.drawArrays(gl.POINTS, 0, count);
  gl.endTransformFeedback();
  gl.disable(gl.RASTERIZER_DISCARD);
  const moved = new Float32Array(count * 6);
  gl.getBufferSubData(gl.TRANSFORM_FEEDBACK_BUFFER, 0, moved);
  return moved;
}

/** The GPU's bend against `deformPoint`, in metres, on every wood vertex of
 * the first chunk and every leaf's seat, with the tree deep in a gust. */
async function measured() {
  const gl = document.createElement('canvas').getContext('webgl2');
  if (!gl) return null;
  const output = (await TreeEngine.create()).build(family, { ...OUTPUTS, motion: true }), motion = output.motion;
  motion.setWind(0.9, 20, 0.5);
  motion.setContacts([{ centre: motion.limbs[1].tipRest, radius: 0.6, push: [0, -1.5, 0] }]);
  let poses = motion.poses();
  for (let k = 1; k <= 90; k++) poses = motion.advance(k / 60);
  const far = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));

  const { positions, limbIds } = output.surface.chunks[0], vertices = limbIds.length;
  const wood = feedback(gl, program(gl, false), poses, vertices, [['position', positions, 3], ['aLimbId', limbIds, 1]]);
  let woodError = 0, woodMoved = 0, normalError = 0;
  for (let v = 0; v < vertices; v++) {
    const rest = positions.subarray(v * 3, v * 3 + 3), gpu = wood.subarray(v * 6, v * 6 + 3);
    woodError = Math.max(woodError, far(gpu, deformPoint(poses, limbIds[v], rest)));
    woodMoved = Math.max(woodMoved, far(gpu, rest));
    normalError = Math.max(normalError, Math.abs(Math.hypot(...wood.subarray(v * 6 + 3, v * 6 + 6)) - 1));
  }

  const { leaves, reference, limbIds: leafLimbs } = output.foliage, count = leafLimbs.length;
  const matrices = new Float32Array(count * 16);
  for (let i = 0; i < count; i++) matrices.set(leafTransform(leafWords(leaves, i), reference), i * 16);
  const corner = [0.3, 0.1, 0.2];
  const placed = element => feedback(gl, program(gl, true), poses, count, [
    ['position', new Float32Array(count * 3).map((_, k) => element[k % 3]), 3], ['instanceMatrix', matrices, 16], ['aLimbId', leafLimbs, 1],
  ]);
  const seats = placed([0, 0, 0]), corners = placed(corner);
  let seatError = 0, rigidError = 0, turnError = 0;
  for (let i = 0; i < count; i++) {
    const m = matrices.subarray(i * 16, i * 16 + 16), seat = seats.subarray(i * 6, i * 6 + 3);
    seatError = Math.max(seatError, far(seat, deformPoint(poses, leafLimbs[i], [m[12], m[13], m[14]])));
    // A placement turns whole: its corner stays as far from its seat as at
    // rest, and its normal as long as the placement's scale.
    const arm = [0, 1, 2].map(r => m[r] * corner[0] + m[4 + r] * corner[1] + m[8 + r] * corner[2]);
    const carried = [0, 1, 2].map(r => corners[i * 6 + r] - seat[r]);
    rigidError = Math.max(rigidError, Math.abs(Math.hypot(...carried) - Math.hypot(...arm)));
    turnError = Math.max(turnError, Math.abs(Math.hypot(...seats.subarray(i * 6 + 3, i * 6 + 6)) - Math.hypot(m[4], m[5], m[6])));
  }
  return { limbs: motion.limbCount, vertices, leaves: count, woodError, woodMoved, normalError, seatError, rigidError, turnError };
}

export async function run() {
  const gpu = await measured();
  if (!gpu) return null;
  const gl = document.createElement('canvas').getContext('webgl2'), named = gl.getExtension('WEBGL_debug_renderer_info');
  return { drawn: await drawn(), gpu, renderer: gl.getParameter(named ? named.UNMASKED_RENDERER_WEBGL : gl.RENDERER) };
}
