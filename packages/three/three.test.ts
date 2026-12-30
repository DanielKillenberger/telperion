import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { Box3, DoubleSide, InstancedMesh, Mesh, Scene, ShaderLib, type BufferGeometry, type Material, type MeshStandardMaterial, type WebGLProgramParametersWithUniforms, type WebGLRenderer } from "three";
import { LEAF_WORDS, leafKey, leafWords, PRESETS, TreeEngine, TWO_TREES, decodeNormals, type Bounds, type Family, type TreeOutput, type TreePreset } from "telperion";
import { counted, vary, woodColours } from "./colour";
import { bladed } from "./leaf";
import { KIND } from "./light";
import { buildThreeTree, outline, TelperionThreeTree } from "./three";

/* Every shipped preset through the public engine and the adapter: the wood,
 * the leaves and, where the tree flowers, the flowers, then their disposal. */
let engine: TreeEngine;
beforeAll(async () => { engine = await TreeEngine.create(); });
afterAll(() => engine.dispose());

/** The presets whose family row lobes or serrates the leaf's margin. */
const CUT = new Set(["oregon-white-oak", "japanese-maple", "european-beech", "silver-birch", "weeping-willow"]);
const FLOWERING = new Set([...TWO_TREES.map(tree => tree.id), "yoshino-cherry"]);

function parts(tree: TelperionThreeTree): { wood: Mesh[]; foliage?: InstancedMesh; flowers?: InstancedMesh } {
  const meshes = tree.children as Mesh[];
  return {
    wood: meshes.filter(m => m.name.startsWith("wood ")),
    foliage: meshes.find(m => m.name === "foliage") as InstancedMesh | undefined,
    flowers: meshes.find(m => m.name === "flowers") as InstancedMesh | undefined,
  };
}

/** Records each dispose event on every geometry, material and instance buffer the tree holds. */
function watchDisposal(tree: TelperionThreeTree): Map<object, number> {
  const fired = new Map<object, number>();
  const watch = (target: { addEventListener(type: "dispose", fn: () => void): void }) => {
    if (fired.has(target)) return;
    fired.set(target, 0);
    target.addEventListener("dispose", () => fired.set(target, fired.get(target)! + 1));
  };
  watch(tree);
  for (const mesh of tree.children as Mesh[]) {
    watch(mesh.geometry as BufferGeometry);
    watch(mesh.material as Material);
    const { map } = mesh.material as MeshStandardMaterial;
    if (map) watch(map);
    if (mesh instanceof InstancedMesh) {
      watch(mesh.instanceMatrix);
      if (mesh.instanceColor) watch(mesh.instanceColor);
    }
  }
  return fired;
}

/** The same numbers in the same order. `toEqual` takes half a minute over a tree's. */
function same(a: ArrayLike<number>, b: ArrayLike<number>): void {
  expect(a.length).toBe(b.length);
  for (let i = 0; i < a.length; i++) if (!Object.is(a[i], b[i])) expect(a[i], `number ${i}`).toBe(b[i]);
}

const contains = (box: Box3, b: Bounds) =>
  [0, 1, 2].every(k => box.min.getComponent(k) <= b.min[k] + 1e-4 && box.max.getComponent(k) >= b.max[k] - 1e-4);

