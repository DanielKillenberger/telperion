/** Active development uses per-placement attributes, without the single
 * texture-height limit of Three's instanced morph targets. */
import { BufferAttribute, InstancedInterleavedBuffer, InterleavedBufferAttribute, Vector3, type Material, type InstancedMesh } from "three";
import type { Family, TreeOutput } from "telperion";

export function develop(mesh: InstancedMesh, organ: NonNullable<TreeOutput["organ"]>,
  m: Family["material"], tsl?: typeof import("three/tsl")): void {
  const { coords, positions, development } = organ;
  const count = positions.length / 3;
  if (!coords || coords.length !== count * 2 || development?.length !== mesh.count)
    throw Error("Organ development and coordinates must match the flower placements and vertices");
  const ripe = [m.fruitRed, m.fruitGreen, m.fruitBlue] as const;
  if (![...ripe, m.fruitRoughness].every(Number.isFinite)) throw Error("The fruit material must be finite");
  const skin = new Float32Array(count);
  for (let i = 0; i < count; i++) skin[i] = Number(coords[2 * i] === 2);
  // One buffer for the stage and the seat: WebGPU gives a mesh eight.
  const stage = new Float32Array(mesh.count * 7);
  for (let i = 0; i < mesh.count; i++) {
    const word = development[i];
    for (let k = 0; k < 4; k++) stage[i * 7 + k] = ((word >>> (8 * k)) & 255) / 255;
    for (let k = 0; k < 3; k++) stage[i * 7 + 4 + k] = mesh.instanceMatrix.array[16 * i + 12 + k];
  }
  const g = mesh.geometry, stages = new InstancedInterleavedBuffer(stage, 7);
  g.setAttribute("aFruitSkin", new BufferAttribute(skin, 1));
  g.setAttribute("aStage", new InterleavedBufferAttribute(stages, 4, 0));
  g.setAttribute("aOrigin", new InterleavedBufferAttribute(stages, 3, 4));
  g.setAttribute("aPetal", mesh.instanceColor!);
  mesh.instanceColor = null;
  const surface = mesh.material as Material;
  // WebGPURenderer converts standard materials to node materials. Its
  // position override receives the instanced point in tree coordinates.
  if (tsl) {
    const { attribute, mix, positionLocal, vec3 } = tsl;
    const mask = attribute("aFruitSkin", "float");
    // Four numbers: a stem that a cut let go of has its name in the last (`./cutstems`).
    const origin = attribute("aOrigin", "vec4").xyz, state = attribute("aStage", "vec4");
    const grown = positionLocal.sub(origin).mul(mix(state.x, state.y, mask)).add(origin);
    const pigment = mix(vec3(0.10, 0.24, 0.028), vec3(...ripe), state.z);
    Object.assign(surface, {
      positionNode: grown,
      colorNode: mix(attribute("aPetal", "vec3"), pigment, mask),
      roughnessNode: mix(1 - m.cuticleGloss, m.fruitRoughness, mask),
    });
  } else {
    mesh.onBeforeRender = renderer => {
      if ("isWebGPURenderer" in renderer)
        throw Error("This tree's flowers become fruit, which WebGPURenderer draws only with three/tsl: import * as tsl from \"three/tsl\" and build the tree with buildThreeTree(output, family, { tsl })");
    };
  }
  // WebGLRenderer scales before the existing limb bend, in all passes.
  for (const material of [surface, mesh.customDepthMaterial!, mesh.customDistanceMaterial!]) {
    const prior = material.onBeforeCompile.bind(material);
    const key = material.customProgramCacheKey() + ":fruit";
    material.customProgramCacheKey = () => key;
    material.onBeforeCompile = (shader, renderer) => {
      prior(shader, renderer);
      shader.vertexShader = "attribute float aFruitSkin; attribute vec4 aStage;\n" +
        shader.vertexShader.replace("#include <begin_vertex>",
          "#include <begin_vertex>\ntransformed *= mix(aStage.x, aStage.y, aFruitSkin);");
      if (material !== surface) return;
      shader.uniforms.fruitRgb = { value: new Vector3(...ripe) };
      shader.uniforms.fruitRoughness = { value: m.fruitRoughness };
      const varying = "varying vec3 fruitColour; varying float skinShare;\n";
      shader.vertexShader = varying + "attribute vec3 aPetal; uniform vec3 fruitRgb;\n" +
        shader.vertexShader.replace("#include <color_vertex>", [
          "#include <color_vertex>", "skinShare = aFruitSkin;",
          "fruitColour = mix(aPetal, mix(vec3(0.10,0.24,0.028), fruitRgb, aStage.z), aFruitSkin);",
        ].join("\n"));
      shader.fragmentShader = varying + "uniform float fruitRoughness;\n" + shader.fragmentShader
        .replace("#include <color_fragment>", "#include <color_fragment>\ndiffuseColor.rgb *= fruitColour;")
        .replace("#include <roughnessmap_fragment>",
          "#include <roughnessmap_fragment>\nroughnessFactor = mix(roughnessFactor, fruitRoughness, skinShare);");
    };
  }
}
