import { afterAll, afterEach, beforeAll, beforeEach, expect, it, vi } from "vitest";
import { Box3, Group, InstancedMesh, InterleavedBufferAttribute, Mesh, Quaternion, ShaderLib, Vector3, type BufferGeometry, type IUniform, type Material, type WebGLProgramParametersWithUniforms, type WebGLRenderer } from "three";
import { deformPoint, POSE_FLOATS, PRESETS, TreeEngine, type CutAnswer, type CutRequest, type Family, type TreeOutput } from "telperion";
import type { CutPiece } from "./cut";
import { buildThreeTree, type TelperionThreeTree } from "./three";

/* A tree cut in its own meshes, with the worker's own code on this thread. The
 * pictures and the time are the browser's to show. Each answer is a task of its
 * own, as a worker's is. */
const running: { stopped?: boolean }[] = [];
/** What a break's finer faces wait for. */
const atOnce = Promise.resolve();
let finer = atOnce;
class SameThread {
  onmessage?: (event: { data: CutAnswer }) => void;
  stopped?: boolean;
  private readonly scope = { postMessage: (data: CutAnswer) => void ("faces" in data ? finer : atOnce).then(() => setTimeout(() => this.stopped || this.onmessage?.({ data }))) } as { postMessage(data: CutAnswer): void; onmessage(event: { data: CutRequest }): Promise<void> };
  private readonly started: Promise<unknown>;
  constructor(readonly url: URL) {
    running.push(this);
    vi.resetModules();
    vi.stubGlobal("self", this.scope);
    this.started = import("../../src/browser/cut");
  }
  postMessage(data: CutRequest) { void this.started.then(() => this.scope.onmessage({ data })); }
  terminate() { this.stopped = true; }
}
const family = (id: string, age: number): Family => ({ ...PRESETS.find(p => p.id === id)!, age });
const birch = family("silver-birch", 12), cherry = family("yoshino-cherry", 8);
/** One that bears prickles too. */
const prickly = structuredClone(cherry);
Object.assign(prickly.traits.form, { prickleDensity: 200, prickleLife: 40 });
/** A birch whose trunk has limbs beside it at breast height. */
const forked = { ...family("silver-birch", 20) };
forked.skeleton = { ...forked.skeleton, seed: 7 };
/** A pine whose every flower has become a cone. */
const pine = structuredClone(family("scots-pine", 12));
Object.assign(pine.bloom, {
  flowering: 1, florets: 1, rachis: 0, pedicel: 0.006, pedicelWidth: 0.001, lasts: 0.05, stagger: 0, fruitSet: 1, ovaryExpansion: 1, petals: 1,
  stamens: 64, petalody: 1, axisGrowth: 1, persistence: 1, fruitRipening: 0.6, fruitHang: 0.4, stamenLength: 0.018, stamenWidth: 0.017, open: 88,
  displayPhase: (pine.bloom.opens + 0.8) % 1,
});
const outputs = new Map<Family, TreeOutput>();
let engine: TreeEngine;
afterAll(() => engine.dispose());
beforeAll(async () => {
  engine = await TreeEngine.create();
  outputs.set(cherry, engine.build(cherry, { surface: true, foliage: true }));
  outputs.set(prickly, engine.build(prickly, { surface: true, foliage: true }));
  outputs.set(pine, engine.build(pine, { surface: true, foliage: true }));
  outputs.set(forked, engine.build(forked, { surface: true, foliage: true }));
  // The last one built: a tree sways only until its engine builds again.
  outputs.set(birch, engine.build(birch, { surface: true, foliage: true, motion: true }));
});
beforeEach(() => {
  running.length = 0;
  vi.stubGlobal("Worker", SameThread);
});
afterEach(() => vi.unstubAllGlobals());

const grown = (of: Family) => buildThreeTree(outputs.get(of)!, of, { maps: false });
const above = (y: number) => [{ point: [0, y, 0], normal: [0, -1, 0] }] as const;
const meshes = (of: TelperionThreeTree | CutPiece | CutPiece[]): Mesh[] => Array.isArray(of) ? of.flatMap(meshes)
  : of.children.filter(child => child instanceof Mesh);