describe.each(PRESETS.map(preset => [preset.id, preset] as const))("%s", (id: string, preset: TreePreset) => {
  it("converts to valid wood, leaves and flowers and disposes all of it", () => {
    const output = engine.build(preset, { surface: true, foliage: true });
    engine.release();
    const tree = buildThreeTree(output, preset);
    const { wood, foliage, flowers } = parts(tree);
    const m = preset.material;

    expect(wood.length).toBe(output.surface!.chunks.length);
    expect(wood.length).toBeGreaterThan(0);
    wood.forEach((mesh, k) => {
      const chunk = output.surface!.chunks[k], geometry = mesh.geometry;
      const vertices = geometry.getAttribute("position").count;
      expect(vertices).toBe(chunk.positions.length / 3);
      expect(vertices).toBeLessThanOrEqual(65536);
      expect(geometry.index!.array).toBeInstanceOf(chunk.indices.includes(0xffff) ? Uint32Array : Uint16Array);
      same(geometry.index!.array, chunk.indices);
      expect(geometry.index!.count % 3).toBe(0);
      expect(geometry.index!.array.every(i => i < vertices)).toBe(true);
      expect((geometry.getAttribute("position").array as Float32Array).every(Number.isFinite)).toBe(true);
      const normals = geometry.getAttribute("normal").array as Float32Array;
      same(normals, decodeNormals(chunk.normals));
      let worst = 0;
      for (let v = 0; v < vertices; v++) worst = Math.max(worst, Math.abs(Math.hypot(normals[v * 3], normals[v * 3 + 1], normals[v * 3 + 2]) - 1));
      expect(worst).toBeLessThan(1e-4);
      const bark = mesh.material as MeshStandardMaterial;
      expect(bark).toBe(wood[0].material);
      expect(bark.vertexColors).toBe(true);
      const shade = geometry.getAttribute("aShade"), last = vertices - 1;
      expect([shade.count, shade.array[1], shade.array[4 * last + 1]]).toEqual([vertices, KIND.wood, KIND.wood]);
      expect(shade.array[4 * last]).toBe(255 - chunk.skyVisibility[last]);
      same(geometry.getAttribute("color").array, woodColours(chunk.barkAges,
        [m.barkRed, m.barkGreen, m.barkBlue], [m.matureRed, m.matureGreen, m.matureBlue], [m.shootRed, m.shootGreen, m.shootBlue]));
      expect(bark.roughness).toBe(m.barkRoughness);
      expect(geometry.getAttribute("aBark").array).toBe(chunk.barkChart);
    });

    expect(foliage).toBeDefined();
    expect(foliage!.count).toBe(output.foliage!.leaves.length / LEAF_WORDS);
    expect(foliage!.count).toBeGreaterThan(0);
    checkPlacements(foliage!, 1 - m.cuticleGloss, KIND.leaf, output.foliage!.skyVisibility, i => leafKey(leafWords(output.foliage!.leaves, i)));
    checkOutline(foliage!, output.foliage!, CUT.has(id));
    same(foliage!.geometry.getAttribute("aAlong").array, bladed(output.foliage!.coords, output.foliage!.indices, output.foliage!.blades));

    expect(Boolean(output.organ)).toBe(FLOWERING.has(id));
    expect(Boolean(flowers)).toBe(Boolean(output.organ));
    if (flowers) {
      expect(flowers.count).toBe(output.organ!.leaves.length / LEAF_WORDS);
      expect(flowers.count).toBeGreaterThan(0);
      checkPlacements(flowers, 1 - m.cuticleGloss, KIND.flower, output.organ!.skyVisibility);
      same(flowers.geometry.getAttribute("aAlong").array, output.organ!.coords);
    }

    const box = new Box3().setFromObject(tree);
    expect(box.isEmpty()).toBe(false);
    expect([...box.min.toArray(), ...box.max.toArray()].every(Number.isFinite)).toBe(true);
    expect(contains(box, output.surface!.bounds!)).toBe(true);

    const fired = watchDisposal(tree);
    tree.dispose();
    expect([...fired.values()].every(n => n === 1)).toBe(true);
    expect(tree.children).toHaveLength(0);
    tree.dispose();
    expect([...fired.values()].every(n => n === 1)).toBe(true);
  });
});

