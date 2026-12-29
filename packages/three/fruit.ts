/** Active development uses per-placement attributes, without the single
 * texture-height limit of Three's instanced morph targets. */
import { InstancedInterleavedBuffer, InterleavedBuffer, InterleavedBufferAttribute, Vector3, type Material, type InstancedMesh } from "three";
import type { Family, TreeOutput } from "telperion";
import type { Coned } from "./cone";
import { COLUMNS } from "./surface.webgpu";

type Cone = typeof import("./cone");

/** Draws an organ whose flowers become fruit. Where they become cones their
 * file is fetched: until it is there, the scales are petals that fell. */
export function develop(mesh: InstancedMesh, organ: NonNullable<TreeOutput["organ"]>,
  m: Family["material"], tsl?: typeof import("three/tsl")): Promise<Coned> | undefined {
  const { coords, positions, development, hinges, scales } = organ;
  const count = positions.length / 3;
  if (!coords || coords.length !== count * 2 || development?.length !== mesh.count)
    throw Error("Organ development and coordinates must match the flower placements and vertices");
  if (scales && (scales.length !== 2 * mesh.count || hinges?.length !== 6 * count))
    throw Error("A cone's scales and hinges must match the flower placements and vertices");
  const ripe = [m.fruitRed, m.fruitGreen, m.fruitBlue] as const;
  if (![...ripe, m.fruitRoughness].every(Number.isFinite)) throw Error("The fruit material must be finite");
  // WebGPU gives a mesh eight buffers: one holds what a vertex is, its scale's
  // hinge and its skin, and one the stage, a cone's petals and the seat.
  const each = scales ? 7 : 1, skin = new Float32Array(count * each);
  for (let i = 0; i < count; i++) {
    skin[i * each + (scales ? 3 : 0)] = Number(coords[2 * i] === 2);
    if (scales) for (let k = 0; k < 6; k++) skin[i * each + k + (k < 3 ? 0 : 1)] = hinges![6 * i + k];
  }
  const wide = scales ? 11 : 7, stage = new Float32Array(mesh.count * wide);
  for (let i = 0; i < mesh.count; i++) {
    const word = development[i];
    for (let k = 0; k < 4; k++) stage[i * wide + k] = ((word >>> (8 * k)) & 255) / 255;
    for (let k = 0; k < 3; k++) stage[(i + 1) * wide - 3 + k] = mesh.instanceMatrix.array[16 * i + 12 + k];
    if (!scales) continue;
    for (let k = 0; k < 3; k++) stage[i * wide + 4 + k] = mesh.instanceColor!.array[3 * i + k];
    stage[i * wide + 7] = scales[2 * i] + 256 * scales[2 * i + 1];
  }
  const g = mesh.geometry, stages = new InstancedInterleavedBuffer(stage, wide), skins = new InterleavedBuffer(skin, each);
  if (!scales) g.setAttribute("aFruitSkin", new InterleavedBufferAttribute(skins, 1, 0));
  else {
    g.setAttribute("aFoot", new InterleavedBufferAttribute(skins, 4, 0));
    g.setAttribute("aTurn", new InterleavedBufferAttribute(skins, 3, 4));
  }
  g.setAttribute("aStage", new InterleavedBufferAttribute(stages, 4, 0));
  g.setAttribute("aOrigin", new InterleavedBufferAttribute(stages, 3, wide - 3));
  g.setAttribute("aPetal", scales ? new InterleavedBufferAttribute(stages, 4, 4) : mesh.instanceColor!);
  mesh.instanceColor = null;
  const surface = mesh.material as Material, all = [surface, mesh.customDepthMaterial!, mesh.customDistanceMaterial!];
  let cone: Cone | undefined, nodes: ((module: Cone) => ReturnType<Cone["coneNodes"]>) | undefined;
  // WebGPURenderer converts standard materials to node materials. Its
  // position override receives the instanced point in tree coordinates.
  if (tsl) {
    const { attribute, mix, positionLocal, vec3 } = tsl;
    // Four numbers: a stem that a cut let go of has its name in the last (`./cutstems`).
    const origin = attribute("aOrigin", "vec4").xyz, state = attribute("aStage", "vec4");
    const pigment = mix(vec3(0.10, 0.24, 0.028), vec3(...ripe), state.z);
    const mask = scales ? attribute("aFoot", "vec4").w : attribute("aFruitSkin", "float");
    const petal = scales ? attribute("aPetal", "vec4").xyz : attribute("aPetal", "vec3");
    Object.assign(surface, {
      positionNode: positionLocal.sub(origin).mul(mix(state.x, state.y, mask)).add(origin),
      colorNode: mix(petal, pigment, mask),
      roughnessNode: mix(1 - m.cuticleGloss, m.fruitRoughness, mask),
    });
    // Views of the matrices, which so take three of a cone's sixteen attributes.
    if (scales) for (const [k, name] of COLUMNS.entries()) g.setAttribute(name, new InterleavedBufferAttribute(mesh.instanceMatrix as never, 4, 4 * k));
    nodes = module => module.coneNodes(tsl, pigment, ripe);
  } else {
    mesh.onBeforeRender = renderer => {
      if ("isWebGPURenderer" in renderer)
        throw Error("This tree's flowers become fruit, which WebGPURenderer draws only with three/tsl: import * as tsl from \"three/tsl\" and build the tree with buildThreeTree(output, family, { tsl })");
    };
  }
  // WebGLRenderer scales before the existing limb bend, in all passes.
  for (const material of all) {
    const prior = material.onBeforeCompile.bind(material);
    const key = material.customProgramCacheKey() + (scales ? ":scales" : ":fruit");
    // What was compiled before the cones came must not serve after.
    material.customProgramCacheKey = () => cone ? `${key}:cone` : key;
    material.onBeforeCompile = (shader, renderer) => {
      prior(shader, renderer);
      shader.vertexShader = (scales ? "attribute vec4 aFoot, aPetal;\n#define aFruitSkin aFoot.w\n" : "attribute float aFruitSkin;\n") + "attribute vec4 aStage;\n" + (cone?.CONE_DECLARED ?? "") +
        shader.vertexShader.replace("#include <begin_vertex>",
          "#include <begin_vertex>\ntransformed *= mix(aStage.x, aStage.y, aFruitSkin);" + (cone ? `\n${cone.CONE_POSITION}` : ""));
      if (material !== surface) return;
      shader.uniforms.fruitRgb = { value: new Vector3(...ripe) };
      shader.uniforms.fruitRoughness = { value: m.fruitRoughness };
      const varying = "varying vec3 fruitColour; varying float skinShare;\n";
      shader.vertexShader = varying + (scales ? "" : "attribute vec3 aPetal;\n") + "uniform vec3 fruitRgb;\n" +
        shader.vertexShader.replace("#include <color_vertex>", [
          "#include <color_vertex>", "skinShare = aFruitSkin;",
          "fruitColour = mix(aPetal.rgb, mix(vec3(0.10,0.24,0.028), fruitRgb, aStage.z), aFruitSkin);",
        ].join("\n"));
      shader.fragmentShader = varying + "uniform float fruitRoughness;\n" + shader.fragmentShader
        .replace("#include <color_fragment>", "#include <color_fragment>\ndiffuseColor.rgb *= fruitColour;")
        .replace("#include <roughnessmap_fragment>",
          "#include <roughnessmap_fragment>\nroughnessFactor = mix(roughnessFactor, fruitRoughness, skinShare);");
      if (!cone) return;
      const lit = shader.fragmentShader.includes("treeMirror");
      shader.vertexShader = cone.CONE_VARYING + (lit ? "" : "attribute vec3 aAlong;\n") + shader.vertexShader
        .replace("#include <beginnormal_vertex>", `#include <beginnormal_vertex>\n${cone.CONE_NORMAL}`)
        .replace("#include <fog_vertex>", `#include <fog_vertex>\n${cone.CONE_VARIED}${lit ? `\n${cone.CONE_KIND}` : ""}`);
      shader.fragmentShader = `${cone.CONE_VARYING}uniform vec3 fruitRgb;\n${cone.CONE_GLSL}\n` + shader.fragmentShader
        .replace("#include <roughnessmap_fragment>", `#include <roughnessmap_fragment>\n${cone.CONE_COLOUR}${lit ? `\n${cone.CONE_MIRROR}` : ""}`);
    };
  }
  return scales && import("./cone").then(module => {
    cone = module;
    const made = nodes?.(module);
    if (made) Object.assign(surface, made.drawn);
    for (const material of all) material.needsUpdate = true;
    return { stalk: module.CONE_STALK, widened: made?.widened };
  });
}