const area = (geometry: BufferGeometry) => {
  const at = geometry.getAttribute("position").array, index = geometry.index?.array, count = index?.length ?? at.length / 3;
  let sum = 0;
  for (let k = 0; k < count; k += 3) {
    const [a, b, c] = [k, k + 1, k + 2].map(n => 3 * (index ? index[n] : n));
    const u = [0, 1, 2].map(d => at[b + d] - at[a + d]), v = [0, 1, 2].map(d => at[c + d] - at[a + d]);
    sum += Math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]) / 2;
  }
  return sum;
};
const wood = (of: TelperionThreeTree | CutPiece | CutPiece[]) => meshes(of).filter(m => m.name.startsWith("wood")).reduce((n, m) => n + area(m.geometry), 0);
const free = (...fell: CutPiece[][]) => { for (const piece of fell.flat()) piece.dispose(); };
/** Every placement drawn, as what tells it from the others. */
const placed = (of: TelperionThreeTree | CutPiece | CutPiece[], name: string) => meshes(of).filter(m => m.name === name).flatMap(mesh => {
  const { count, instanceMatrix, geometry } = mesh as InstancedMesh, shade = geometry.getAttribute("aShade"), limbs = geometry.getAttribute("aLimbId")?.array;
  return Array.from({ length: count }, (_, k) => [...instanceMatrix.array.subarray(16 * k, 16 * k + 16), ...[0, 1, 2, 3].map(c => shade.getComponent(k, c)), limbs?.[k]].join());
});
/** What a material hands its program. */
const uniforms = (material: Material) => {
  const shader = { ...ShaderLib.physical, uniforms: {} as Record<string, IUniform> };
  material.onBeforeCompile(shader as unknown as WebGLProgramParametersWithUniforms, {} as WebGLRenderer);
  return shader.uniforms;
};

it("parts the wood and the leaves between the tree and the piece, and loses none", async () => {
  for (const [of, names] of [[birch, ["foliage"]], [cherry, ["foliage", "flowers"]], [prickly, ["foliage", "flowers", "prickles"]]] as const) {
    const tree = grown(of), before = wood(tree), all = names.map(name => placed(tree, name).sort());
    expect(all.every(rows => rows.length > 0)).toBe(true);
    const pieces: CutPiece[][] = [];
    // The second goes through chunks the first one made, and leaves less than it takes.
    for (const y of [2.5, 1]) {
      const fell = await tree.cut(above(y));
      expect(fell.every(piece => piece.parent === tree)).toBe(true);
      pieces.push(fell);
      expect(meshes(tree).filter(m => m.name === "cut" && m.geometry.getAttribute("position").count > 3).length).toBe(1);
    }
    expect(Math.abs(wood(tree) + wood(pieces[0]) + wood(pieces[1]) - before)).toBeLessThan(1e-3 * before);
    expect(wood(tree)).toBeLessThan(0.5 * before);
    names.forEach((name, k) => {
      const now = [tree, ...pieces].flatMap(part => placed(part, name)).sort();
      expect(now.length).toBe(all[k].length);
      expect(now.every((row, n) => row === all[k][n]), name).toBe(true);
    });
    expect(await tree.cut(above(900))).toEqual([]);
    free(...pieces);
    tree.dispose();
  }
});

it("lets a cone fall with its stem, by the attributes it stood by", async () => {
  const tree = buildThreeTree(outputs.get(pine)!, pine, { maps: false, tsl: await import("three/tsl") });
  const flowers = (of: TelperionThreeTree | CutPiece[]) => meshes(of).filter(m => m.name === "flowers") as InstancedMesh[];
  await tree.ready;
  const before = placed(tree, "flowers").sort(), whole = flowers(tree)[0].geometry.attributes, turns = [whole.aFoot, whole.aTurn].map(a => a.array);
  const fell = await tree.cut(above(1.2)), all = [...flowers(tree), ...flowers(fell)];
  expect([tree, ...fell].flatMap(part => placed(part, "flowers")).sort()).toEqual(before);
  const named = all.filter(mesh => mesh.geometry.hasAttribute("aStem"));
  expect(named.length).toBeGreaterThan(0);
  for (const { geometry: { attributes }, instanceMatrix, count } of all) {
    // What a scale turns by is each vertex's, and no placement's.
    expect([attributes.aFoot, attributes.aTurn].every((a, k) => a.array.every((n, i) => n === turns[k][i]))).toBe(true);
    const buffers = new Set(Object.values(attributes).map(a => a instanceof InterleavedBufferAttribute ? a.data : a));
    // Its own colours are among them, and its matrices.
    expect(buffers.size).toBeLessThanOrEqual(8);
    expect(buffers.has(instanceMatrix as never)).toBe(true);
    for (let k = 0; k < count; k++) for (let c = 0; c < 3; c++) expect(attributes.aOrigin.getComponent(k, c)).toBe(instanceMatrix.array[16 * k + 12 + c]);
  }
  for (const { geometry: { attributes: { aOrigin, aStem } }, count } of named) for (let k = 0; k < count; k++)
    expect(aOrigin.getW(k)).toBe(Math.round(255 * aStem.getX(k)) + 256 * Math.round(255 * aStem.getY(k)));
  free(fell);
  tree.dispose();
});