/** A cut leaf draws the core's mesh as it is, through the mask alone. */
function checkOutline(mesh: InstancedMesh, foliage: NonNullable<TreeOutput["foliage"]>, cut: boolean): void {
  const { map, alphaTest } = mesh.material as MeshStandardMaterial;
  expect([...mesh.geometry.index!.array]).toEqual([...foliage.indices]);
  expect([Boolean(foliage.mask), Boolean(map), mesh.geometry.hasAttribute("uv"), alphaTest]).toEqual([cut, cut, cut, cut ? 0.5 : 0]);
  if (!cut) return;
  const { edge, texels, uv } = foliage.mask!;
  // Its smaller copies are ours, each texel the mean of four, or three.js' rounding decides whether a maple shows.
  const sizes = Array.from({ length: Math.log2(edge) + 1 }, (_, k) => edge >> k), held = map!.mipmaps as unknown as { data: Uint8Array; width: number }[];
  expect([map!.generateMipmaps, held.map(m => m.width)]).toEqual([false, sizes]);
  const shown = held.map(({ data, width }) => data.reduce((sum, v, i) => i % 4 === 3 ? sum + v : sum, 0) / width ** 2);
  for (const share of shown) expect(Math.abs(share - shown[0])).toBeLessThan(2);
  expect(map!.image).toMatchObject({ width: edge, height: edge, data: texels });
  expect(uv.every(c => c >= 0 && c <= 1)).toBe(true);
  // Every vertex's own coordinate: along the blade, and across it from the left margin.
  expect(uv).toEqual(foliage.coords.map((c, i) => i % 2 ? 0.5 + 0.5 * c : c));
  // White everywhere, so a map never tints the leaf; both sides of the cut present.
  expect(texels.every((t, i) => i % 4 === 3 || t === 255)).toBe(true);
  const kept = texels.filter((t, i) => i % 4 === 3 && t >= 128).length / (edge * edge);
  expect(kept).toBeGreaterThan(0.2);
  expect(kept).toBeLessThan(0.95);
}

function checkPlacements(mesh: InstancedMesh, roughness: number, kind: number, sky: Uint8Array, seed = counted): void {
  const shade = mesh.geometry.getAttribute("aShade");
  expect(shade).toMatchObject({ count: mesh.count, itemSize: 4, normalized: true, isInstancedBufferAttribute: true });
  const drawn = (i: number) => vary(seed(i)).map(draw => Math.round(255 * draw));
  expect([...shade.array.slice(0, 8)]).toEqual([255 - sky[0], kind, ...drawn(0), 255 - sky[1], kind, ...drawn(1)]);
  const material = mesh.material as MeshStandardMaterial;
  expect(material.side).toBe(2); // THREE.DoubleSide
  expect(material.roughness).toBeCloseTo(roughness, 12);
  const matrices = mesh.instanceMatrix.array as Float32Array;
  expect(matrices.length).toBe(mesh.count * 16);
  expect(matrices.every(Number.isFinite)).toBe(true);
  // Developing flowers move the petal colours onto their geometry.
  const colours = (mesh.instanceColor ?? mesh.geometry.getAttribute("aPetal")).array as Float32Array;
  expect(colours.length).toBe(mesh.count * 3);
  expect(colours.every(c => c >= 0 && c <= 1)).toBe(true);
  expect(mesh.geometry.getAttribute("normal").count).toBe(mesh.geometry.getAttribute("position").count);
  expect(mesh.boundingBox!.isEmpty()).toBe(false);
}

it("numbers the blades of a placement by the vertices they share", () => {
  const along = bladed(new Float32Array(14).fill(0.5), [0, 1, 2, 2, 1, 3, 5, 4, 6]);
  expect(Array.from({ length: 7 }, (_, v) => along[3 * v + 2])).toEqual([0, 0, 0, 0, 1, 1, 1]);
});

it("still shows a leaf that fills less than half its square where it is one texel", () => {
  const edge = 8, texels = new Uint8Array(4 * edge * edge).fill(255);
  for (let i = 0; i < edge * edge; i++) texels[4 * i + 3] = i % edge < 3 ? 255 : 0;
  const alpha = (outline({ edge, texels, uv: new Float32Array(6) }).mipmaps as unknown as { data: Uint8Array }[]).map(m => [...m.data].filter((_, i) => i % 4 === 3));
  // Three columns of eight: only the last copy, which the mean of 96 would hide, is raised to the cut.
  expect([alpha[1].slice(0, 4), alpha[2], alpha[3]]).toEqual([[255, 128, 0, 0], [192, 0, 192, 0], [128]]);
});

