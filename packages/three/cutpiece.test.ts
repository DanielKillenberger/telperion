import { afterEach, expect, it, vi } from "vitest";
import { BufferGeometry, Mesh, MeshStandardMaterial, Quaternion, ShaderLib, Vector3, type DataTexture, type IUniform, type Material, type WebGLProgramParametersWithUniforms, type WebGLRenderer } from "three";
import { PRESETS } from "telperion";
import { faceMaterial, heard, SPECK, type Skin } from "./cutface";
import { CutPiece } from "./cutpiece";
import { Stems, type Drawn } from "./cutstems";

/* What falls, and how it is drawn by whichever renderer comes: no tree and no
 * graphics card. */
const shader = (material: Material) => {
  const made = { ...ShaderLib.physical, uniforms: {} as Record<string, IUniform> };
  material.onBeforeCompile(made as unknown as WebGLProgramParametersWithUniforms, {} as WebGLRenderer);
  return made;
};
const draws = (mesh: Mesh, renderer: object) => mesh.onBeforeRender(renderer as WebGLRenderer, null!, null!, mesh.geometry, mesh.material as Material, null!);
const WEBGL = {}, WEBGPU = { isWebGPURenderer: true, backend: { isWebGPUBackend: true } };

it("lies where its path ends, however many frames that has", () => {
  for (let last = 1; last < 200; last++) {
    const ways = Float32Array.from({ length: 7 * (last + 1) }, (_, k) => [0, -Math.floor(k / 7), 0, 0, 0, 0, 1][k % 7]);
    const stems = new Stems(new Float32Array(3)), mesh = new Mesh(new BufferGeometry(), new MeshStandardMaterial());
    stems.draw(mesh);
    expect(new CutPiece(1, new Vector3(), 1, ways, [], [], stems).fall(100)).toBe(false);
    expect([...((mesh.material as unknown as Drawn).stemRows as DataTexture).image.data!.slice(0, 7)]).toEqual([0, 0, 0, 1, 0, -last, 0]);
  }
});

it("moves the light stems of a tree built without three/tsl under WebGPURenderer too", async () => {
  const stems = new Stems(new Float32Array(3)), mesh = new Mesh(new BufferGeometry(), new MeshStandardMaterial()), asked = vi.fn();
  mesh.onBeforeRender = asked;
  stems.draw(mesh);
  const drawn = mesh.material as unknown as Drawn & { version: number };
  draws(mesh, WEBGL);
  await new Promise(done => setTimeout(done, 20));
  expect([drawn.positionNode, drawn.version]).toEqual([undefined, 0]);
  draws(mesh, WEBGPU);
  await vi.waitFor(() => expect(drawn.positionNode).toBeDefined(), 5000);
  expect(drawn.version).toBe(1);
  expect(asked).toHaveBeenCalledTimes(2);
});

it("draws a cut face in one plain colour under a second kind of renderer, until its shader is there", async () => {
  for (const [first, second, renderer] of [["wgsl", "glsl", WEBGL], ["glsl", "wgsl", WEBGPU]] as const) {
    const skin: Skin = { family: PRESETS[0], [first]: "none" }, { material } = faceMaterial(SPECK, skin, 1);
    const mesh = new Mesh(new BufferGeometry(), material), key = material.customProgramCacheKey();
    if (second === "glsl") expect(shader(material).fragmentShader).not.toMatch(/undefined|tree_cut/);
    mesh.onBeforeRender = heard(skin);
    draws(mesh, renderer);
    expect(material.version).toBe(0);
    await vi.waitFor(() => expect(skin[second]).toContain("tree_cut"), 5000);
    draws(mesh, renderer);
    draws(mesh, renderer);
    // Built once more, as another program.
    expect(material.version).toBe(1);
    expect(material.customProgramCacheKey()).not.toBe(key);
    if (second === "glsl") expect(shader(material).fragmentShader).toContain("tree_cut(vCut.xyz");
  }
});