it("waits for the cones before it cuts, though the maps could not be baked", async () => {
  let send = () => {};
  const late = new Promise<void>(done => { send = done; });
  vi.doMock("./cone", async original => { await late; return original(); });
  vi.stubGlobal("Worker", class extends SameThread {
    postMessage(data: CutRequest) {
      if (this.url.href.includes("bake")) setTimeout(() => this.onmessage?.({ data: { error: "no memory" } }));
      else super.postMessage(data);
    }
  });
  try {
    const tree = buildThreeTree(outputs.get(pine)!, pine), ready = expect(tree.ready).rejects.toThrow("no memory");
    let there = false;
    const cut = tree.cut(above(1.2)).then(fell => { there = true; return fell; });
    // Longer than it takes to hold the tree and to cut it.
    await new Promise(done => setTimeout(done, 800));
    expect(there).toBe(false);
    send();
    const fell = await cut, light = meshes(fell).find(mesh => mesh.name === "flowers" && mesh.geometry.hasAttribute("aStem"))!;
    await ready;
    const shader = { ...ShaderLib.physical, uniforms: {} as Record<string, IUniform> };
    (light.material as Material).onBeforeCompile(shader as unknown as WebGLProgramParametersWithUniforms, {} as WebGLRenderer);
    expect(shader.vertexShader).toContain("if (coneScale()) transformed");
    free(fell);
    tree.dispose();
  } finally { vi.doUnmock("./cone"); }
});

it("draws both parts from the tree's own vertices, freed with the last of them", async () => {
  const tree = grown(birch), whole = meshes(tree)[0].geometry, vertices = whole.getAttribute("position");
  const listed: boolean[] = [];
  const watch = (geometry: BufferGeometry) => geometry.addEventListener("dispose", () => listed.push(geometry.getAttribute("position") === vertices));
  watch(whole);
  const piece = await tree.cut(above(1));
  // Its own triangles went, and it listed no vertices then.
  expect(listed).toEqual([false]);
  const users = [...meshes(tree), ...meshes(piece)].filter(m => m.geometry.getAttribute("position") === vertices);
  expect(users.length).toBeGreaterThan(1);
  users.forEach(m => watch(m.geometry));
  free(piece);
  tree.dispose();
  expect(listed).toEqual([false, ...users.map((_, k) => k === users.length - 1)]);
  expect(meshes(piece)).toEqual([]);
});

it("takes the faces of an earlier cut along with the limbs they end", async () => {
  const tree = grown(birch), faces = (of: TelperionThreeTree | CutPiece[]) => meshes(of).filter(m => m.name === "cut" && m.geometry.index!.count > 3);
  const drawn = (of: TelperionThreeTree | CutPiece[]) => faces(of).reduce((n, m) => n + m.geometry.index!.count, 0);
  const highest = (mesh: Mesh) => { const at = mesh.geometry.getAttribute("position"); return Math.max(...Array.from(mesh.geometry.index!.array, v => at.getY(v))); };
  // A side of the crown, a bit of the top, and then the trunk below them.
  const side = await tree.cut([{ point: [0.25, 0, 0], normal: [-1, 0, 0] }]), before = drawn(tree);
  expect(before).toBeGreaterThan(3);
  const top = await tree.cut(above(2));
  expect(drawn(tree) + drawn(top)).toBeGreaterThan(before);
  const log = await tree.cut(above(0.6));
  // The stump's own, and those of the roots the first cut went through.
  expect(faces(tree).length).toBe(2);
  for (const face of faces(tree)) expect(highest(face)).toBeLessThan(0.7);
  expect(drawn(log)).toBeGreaterThan(faces(log)[0].geometry.index!.count);
  free(side, top, log);
  tree.dispose();
});