it("starts each tree's bark where its seed puts it", () => {
  const willow = PRESETS.find(p => p.id === "weeping-willow")!;
  const [one, two, again] = [1, 2, 1].map(seed => {
    const { diagnostics } = engine.build({ ...willow, skeleton: { ...willow.skeleton, seed }, age: 3 }, { surface: true });
    engine.release();
    return diagnostics.barkPlace;
  });
  expect(again).toEqual(one);
  expect(two).not.toEqual(one);
});

describe("buildThreeTree refuses what it cannot draw", () => {
  const family = PRESETS[0] as Family;
  const chunk = () => ({
    positions: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]),
    normals: new Int16Array(6),
    indices: new Uint16Array([0, 1, 2]),
    skyVisibility: new Uint8Array(3),
    barkAges: new Uint8Array(6),
    barkChart: new Uint16Array(12),
  });
  const wood = (c = chunk()): TreeOutput => ({ surface: { chunks: [c], bounds: null }, maps: { bark: [], leaf: null, margin: 0, marks: null }, diagnostics: {} as TreeOutput["diagnostics"] });
  const leaves = (reference: { min: [number, number, number]; extent: [number, number, number] } | null): TreeOutput => ({
    foliage: {
      positions: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]), coords: new Float32Array(6), indices: new Uint32Array([0, 1, 2]),
      leaves: new Uint32Array(LEAF_WORDS * 2), reference, mask: null, anatomy: null, bounds: null, skyVisibility: new Uint8Array(2),
    },
    maps: { bark: [], leaf: null, margin: 0, marks: null },
    diagnostics: {} as TreeOutput["diagnostics"],
  });

  it("draws the coarsest level of a leaf that strays no farther than asked", () => {
    const output = leaves({ min: [0, 0, 0], extent: [1, 1, 1] });
    output.foliage!.levels = [0.1, 0.01, 0].map((error, k) => ({ error, indices: new Uint32Array([k, 1, 2]) }));
    // One leaf at its own size and one at twice it, which strays twice as far.
    output.foliage!.leaves.set([0, 0, 0x3c00 << 16, 0, 0, 0x4000 << 16]);
    const first = (error?: number) => {
      const tree = buildThreeTree(output, family, { error }), index = (tree.children[0] as InstancedMesh).geometry.index!.array[0];
      tree.dispose();
      return index;
    };
    expect([undefined, 0.019, 0.02, 0.1, 0.2].map(first)).toEqual([0, 2, 1, 1, 0]);
  });

  it("keeps the rachis of a flower's finest mesh beside a coarser level", () => {
    const family = { ...TWO_TREES.find(p => p.id === "laurelin")!, age: 14 }, output = engine.build(family, { foliage: true });
    const { indices, levels } = output.organ!, coarse = levels!.find(l => l.error < 1)!, finest = levels!.at(-1)!;
    const rachis = [...indices.subarray(finest.indices.length)];
    expect(rachis.length).toBeGreaterThan(0);
    const tree = buildThreeTree(output, family, { error: 1 });
    expect([...parts(tree).flowers!.geometry.index!.array]).toEqual([...coarse.indices, ...rachis]);
    tree.dispose();
  });

  it("builds the smallest valid inputs", () => {
    buildThreeTree(wood(), family).dispose();
    buildThreeTree(leaves({ min: [0, 0, 0], extent: [1, 1, 1] }), family).dispose();
  });

  it("keeps a chunk's last vertex drawable where its index is WebGL2's restart value", () => {
    const vertices = 65536;
    const big = { positions: new Float32Array(vertices * 3), normals: new Int16Array(vertices * 2), indices: new Uint16Array([0, 1, 0xffff]), skyVisibility: new Uint8Array(vertices), barkAges: new Uint8Array(vertices * 2), barkChart: new Uint16Array(vertices * 4) };
    const tree = buildThreeTree(wood(big), family);
    const index = (tree.children[0] as Mesh).geometry.index!.array;
    expect(index).toBeInstanceOf(Uint32Array);
    expect([...index]).toEqual([0, 1, 65535]);
    tree.dispose();
    const small = buildThreeTree(wood(), family);
    expect((small.children[0] as Mesh).geometry.index!.array).toBeInstanceOf(Uint16Array);
    small.dispose();
  });

  it("clones, alone and inside a scene; a clone frees only the instance buffers copied for it", () => {
    const tree = buildThreeTree({ ...wood(), foliage: leaves({ min: [0, 0, 0], extent: [1, 1, 1] }).foliage }, family);
    const copy = tree.clone();
    expect(copy).toBeInstanceOf(TelperionThreeTree);
    expect(copy.children.map(c => c.name)).toEqual(tree.children.map(c => c.name));
    expect(new Scene().add(tree).clone().children[0]).toBeInstanceOf(TelperionThreeTree);
    const leaf = copy.children[1] as InstancedMesh, source = tree.children[1] as InstancedMesh;
    expect(leaf.geometry).toBe(source.geometry);
    expect(leaf.instanceColor).not.toBe(source.instanceColor);
    const copied = watchDisposal(copy), owned = watchDisposal(tree);
    copy.dispose();
    expect(copied.get(leaf.geometry)).toBe(0);
    expect(copied.get(leaf.material as Material)).toBe(0);
    expect(copied.get(leaf.instanceMatrix)).toBe(1);
    expect(copied.get(leaf.instanceColor!)).toBe(1);
    expect(copy.children).toHaveLength(0);
    tree.dispose();
    expect([...owned.values()].every(n => n === 1)).toBe(true);
  });

  it("copied onto a built tree, frees each of its own buffers once and detaches every mesh", () => {
    const source = buildThreeTree(leaves({ min: [0, 0, 0], extent: [1, 1, 1] }), family);
    const target = buildThreeTree(leaves({ min: [0, 0, 0], extent: [1, 1, 1] }), family);
    const own = watchDisposal(target);
    target.copy(source);
    expect(target.children).toHaveLength(2);
    target.dispose();
    expect([...own.values()].every(n => n === 1)).toBe(true);
    expect(target.children).toHaveLength(0);
    source.dispose();
  });

  it("names an output with neither wood nor leaves", () => {
    expect(() => buildThreeTree({ diagnostics: {} as TreeOutput["diagnostics"] }, family)).toThrow("neither a surface nor foliage");
  });

  it("names a chunk whose buffers disagree or whose index runs past its vertices", () => {
    expect(() => buildThreeTree(wood({ ...chunk(), normals: new Int16Array(4) }), family)).toThrow("Wood chunk 0 is malformed: 9 position floats, 4 normal codes, 6 bark ages and 12 places on the bark");
    expect(() => buildThreeTree(wood({ ...chunk(), barkAges: new Uint8Array(2) }), family)).toThrow("2 bark ages");
    expect(() => buildThreeTree(wood({ ...chunk(), positions: new Float32Array(8), normals: new Int16Array(6) }), family)).toThrow("Wood chunk 0 is malformed");
    expect(() => buildThreeTree(wood({ ...chunk(), indices: new Uint16Array([0, 1, 3]) }), family)).toThrow("index 3 is past its 3 vertices");
    expect(() => buildThreeTree(wood({ ...chunk(), indices: new Uint16Array([0, 1]) }), family)).toThrow("not whole triangles");
  });

  it("draws every part of a tree meant to be merged with one material that finds what it reads on each", () => {
    const foliage = leaves({ min: [0, 0, 0], extent: [1, 1, 1] }).foliage!;
    foliage.mask = { edge: 2, texels: new Uint8Array(16), uv: new Float32Array([0, 0, 1, 0, 0, 1]) };
    foliage.mask.texels[11] = 255;
    const tree = buildThreeTree({ ...wood(), foliage }, family, { merged: true }), [bark, leaf] = tree.children as Mesh[];
    expect(bark.material).toBe(leaf.material);
    expect(bark.material).toMatchObject({ side: DoubleSide, vertexColors: true, alphaTest: 0.5 });
    // The wood stands on the outline's one opaque texel, so it is never cut.
    expect([...bark.geometry.getAttribute("uv").array]).toEqual([0.25, 0.75, 0.25, 0.75, 0.25, 0.75]);
    expect(leaf.geometry.getAttribute("uv").array).toBe(foliage.mask.uv);
    expect([...leaf.geometry.getAttribute("color").array]).toEqual(Array(9).fill(65535));
    tree.dispose();
  });

  it("names leaves whose places on the blade are of another mesh", () => {
    const output = leaves({ min: [0, 0, 0], extent: [1, 1, 1] });
    output.foliage!.coords = new Float32Array(4);
    expect(() => buildThreeTree(output, family)).toThrow("The leaves' mesh is malformed: 4 coordinates for 9 position floats");
  });

  it("names leaves with no reference box", () => {
    expect(() => buildThreeTree(leaves(null), family)).toThrow("The foliage has 2 placements and no reference box");
  });

  it("names a leaf mask that is not its square or is of another mesh", () => {
    const output = leaves({ min: [0, 0, 0], extent: [1, 1, 1] });
    output.foliage!.mask = { edge: 2, texels: new Uint8Array(12), uv: new Float32Array(6) };
    expect(() => buildThreeTree(output, family)).toThrow("The leaf mask is malformed");
    output.foliage!.mask = { edge: 2, texels: new Uint8Array(16), uv: new Float32Array(4) };
    expect(() => buildThreeTree(output, family)).toThrow("The leaf mask is malformed");
    output.foliage!.mask.uv = new Float32Array(6);
    buildThreeTree(output, family).dispose();
  });

  it("names a material row that is not a number", () => {
    const broken = structuredClone(family);
    broken.material.hueRangeHigh = Number.NaN;
    expect(() => buildThreeTree(wood(), broken)).toThrow("Family material row hueRangeHigh is not a finite number");
  });
});