it("turns a face's pattern as its stem turns after the wind", () => {
  const { material } = faceMaterial(SPECK, { family: PRESETS[0], glsl: "none" }, 1), mesh = new Mesh(new BufferGeometry(), material);
  new Stems(new Float32Array(3)).draw(mesh);
  // The shader's own line, a number at a time.
  const [, way, last] = /vCutTurn = vec4\((stemTurn\.w.*), (stemTurn\.w[^,]*- dot\(.*\))\);/.exec(shader(mesh.material as Material).vertexShader)!;
  const read = (line: string) => Function("stemTurn", "vCutTurn", "c", "cross", "dot", `return ${line.replace(/\b(cross|dot)\((\w+)\.xyz, (\w+)\.xyz\)/g, (_, of, a, b) => `${of}(${a}, ${b})${of === "cross" ? "[c]" : ""}`).replace(/\.xyz/g, "[c]").replace(/\.w/g, "[3]")}`);
  const cross = (a: number[], b: number[]) => new Vector3(...a).cross(new Vector3(...b)).toArray(), dot = (a: number[], b: number[]) => new Vector3(...a).dot(new Vector3(...b));
  const stem = new Quaternion().setFromAxisAngle(new Vector3(1, 2, 3).normalize(), 1.1), wind = new Quaternion().setFromAxisAngle(new Vector3(-2, 1, 0.5).normalize(), 0.7);
  const got = [0, 1, 2, 3].map(c => read(c < 3 ? way : last)(stem.toArray(), wind.toArray(), c, cross, dot) as number);
  stem.clone().multiply(wind).toArray().forEach((want, c) => expect(got[c]).toBeCloseTo(want, 12));
});

/* A file that does not come: said once, and not asked for again. */
const refused = (file: string, reports: Error[]) => {
  const asked = vi.fn(() => { throw Error("offline"); });
  vi.resetModules();
  vi.doMock(file, asked);
  vi.stubGlobal("reportError", (error: Error) => { reports.push(error); });
  return asked;
};
afterEach(() => {
  for (const file of ["three/tsl", "./cut.generated", "./cut-wgsl.generated"]) vi.doUnmock(file);
  vi.unstubAllGlobals();
});

it("reports once that three/tsl did not come to move light stems", async () => {
  const reports: Error[] = [], asked = refused("three/tsl", reports), { Stems } = await import("./cutstems");
  const meshes = [0, 1].map(() => {
    const mesh = new Mesh(new BufferGeometry(), new MeshStandardMaterial());
    new Stems(new Float32Array(3)).draw(mesh);
    return mesh;
  });
  for (let frame = 0; frame < 5; frame++) {
    for (const mesh of meshes) draws(mesh, WEBGPU);
    await new Promise(done => setTimeout(done, 20));
  }
  await vi.waitFor(() => expect(reports.length).toBeGreaterThan(0), 5000);
  expect(reports.map(({ message }) => message)).toEqual([expect.stringMatching(/^Drawing a cut tree failed: three\/tsl/)]);
  expect(asked).toHaveBeenCalledTimes(1);
});

it.each([["glsl", "./cut.generated", WEBGL], ["wgsl", "./cut-wgsl.generated", WEBGPU]] as const)("reports once that the %s of cut faces did not come", async (language, file, renderer) => {
  const reports: Error[] = [], asked = refused(file, reports), { faceMaterial, heard } = await import("./cutface");
  const skin: Skin = { family: PRESETS[0] }, mesh = new Mesh(new BufferGeometry(), faceMaterial(SPECK, skin, 1).material);
  mesh.onBeforeRender = heard(skin);
  for (let frame = 0; frame < 5; frame++) {
    draws(mesh, renderer);
    await new Promise(done => setTimeout(done, 20));
  }
  await vi.waitFor(() => expect(reports.length).toBeGreaterThan(0), 5000);
  expect(reports.map(({ message }) => message)).toEqual([expect.stringContaining(`the ${language.toUpperCase()} of its cut faces`)]);
  expect(asked).toHaveBeenCalledTimes(1);
  expect(skin[language]).toBeUndefined();
});