it("leaves the tree output as it is", async () => {
  const { foliage } = outputs.get(birch)!, limbs = foliage!.limbIds!.slice(), tree = grown(birch);
  await tree.cut(above(1));
  expect(foliage!.limbIds).toEqual(limbs);
  tree.dispose();
});

it("holds the piece in the pose it fell in, while the tree sways on", async () => {
  const tree = grown(birch), piece = await tree.cut(above(1));
  const [own, theirs] = [piece, tree].map(part => meshes(part).find(m => m.name.startsWith("wood"))!.material as Material);
  expect(own).not.toBe(theirs);
  // The same program with uniforms of its own.
  expect(own.customProgramCacheKey()).toBe(theirs.customProgramCacheKey());
  const poses = (material: Material) => uniforms(material).telperionPoses.value.image.data as Float32Array;
  expect(poses(own)).toEqual(poses(theirs));
  tree.setWind(1);
  for (let t = 0; t < 30; t++) tree.updateMotion(t / 10);
  expect(poses(own)).not.toEqual(poses(theirs));
  free(piece);
  tree.dispose();
});

it("draws a piece with the tree's own materials where every tree is at rest, and the lighter stems with its nodes", async () => {
  const tree = buildThreeTree(outputs.get(birch)!, birch, { maps: false, tsl: await import("three/tsl") }), pieces = await tree.cut(above(1));
  const leaves = (of: TelperionThreeTree | CutPiece[]) => meshes(of).filter(m => m.name === "foliage").map(m => m.material as Material & { positionNode?: object; normalNode?: object; stemRows?: object });
  const light = pieces.filter(piece => piece.twigs), [own] = leaves(tree);
  expect(new Set([...leaves(tree), ...leaves(pieces.filter(piece => !piece.twigs))]).size).toBe(1);
  expect(leaves(light).length).toBeGreaterThan(0);
  const [twin] = light.map(piece => piece.clone());
  // One program for all of them, each with the places of its own stems.
  const [one, other] = [leaves(light)[0], leaves([twin])[0]];
  expect([one.normalNode, other.positionNode, other.customProgramCacheKey()]).toEqual([own.normalNode, one.positionNode, one.customProgramCacheKey()]);
  expect(own.positionNode).toBeUndefined();
  expect(one.stemRows).not.toBe(other.stemRows);
  free(pieces, [twin]);
  tree.dispose();
});

it("cuts the same after the held tree was let go, and holds it once", async () => {
  const tree = grown(birch);
  await Promise.all([tree.prepareCut(), tree.prepareCut()]);
  expect(running.length).toBe(1);
  await tree.cut(above(3));
  await tree.releaseCut();
  expect(running[0].stopped).toBe(true);
  const before = wood(tree), piece = await tree.cut(above(1));
  expect(running.length).toBe(2);
  expect(Math.abs(wood(tree) + wood(piece) - before)).toBeLessThan(1e-3 * before);
  tree.dispose();
});

it("refuses by name what it cannot cut", async () => {
  const tree = grown(birch), clone = tree.clone();
  await expect(clone.cut(above(1))).rejects.toThrow("clone");
  await expect(tree.cut(above(1))).rejects.toThrow("clone");
  const other = buildThreeTree(outputs.get(birch)!, { ...birch, age: 6 }, { maps: false });
  await expect(other.cut(above(1))).rejects.toThrow("no longer grows this tree");
  const own = grown(birch);
  await expect(own.cut(above(1), "spoon" as "axe")).rejects.toThrow("a tool is");
  await expect(own.cut([])).rejects.toThrow("Cutting a tree failed");
  expect((await own.cut(above(1), "break")).length).toBeGreaterThan(0);
  for (const one of [clone, tree, other, own]) one.dispose();
});

it("refuses a tree whose family grows another by now, even one of as many vertices", async () => {
  const mine = structuredClone(birch), tree = buildThreeTree(outputs.get(birch)!, mine, { maps: false });
  mine.surface.flareRadius += 0.2;
  await expect(tree.cut(above(1))).rejects.toThrow("no longer grows this tree");
  mine.surface.flareRadius = birch.surface.flareRadius;
  expect((await tree.cut(above(1))).length).toBeGreaterThan(0);
  tree.dispose();
});