it("leaves the mask out of a build that declines it", () => {
  const family = structuredClone(PRESETS.find(p => p.id === "oregon-white-oak")!);
  family.age = 4;
  expect(engine.build(family, { foliage: true, mask: false }).foliage!.mask).toBeNull();
  expect(engine.build(family, { foliage: true }).foliage!.mask!.edge).toBe(512);
  engine.release();
});

it("gives a moving tree's cut leaves shadow materials of their own", () => {
  const family = structuredClone(PRESETS.find(p => p.id === "oregon-white-oak")!);
  family.age = 8;
  const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true, motion: true }), family);
  engine.release();
  const { wood, foliage } = parts(tree);
  expect(foliage!.customDepthMaterial).toBeDefined();
  expect(foliage!.customDepthMaterial).not.toBe(wood[0].customDepthMaterial);
  expect(foliage!.customDistanceMaterial).not.toBe(wood[0].customDistanceMaterial);
  tree.dispose();
});

/** What `material` makes of Three.js's own standard shader. */
function compiled(material: Material): WebGLProgramParametersWithUniforms {
  const { vertexShader, fragmentShader } = ShaderLib.physical;
  const shader = { uniforms: {}, vertexShader, fragmentShader } as WebGLProgramParametersWithUniforms;
  material.onBeforeCompile(shader, {} as WebGLRenderer);
  return shader;
}

