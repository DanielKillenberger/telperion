import { expect, it } from "vitest";
import { BufferAttribute, MeshStandardMaterial, ShaderLib, type WebGLProgramParametersWithUniforms, type WebGLRenderer } from "three";
import { PRESETS } from "telperion";
import { KIND, lightTree, shadeOf } from "./light";

const oak = PRESETS.find(p => p.id === "oregon-white-oak")!;
const compiled = (material: MeshStandardMaterial, source = ShaderLib.physical) => {
  const shader = { uniforms: {}, vertexShader: source.vertexShader, fragmentShader: source.fragmentShader } as WebGLProgramParametersWithUniforms;
  material.onBeforeCompile(shader, {} as WebGLRenderer);
  return shader;
};

it("codes what the crown hides and what a point is, and reads no visibility as an open sky", () => {
  expect([...shadeOf(2, KIND.leaf, new Uint8Array([255, 55]), BufferAttribute).array]).toEqual([0, 255, 200, 255]);
  expect([...shadeOf(2, KIND.wood, undefined, BufferAttribute).array]).toEqual([0, 0, 0, 0]);
  expect(() => shadeOf(2, KIND.wood, new Uint8Array(3), BufferAttribute)).toThrow("not of one build");
});

it("lights Three.js's own standard shader, after what the material already does to it", () => {
  const material = new MeshStandardMaterial();
  material.onBeforeCompile = shader => { shader.vertexShader = `// bent\n${shader.vertexShader}`; };
  lightTree(material, oak);
  const { vertexShader, fragmentShader, uniforms } = compiled(material);
  expect(vertexShader).toContain("// bent");
  expect(vertexShader).toContain("vShade = aShade;");
  expect(fragmentShader).toContain("#define RE_Direct RE_Direct_Tree");
  expect(fragmentShader).toContain("RECIPROCAL_PI * treeTaken");
  expect(uniforms.treeRows.value.toArray()).toEqual([oak.material.skyOcclusionStrength, oak.material.interiorDarkening, oak.material.crownShade, oak.material.lightWrap]);
  expect(material.customProgramCacheKey()).toMatch(/:crown$/);
});

it("steps a leaf's shadow toward each sun, inside Three.js's own shadow guard", () => {
  const material = new MeshStandardMaterial();
  lightTree(material, oak);
  const { vertexShader } = compiled(material), loop = vertexShader.indexOf("treeToward( shadowWorldNormal, directionalShadowMatrix[ i ] )");
  expect(loop).toBeGreaterThan(vertexShader.indexOf("#if NUM_DIR_LIGHT_SHADOWS > 0"));
});

it("gives a leaf's back its own colour, also in a channel the front lacks", () => {
  const family = structuredClone(oak), material = new MeshStandardMaterial();
  Object.assign(family.material, { leafFrontRed: 0, leafFrontGreen: 0.1, leafFrontBlue: 0.1, leafBackRed: 0.2, leafBackGreen: 0.1, leafBackBlue: 0.05 });
  lightTree(material, family);
  const under = compiled(material).uniforms.treeLeafBack.value.multiplyScalar(0.7152 * 0.1 + 0.0722 * 0.1).toArray();
  expect([0, 0.1, 0.1].map((front, c) => front + under[c])).toEqual([0.2, 0.1, 0.05].map(c => expect.closeTo(c, 6)));
});

it("refuses a shader it cannot light by the name of what it lacks", () => {
  const material = new MeshStandardMaterial();
  lightTree(material, oak);
  expect(() => compiled(material, ShaderLib.depth)).toThrow('no "#include <shadowmap_vertex>"');
});

it("hands WebGPURenderer its own lighting model only where three/tsl is passed", async () => {
  const plain = new MeshStandardMaterial(), noded = new MeshStandardMaterial();
  lightTree(plain, oak);
  lightTree(noded, oak, await import("three/tsl"));
  expect(Object.keys(plain)).not.toContain("setupLightingModel");
  expect(Object.keys(noded)).toContain("setupLightingModel");
});