it("says when a break's finer faces are on both ends", async () => {
  let send = () => {};
  finer = new Promise(done => { send = done; });
  try {
    const tree = grown(birch), piece = await tree.cut(above(1), "break");
    const points = () => [tree, piece].map(part => Math.max(...meshes(part).filter(mesh => mesh.name === "cut").map(mesh => mesh.geometry.getAttribute("position").count)));
    const [stump, end] = points();
    send();
    await piece[0].ready;
    const [now, there] = points();
    expect(now).toBeGreaterThan(stump);
    expect(there).toBeGreaterThan(end);
    // Let go of before they are made, a piece says that they will not come.
    finer = new Promise(() => {});
    const log = await tree.cut(above(0.2), "break");
    await tree.releaseCut();
    await expect(log[0].ready).rejects.toThrow("released");
    finer = atOnce;
    // The stump is held again, bare of leaves as it is.
    expect(meshes(tree).some(mesh => mesh.name === "foliage")).toBe(false);
    const short = await tree.cut(above(0.1), "break");
    await short[0].ready;
    tree.dispose();
    // A clone from before they were there keeps the face it has, of one piece among several.
    finer = new Promise(done => { send = done; });
    const crown = grown(forked), pieces = await crown.cut(above(1.3), "break"), clone = pieces[0].clone();
    const face = (of: CutPiece) => meshes(of).find(mesh => mesh.name === "cut")!.geometry.getAttribute("position")?.count;
    const coarse = face(clone);
    expect(coarse).toBeGreaterThan(3);
    send();
    await pieces[0].ready;
    expect(face(pieces[0])).toBeGreaterThan(coarse);
    expect(face(clone)).toBe(coarse);
    free(pieces, [clone]);
    crown.dispose();
  } finally { finer = atOnce; }
});

it("draws every cut by the colours and light its family had when the tree was first held", async () => {
  const mine = structuredClone(birch), tree = buildThreeTree(outputs.get(birch)!, mine, { maps: false });
  await tree.prepareCut();
  /** The wood's sixteen numbers and the light over it, at the piece's own end. */
  const looks = async (y: number) => {
    const piece = await tree.cut(above(y)), face = meshes(piece).find(mesh => mesh.name === "cut")!;
    const { cut_rows, treeRows } = uniforms(face.material as Material);
    return [...(cut_rows.value.image.data as Float32Array).slice(0, 16), ...treeRows.value];
  };
  const first = await looks(3);
  expect(first[16]).toBe(birch.material.skyOcclusionStrength);
  mine.material.sapwoodRed /= 2;
  mine.material.skyOcclusionStrength /= 2;
  expect(await looks(2)).toEqual(first);
  await tree.releaseCut();
  expect(await looks(1)).toEqual(first);
  tree.dispose();
});

it("leaves a disposed tree empty, whenever its cut was asked for", async () => {
  // Before the held tree is there, and between the frames the new meshes come in.
  for (const under of ["asked", "parting"]) {
    const tree = grown(birch);
    if (under === "parting") await tree.prepareCut();
    const cut = tree.cut(above(2)), refused = expect(cut).rejects.toThrow(/disposed|released/);
    if (under === "parting") await vi.waitFor(() => expect(tree.children.some(child => child.name === "cut" && (child as Mesh).visible && (child as Mesh).geometry.getAttribute("position").count > 3)).toBe(true), { interval: 1 });
    tree.dispose();
    await refused;
    expect(tree.children).toEqual([]);
    await expect(tree.cut(above(1))).rejects.toThrow("disposed");
    expect(running.at(-1)?.stopped ?? true).toBe(true);
  }
});

it("holds a tree again that was let go of while it was being held", async () => {
  const tree = grown(birch), first = expect(tree.prepareCut()).rejects.toThrow("released");
  while (!running.length) await new Promise(done => setImmediate(done));
  await tree.releaseCut();
  await Promise.all([first, tree.prepareCut()]);
  expect(running.map(worker => !!worker.stopped)).toEqual([true, false]);
  const piece = await tree.cut(above(1));
  free(piece);
  tree.dispose();
  expect(tree.children).toEqual([]);
});