it("lays the stalks of flowers once their file has come, on every flower but a merged tree's", async () => {
  const laurelin = { ...TWO_TREES.find(p => p.id === "laurelin")!, age: 14 }, output = engine.build(laurelin, { foliage: true });
  const { leaves, stalks } = output.organ!, count = leaves.length / LEAF_WORDS;
  const hangs = Array.from({ length: count }, (_, i) => leaves[LEAF_WORDS * i + 2] >>> 31 === 1);
  expect(hangs).toContain(true);
  const tree = buildThreeTree(output, laurelin), { flowers } = parts(tree), skin = flowers!.material as MeshStandardMaterial;
  const { aShade } = flowers!.geometry.attributes;
  expect(hangs.map((_, i) => aShade.array[4 * i + 1])).toEqual(hangs.map(own => own ? KIND.rachis : KIND.flower));
  expect(compiled(skin).vertexShader).not.toContain("tree_stalk(");
  const [plain, version] = [skin.customProgramCacheKey(), skin.version];
  await tree.ready;
  expect(skin.version).toBeGreaterThan(version);
  expect(skin.customProgramCacheKey()).not.toBe(plain);
  const { vertexShader, fragmentShader, uniforms } = compiled(skin);
  expect(vertexShader).toContain("stalkLaid = tree_stalk(aAlong.xy, instanceMatrix, vec2(0.0, 1.0), stalkRows, stalkLoad);");
  expect(fragmentShader).toContain("stalkCup : stalkColour");
  // A stalk returns a leaf's green among its flowers, not a petal's colour.
  expect(fragmentShader).toContain("treeKind = 1.0;");
  expect(fragmentShader).toContain("tree_ambient(treeKind,");
  expect(uniforms.stalkRows.value.toArray()).toEqual(stalks!.rows);
  expect(uniforms.stalkColour.value.toArray()).toEqual(stalks!.colours[0]);
  tree.dispose();
  // Nothing lays a stalk here, so a rachis draws nothing: not a flower either.
  for (const options of [{ merged: true }, { crownLight: false }]) {
    const other = buildThreeTree(output, laurelin, options), { array } = parts(other).flowers!.instanceMatrix;
    await other.ready;
    expect(hangs.map((_, i) => array[16 * i] ** 2 + array[16 * i + 1] ** 2 + array[16 * i + 2] ** 2 > 0)).toEqual(hangs.map(own => !own));
    other.dispose();
  }
});

