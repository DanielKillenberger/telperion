import { expect, it } from "vitest";
import { BufferAttribute, Matrix4, MeshStandardMaterial, ShaderLib, Vector2, type WebGLProgramParametersWithUniforms, type WebGLRenderer } from "three";
import * as tsl from "three/tsl";
import { PRESETS } from "telperion";
import type { Bark } from "./bark";
import { BARK } from "./bark-glsl.generated";
import { BARK as WGSL_BARK } from "./bark-wgsl.generated";
import { vary } from "./colour";
import { LIGHT_GLSL } from "./light.generated";
import { KIND, lightTree, shadeOf } from "./light";
import { MARKED } from "./marks";
import { bare } from "./surface";

const oak = PRESETS.find(p => p.id === "oregon-white-oak")!;
const compiled = (material: MeshStandardMaterial, source = ShaderLib.physical) => {
  const shader = { uniforms: {}, vertexShader: source.vertexShader, fragmentShader: source.fragmentShader } as WebGLProgramParametersWithUniforms;
  material.onBeforeCompile(shader, {} as WebGLRenderer);
  return shader;
};

it("codes what the crown hides and what a point is, and reads no visibility as an open sky", () => {
  expect([...shadeOf(2, KIND.leaf, new Uint8Array([255, 55]), BufferAttribute).array]).toEqual([0, 255, 0, 0, 200, 255, 0, 0].map((byte, i) => i % 4 > 1 ? Math.round(255 * vary(i >> 2)[i % 4 - 2]) : byte));
  expect([...shadeOf(2, KIND.wood, undefined, BufferAttribute).array]).toEqual(Array(8).fill(0));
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
  expect(fragmentShader).toContain("treeOpen * treeTaken");
  // Three.js declares no `vNormal` for a flat-shaded material.
  expect(fragmentShader).toMatch(/#ifndef FLAT_SHADED\ntreeShoot = [^#]*#endif/);
  expect(uniforms.treeRows.value.toArray()).toEqual([oak.material.skyOcclusionStrength, oak.material.interiorDarkening, oak.material.crownShade, oak.material.lightWrap]);
  expect(material.customProgramCacheKey()).toMatch(/:crown$/);
});

it("shares a program between trees, and with nodes only where they are lit by the same numbers", () => {
  const keyed = (family: typeof oak, nodes?: typeof tsl, maps?: Parameters<typeof lightTree>[3]) => {
    const material = new MeshStandardMaterial();
    lightTree(material, family, nodes, maps);
    return material.customProgramCacheKey();
  };
  const other = structuredClone(oak), bark = () => ({ ...bare(true), place: new Vector2() });
  expect(keyed(oak)).toBe(keyed(other));
  const before = keyed(other, tsl);
  expect(keyed(oak, tsl)).toBe(before);
  // One family object, changed for the next tree.
  other.material.leafSheen += 0.1;
  expect(keyed(other, tsl)).not.toBe(before);
  expect(keyed(oak, tsl, { bark: bark() })).not.toBe(keyed(oak, tsl, { bark: bark() }));
});

it("steps a leaf's shadow toward each sun, inside Three.js's own shadow guard", () => {
  const material = new MeshStandardMaterial();
  lightTree(material, oak);
  const { vertexShader } = compiled(material), loop = vertexShader.indexOf("treeToward( shadowWorldNormal, directionalShadowMatrix[ i ] )");
  expect(loop).toBeGreaterThan(vertexShader.indexOf("#if NUM_DIR_LIGHT_SHADOWS > 0"));
});

it("draws the bark and the leaves from their maps on one material, under a program of its own", () => {
  const material = new MeshStandardMaterial(), bark = { ...bare(true), place: new Vector2() }, leaf = { ...bare(false), margin: 0.2 };
  lightTree(material, oak, undefined, { bark, leaf });
  const { fragmentShader, uniforms } = compiled(material);
  expect(fragmentShader).toContain("mat4 bark = tree_bark(");
  expect(fragmentShader).toContain("mat4 leaf = tree_leaf(");
  expect(uniforms.bark_atlas_a).toBe(bark.maps[0]);
  expect(uniforms.leafShown).toBe(leaf.shown);
  expect(uniforms.barkRows.value.flatMap((m: { elements: number[] }) => m.elements).slice(0, 4)).toEqual([oak.material.barkRed, oak.material.barkGreen, oak.material.barkBlue, oak.material.barkRoughness]);
  expect(material.customProgramCacheKey()).toMatch(/:crown:leaf:bark$/);
});

it("draws a bark's marks with a shader of its own, and no bark until that shader has come", () => {
  const material = new MeshStandardMaterial(), marks: NonNullable<Bark["marks"]> = { rows: new Matrix4() }, bark = { ...bare(true), place: new Vector2(0.25, 3), marks };
  lightTree(material, oak, undefined, { bark });
  expect(compiled(material).fragmentShader).not.toContain("tree_bark(");
  marks.shader = MARKED;
  const { fragmentShader, uniforms } = compiled(material);
  expect(fragmentShader).toContain(MARKED.glsl);
  expect(uniforms.barkMarks.value).toBe(marks.rows);
  expect(uniforms.barkPlace.value).toBe(bark.place);
  expect(material.customProgramCacheKey()).toMatch(/:crown:bark:marks$/);
  // The marks change the plain text and keep most of it.
  for (const [plain, marked] of [[BARK, MARKED.glsl], [WGSL_BARK, MARKED.wgsl]]) {
    const kept = new Set(marked.split("\n")), lines = plain.split("\n");
    expect(marked.length).toBeGreaterThan(plain.length);
    expect(lines.filter(line => kept.has(line)).length / lines.length).toBeGreaterThan(0.8);
  }
});

it("gives the light and the bark no name in common, since one shader holds both", () => {
  const named = (text: string) => new Set([...text.matchAll(/^(?:struct|const [\w<>]+|\w+) ([a-zA-Z]\w*)[({=]/gm)].map(([, name]) => name));
  const light = named(LIGHT_GLSL), own = named(BARK);
  expect(own.size).toBeGreaterThan(50);
  expect([...own].filter(name => light.has(name))).toEqual([]);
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