it("refuses to hold a tree that was let go of after the worker answered", async () => {
  let fetched!: () => void, asked = false;
  const gate = new Promise<void>(done => { fetched = done; });
  vi.doMock("./cut.generated", async original => {
    asked = true;
    await gate;
    return original();
  });
  try {
    const tree = grown(birch), first = expect(tree.prepareCut()).rejects.toThrow("released");
    // By then the worker has long said that it holds it.
    await vi.waitFor(() => expect(asked).toBe(true), 5000);
    await new Promise(done => setTimeout(done, 1500));
    await tree.releaseCut();
    fetched();
    await first;
    free(await tree.cut(above(1)));
    tree.dispose();
    expect(tree.children).toEqual([]);
  } finally {
    vi.doUnmock("./cut.generated");
  }
});

it("fetches the shader another kind of renderer lacks for a clone of what was left standing", async () => {
  const [tsl, { DRAWN }] = await Promise.all([import("three/tsl"), import("./light.webgpu")]);
  const tree = buildThreeTree(outputs.get(birch)!, birch, { maps: false, tsl });
  // As native WebGPU left it: its cuts have WGSL alone.
  DRAWN.set(meshes(tree).find(mesh => mesh.name.startsWith("wood"))!.material as Material, true);
  const pieces = await tree.cut(above(1));
  for (const piece of pieces) piece.removeFromParent();
  const face = meshes(tree.clone()).find(mesh => mesh.name === "cut")!, material = face.material as Material;
  expect(uniforms(material)).not.toHaveProperty("cut_rows");
  face.onBeforeRender({} as WebGLRenderer, null!, null!, face.geometry, material, null!);
  await vi.waitFor(() => expect(uniforms(material)).toHaveProperty("cut_rows"), 5000);
  free(pieces);
  tree.dispose();
});

interface Stem { bark: Vector3[]; face: Vector3[]; faces: number; feet: Vector3[] }
/** Each stem of a piece as it is drawn: where the points of its wood's and its
 * faces' triangles are, and the feet of its leaves. */
function stems(piece: CutPiece): Stem[] {
  const all = Array.from({ length: Math.max(piece.twigs, 1) }, (): Stem => ({ bark: [], face: [], faces: 0, feet: [] }));
  for (const mesh of meshes(piece)) {
    const { geometry } = mesh, name = geometry.getAttribute("aStem"), at = geometry.getAttribute("position"), { index } = geometry, ended = new Set<number>();
    const rows = piece.twigs ? uniforms(mesh.material as Material).stemRows.value.image.data as Float32Array : [0, 0, 0, 1, 0, 0, 0];
    const stem = (k: number) => piece.twigs ? name.getX(k) * 255 + name.getY(k) * 65280 : 0;
    const drawn = (point: Vector3, stem: number) => point.applyQuaternion(new Quaternion().fromArray(rows, 8 * stem)).add(new Vector3().fromArray(rows, 8 * stem + 4)).add(piece.position);
    if (mesh instanceof InstancedMesh) for (let k = 0; k < mesh.count; k++) all[stem(k)].feet.push(drawn(new Vector3().fromArray(mesh.instanceMatrix.array, 16 * k + 12), stem(k)));
    else for (let k = 0; k < (index?.count ?? at.count); k++) {
      const v = index?.getX(k) ?? k, point = drawn(new Vector3().fromBufferAttribute(at, v), stem(v));
      if (mesh.name === "cut") ended.add(stem(v));
      all[stem(v)][mesh.name === "cut" ? "face" : "bark"].push(point);
    }
    for (const k of ended) all[k].faces++;
  }
  return all;
}