/** A pine whose every flower has become a cone. */
function coned(year: number): Family {
  const family = structuredClone(PRESETS.find(p => p.id === "scots-pine")!);
  family.age = 12;
  const bloom = Object.assign(family.bloom, {
    flowering: 1, florets: 1, rachis: 0, pedicel: 0.006, pedicelWidth: 0.001, lasts: 0.05, stagger: 0, fruitSet: 1, ovaryExpansion: 1, petals: 1,
    stamens: 64, petalody: 1, axisGrowth: 1, persistence: 1, fruitRipening: 0.6, fruitHang: 0.4, stamenLength: 0.018, stamenWidth: 0.017, open: 88,
  });
  bloom.displayPhase = (bloom.opens + year) % 1;
  return family;
}

it("turns a cone's scales about their feet, within the sixteen attributes a mesh may have", async () => {
  const family = coned(0.8), output = engine.build(family, { foliage: true, motion: true });
  const { hinges, scales, positions, development } = output.organ!;
  expect(hinges!.length).toBe(2 * positions.length);
  expect(scales!.length).toBe(2 * development!.length);
  const tree = buildThreeTree(output, family), flowers = parts(tree).flowers!, { aFoot, aTurn, aPetal } = flowers.geometry.attributes;
  await tree.ready;
  const turning = Array.from({ length: aTurn.count }, (_, i) => Math.hypot(aTurn.getX(i), aTurn.getY(i), aTurn.getZ(i)));
  expect(turning.some(angle => angle > 0.5)).toBe(true);
  // A vertex is the body's or a scale's, never both.
  expect(turning.some((angle, i) => angle > 0 && aFoot.getW(i))).toBe(false);
  expect([aPetal.getW(0) % 256, Math.floor(aPetal.getW(0) / 256)]).toEqual([...scales!.subarray(0, 2)]);
  for (const material of [flowers.material as Material, flowers.customDepthMaterial!, flowers.customDistanceMaterial!]) {
    const { vertexShader } = compiled(material);
    expect(vertexShader).toContain("tree_shut(position - aFoot.xyz");
    const asked = new Map([...vertexShader.matchAll(/^\s*attribute \w+ ([^;]+);/gm)].flatMap(([, names]) => names.split(/,\s*/).map(name => [name, 1] as const)));
    // Position, normal and the four columns of the instance come from Three.js.
    expect(asked.size + 6).toBeLessThanOrEqual(16);
  }
  const { vertexShader, fragmentShader } = compiled(flowers.material as Material);
  expect(vertexShader).toContain("tree_cone_stalk(aAlong.xy, instanceMatrix, aStage.w, stalkRows)");
  expect(fragmentShader).toContain("tree_scale(fruitColour, fruitRgb,");
  tree.dispose();
});