it("hands over each stem by itself, the heaviest first, and the lighter ones in one last piece", async () => {
  for (const smallest of [undefined, 20, 0]) {
    const tree = grown(forked), before = wood(tree), leaves = placed(tree, "foliage").sort();
    const pieces = await tree.cut(above(1.3), "chainsaw", { smallest }), light = pieces.filter(piece => piece.twigs);
    expect(pieces.map(piece => piece.twigs)).toEqual(smallest === undefined ? [0, 0, 0, 1] : smallest ? [0, 3] : [0, 0, 0, 0]);
    expect(light.length ? light : [pieces[3]]).toEqual([pieces.at(-1)]);
    const own = pieces.slice(0, pieces.length - light.length).map(piece => piece.weight);
    expect(own).toEqual([...own].sort((a, b) => b - a));
    expect(own.slice(1).every(kg => kg >= (smallest ?? 1))).toBe(true);
    expect(Math.abs(wood(tree) + wood(pieces) - before)).toBeLessThan(1e-3 * before);
    expect([...placed(tree, "foliage"), ...placed(pieces, "foliage")].sort()).toEqual(leaves);
    // One face shows on each end, and each piece's own wood is round it.
    const all = pieces.flatMap(stems);
    for (const { bark, face, faces } of all) {
      expect(faces).toBe(1);
      expect(bark.length).toBeGreaterThan(0);
      for (const point of face.filter((_, k) => k % 500 === 0)) expect(bark.some(at => at.distanceTo(point) < 0.05)).toBe(true);
    }
    // The leaves of a stem are those whose feet are nearest to its bark, but
    // where two stems' twigs cross.
    for (const [own, { feet }] of all.entries()) {
      const some = feet.filter((_, k) => k % Math.ceil(feet.length / 40) === 0);
      const near = some.filter(foot => {
        const off = all.map(({ bark }) => bark.reduce((least, at) => Math.min(least, at.distanceTo(foot)), 9));
        return off[own] === Math.min(...off);
      });
      expect(near.length).toBeGreaterThan(0.9 * some.length);
    }
    free(pieces);
    tree.dispose();
  }
});

it("clones a piece, and a scene with cut trees in it", async () => {
  const tree = grown(forked), pieces = await tree.cut(above(1.3), "chainsaw", { smallest: 20 }), light = pieces[1];
  const scene = new Group().add(tree).clone(), [copy] = scene.children;
  expect(copy.children.length).toBe(tree.children.length);
  light.fall(0.2);
  const twin = light.clone();
  expect([twin.weight, twin.centre, twin.twigs]).toEqual([light.weight, light.centre, 3]);
  expect(meshes(twin).length).toBe(meshes(light).length);
  const lowest = (piece: CutPiece) => stems(piece).map(({ bark }) => bark.reduce((least, at) => Math.min(least, at.y), Infinity)), stood = lowest(light);
  expect(lowest(twin)).toEqual(stood);
  expect(twin.fall(0.1)).toBe(true);
  lowest(twin).forEach((y, k) => expect(y).toBeLessThan(stood[k]));
  expect(lowest(light)).toEqual(stood);
  // Its shadow falls with it.
  expect(uniforms(meshes(twin)[0].customDepthMaterial!).stemRows).toEqual(uniforms(meshes(twin)[0].material as Material).stemRows);
  twin.dispose();
  expect(meshes(light).every(mesh => mesh.geometry.getAttribute("position"))).toBe(true);
  tree.dispose();
});

it("lets a twig out of the wind's bend as it falls, and no other piece", async () => {
  // Built last, so that it sways.
  const tree = buildThreeTree(engine.build(forked, { surface: true, foliage: true, motion: true }), forked, { maps: false });
  tree.setWind(1);
  for (let t = 0; t < 60; t++) tree.updateMotion(t / 20);
  const [trunk, light] = await tree.cut(above(1.3), "chainsaw", { smallest: 1e6 });
  const drawn = (mesh: Mesh) => uniforms(mesh.material as Material).telperionPoses.value.image.data as Float32Array;
  /** How far off rest the limbs' far ends are drawn, at the most. */
  const off = (poses: Float32Array) => Math.max(...Array.from({ length: poses.length / POSE_FLOATS }, (_, limb) => {
    const at = POSE_FLOATS * limb, rest = [0, 1, 2].map(c => poses[at + c] + poses[at + 12 + c] / (poses[at + 3] || 1)) as [number, number, number];
    const moved = deformPoint(poses, limb, rest);
    return Math.hypot(...moved.map((v, c) => v - rest[c]));
  }));
  const [heavy, twig] = [trunk, light].map(part => drawn((part.children as Mesh[]).find(mesh => mesh.name.startsWith("wood"))!));
  const bent = off(heavy);
  expect(bent).toBeGreaterThan(0.01);
  expect(off(twig)).toBe(bent);
  // A clone that falls while its original stays is out of the wind too.
  const twin = light.clone();
  twin.fall(0.1);
  expect(off(twig)).toBeLessThan(0.8 * bent);
  expect(off(twig)).toBeGreaterThan(0.5 * bent);
  // Half-way the turns are turns still.
  for (let k = 8; k < twig.length; k += POSE_FLOATS) expect(Math.hypot(...twig.subarray(k, k + 4))).toBeCloseTo(1, 5);
  twin.fall(0.3);
  expect(off(twig)).toBeLessThan(1e-5);
  expect(off(heavy)).toBe(bent);
  free([trunk, light, twin]);
  tree.dispose();
});