it("gives every file of shader text names of its own, since one shader may hold several", async () => {
  const files = await Promise.all([import("./light.generated"), import("./bark-wgsl.generated"), import("./stalk.generated"), import("./cone.generated"), import("./cut-wgsl.generated")]);
  const texts = files.flatMap(file => Object.values(file).filter(text => /\bfn /.test(text)));
  expect(texts.length).toBe(files.length);
  const names = texts.flatMap(text => [...new Set([...text.matchAll(/\b(?:fn |struct |const |var<private> ?)(\w+)/g)].map(([, name]) => name))]);
  expect(names.filter((name, i) => names.indexOf(name) !== i)).toEqual([]);
});

it("develops ripe skin in the same Three.js instanced flower and shadow draw", async () => {
  const family = structuredClone(PRESETS.find(p => p.id === "yoshino-cherry")!);
  family.age = 12;
  Object.assign(family.bloom, { fruitSet: 1, seasonAdvance: 0.55, rachis: 0 });
  const output = engine.build(family, { foliage: true, motion: true });
  const tree = buildThreeTree(output, family);
  const { flowers } = parts(tree);
  expect(flowers!.count).toBe(output.organ!.development!.length);
  const stage = flowers!.geometry.getAttribute("aStage");
  expect([stage.getX(0), stage.getY(0)]).toEqual([0, 1]);
  expect(stage.getZ(0)).toBeCloseTo(((output.organ!.development![0] >>> 16) & 255) / 255);
  expect(stage.getW(0)).toBeCloseTo((output.organ!.development![0] >>> 24) / 255);
  // A program Three.js compiled before the stalks' file came must not serve after it.
  const early = (flowers!.material as Material).customProgramCacheKey();
  await tree.ready;
  expect((flowers!.material as Material).customProgramCacheKey()).not.toBe(early);
  expect(compiled(flowers!.material as Material).vertexShader).toContain("tree_stalk(aAlong.xy, instanceMatrix, aStage.yw,");
  expect(flowers!.morphTexture).toBeNull();
  const draw = flowers!.onBeforeRender as unknown as (renderer: object) => void;
  expect(() => draw({ isWebGPURenderer: true })).toThrow("buildThreeTree(output, family, { tsl })");
  expect(() => draw({ isWebGLRenderer: true })).not.toThrow();
  // A moving tree's programs are its own, in the picture and in the shadow, before and after.
  const still = buildThreeTree({ ...output, motion: undefined }, family), resting = parts(still).flowers!;
  const keys = (mesh: InstancedMesh) => [mesh.material as Material, mesh.customDepthMaterial!, mesh.customDistanceMaterial!].map(m => m.customProgramCacheKey());
  const apart = () => keys(flowers!).forEach((key, i) => expect(key).not.toBe(keys(resting)[i]));
  apart();
  await still.ready;
  apart();
  still.dispose();
  const clone = tree.clone();
  expect(parts(clone).flowers!.onBeforeRender).toBe(draw);
  clone.dispose();
  const webgpu = buildThreeTree(output, family, { tsl: await import("three/tsl") });
  expect(parts(webgpu).flowers!.material).toHaveProperty("positionNode");
  webgpu.dispose();
  expect(flowers!.customDepthMaterial).toBeDefined();
  expect(flowers!.customDistanceMaterial).toBeDefined();
  tree.dispose();
  // On the shoots' tips and all alike, nothing develops: the petals keep their instance colour.
  Object.assign(family.bloom, { flowering: 1, axillaryShare: 0, lateralFlowering: 0, pedicelVariation: 0, seasonAdvance: 0, fruitSet: 0 });
  const base = buildThreeTree(engine.build(family, { foliage: true }), family);
  family.bloom.fruitSet = 0.0001;
  const trace = buildThreeTree(engine.build(family, { foliage: true }), family);
  expect(parts(trace).flowers!.geometry.getAttribute("aPetal").array)
    .toEqual(parts(base).flowers!.instanceColor!.array);
  base.dispose();
  trace.dispose();
});