it("lets the light stems fall to the ground, from where they stood", async () => {
  const tree = grown(forked), pieces = await tree.cut(above(1.3), "chainsaw", { smallest: 1e6, ground: { point: [0, -1, 0], normal: [0, 1, 0] } });
  const [trunk, light] = pieces, at = () => stems(light).map(({ bark }) => new Box3().setFromPoints(bark));
  expect([trunk.fall(1), trunk.position.length()]).toEqual([false, 0]);
  const stood = at();
  for (const box of stood) expect(box.min.y).toBeGreaterThan(0.5);
  expect(light.fall(0.2)).toBe(true);
  at().forEach((box, k) => expect(box.min.y).toBeLessThan(stood[k].min.y));
  let frames = 0;
  while (light.fall(1 / 60)) expect(frames++).toBeLessThan(1800);
  for (const box of at()) {
    expect(box.min.y).toBeLessThan(-0.9);
    expect(box.min.y).toBeGreaterThan(-1.5);
  }
  const lies = at();
  expect(light.fall(9)).toBe(false);
  expect(at()).toEqual(lies);
  free(pieces);
  expect(tree.children.some(child => pieces.includes(child as CutPiece))).toBe(false);
  tree.dispose();
});

it("frees a mesh before the vertices it shares with others", async () => {
  // WebGPURenderer frees them for all when it still knows the mesh (`free`).
  const tree = buildThreeTree(engine.build(forked, { surface: true, foliage: true }), forked, { maps: false }), gone = new Set<Mesh>();
  let shared = 0;
  const watch = (of: Mesh[]) => {
    for (const mesh of of) {
      (mesh as unknown as Material).addEventListener("dispose", () => gone.add(mesh));
      mesh.geometry.addEventListener("dispose", () => {
        if (Object.keys(mesh.geometry.attributes).length) return;
        shared++;
        expect(gone.has(mesh)).toBe(true);
      });
    }
  };
  watch(meshes(tree));
  const pieces = await tree.cut(above(1.3), "chainsaw", { smallest: 20 });
  expect(shared).toBeGreaterThan(0);
  const lost = shared;
  watch(meshes(pieces));
  for (const piece of pieces) piece.dispose();
  expect(shared).toBeGreaterThan(lost);
  tree.dispose();
});

it("frees all that a cut made with the last of its pieces, and the rest with the tree", async () => {
  /** What of `meshes` a renderer holds: whatever says when it goes. */
  const alive = new Map<object, string>();
  const watch = (of: Mesh[]) => {
    for (const mesh of of) for (const own of [mesh, mesh.geometry, mesh.material as Material, mesh.customDepthMaterial, mesh.customDistanceMaterial, ...Object.values(uniforms(mesh.material as Material)).map(({ value }) => value)]) {
      if (!own || typeof own !== "object" || !("addEventListener" in own) || own === mesh && !(mesh instanceof InstancedMesh) || alive.has(own)) continue;
      alive.set(own, mesh.name);
      (own as Material).addEventListener("dispose", () => alive.delete(own));
    }
  };
  const tree = buildThreeTree(engine.build(forked, { surface: true, foliage: true, motion: true }), forked, { maps: false });
  watch(meshes(tree));
  const had = new Set(alive.keys());
  const pieces = await tree.cut(above(1.3), "break", { smallest: 20 });
  await pieces[0].ready;
  watch(meshes(tree));
  const stump = new Set(alive.keys());
  watch(meshes(pieces));
  expect(alive.size).toBeGreaterThan(stump.size);
  const [first, ...others] = pieces;
  others.forEach(piece => piece.dispose());
  first.dispose();
  // The tree still draws with all it had, but for the meshes that fell whole.
  expect([...alive.keys()].filter(own => !stump.has(own)).map(own => alive.get(own))).toEqual([]);
  expect([...had].some(own => alive.has(own))).toBe(true);
  tree.dispose();
  expect([...alive.values()]).toEqual([]);
});
