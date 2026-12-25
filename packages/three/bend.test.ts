import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
  BufferAttribute, DataTexture, FloatType, InstancedBufferAttribute, InstancedMesh, Material, MeshDepthMaterial, MeshDistanceMaterial,
  MeshStandardMaterial, NearestFilter, RGBADepthPacking, RGBAFormat, ShaderLib, type IUniform, type Mesh,
} from "three";
import { OREGON_WHITE_OAK, POSE_FLOATS, PRESETS, TELPERION, TreeEngine, deformPoint, type Family, type TreeOutput } from "telperion";
import { bendVertexShader } from "./bend";
import { buildThreeTree, type TelperionThreeTree } from "./three";

/* A tree built with motion through the adapter: the limb attributes, the
 * pose texture and its uploads, the shader the materials are bent with, and
 * a still tree left exactly as it was. */
const oak: Family = { ...structuredClone(OREGON_WHITE_OAK), age: 14 };
const ALL = { surface: true, foliage: true, motion: true };

let engine: TreeEngine;
beforeAll(async () => { engine = await TreeEngine.create(); });
afterAll(() => engine.dispose());

type Compiled = Parameters<Material["onBeforeCompile"]>[0];
/** What a material's compile hook makes of the stock standard shader. */
function compiled(material: Material): { vertexShader: string; uniforms: Record<string, IUniform> } {
  const shader = { vertexShader: ShaderLib.standard.vertexShader, fragmentShader: ShaderLib.standard.fragmentShader, uniforms: {} };
  material.onBeforeCompile(shader as unknown as Compiled, undefined as never);
  return shader;
}
const meshes = (tree: TelperionThreeTree) => tree.children as Mesh[];
const material = (mesh: Mesh) => mesh.material as MeshStandardMaterial;

describe("a moving tree", () => {
  let output: TreeOutput;
  let tree: TelperionThreeTree;
  let texture: DataTexture;
  beforeAll(() => {
    output = engine.build(oak, ALL);
    tree = buildThreeTree(output, oak);
    texture = compiled(material(meshes(tree)[0])).uniforms.telperionPoses.value as DataTexture;
  });

  it("carries each vertex's and each leaf's limb as aLimbId and is never culled by its rest bounds", () => {
    const wood = meshes(tree).filter(m => m.name.startsWith("wood "));
    expect(wood.length).toBe(output.surface!.chunks.length);
    wood.forEach((mesh, k) => {
      const ids = mesh.geometry.getAttribute("aLimbId");
      expect(ids).toBeInstanceOf(BufferAttribute);
      expect(ids).not.toBeInstanceOf(InstancedBufferAttribute);
      expect(ids.array).toBe(output.surface!.chunks[k].limbIds);
      expect([ids.itemSize, ids.count]).toEqual([1, mesh.geometry.getAttribute("position").count]);
      expect(mesh.frustumCulled).toBe(false);
    });
    const foliage = meshes(tree).find(m => m.name === "foliage") as InstancedMesh;
    const ids = foliage.geometry.getAttribute("aLimbId");
    expect(ids).toBeInstanceOf(InstancedBufferAttribute);
    expect(ids.array).toBe(output.foliage!.limbIds);
    expect([ids.itemSize, ids.count]).toEqual([1, foliage.count]);
    expect(foliage.frustumCulled).toBe(false);
  });

  it("holds the poses in one float texture, five texels a limb, that every material reads", () => {
    const limbs = output.motion!.limbCount;
    expect(texture).toBeInstanceOf(DataTexture);
    expect([texture.image.width, texture.image.height]).toEqual([POSE_FLOATS / 4, limbs]);
    expect([texture.format, texture.type]).toEqual([RGBAFormat, FloatType]);
    expect([texture.minFilter, texture.magFilter]).toEqual([NearestFilter, NearestFilter]);
    expect(texture.image.data).not.toBe(output.motion!.poses());
    expect(texture.image.data).toEqual(output.motion!.poses());
    const materials = new Set(meshes(tree).map(material));
    expect(materials.size).toBe(2);
    for (const made of materials) {
      const { uniforms } = compiled(made);
      expect(uniforms.telperionPoses.value).toBe(texture);
      expect(uniforms.telperionMoving).toBe(compiled(material(meshes(tree)[0])).uniforms.telperionMoving);
    }
  });

  it("bends the stock vertex shaders at their normal and position, and names a shader it cannot", () => {
    const { vertexShader } = compiled(material(meshes(tree)[0]));
    const order = [
      "#include <common>", "attribute uint aLimbId;", "void telperionLimb(", "void main() {", "telperionLimb( position, telperionMoved, telperionTurned )",
      "#include <beginnormal_vertex>", "objectNormal = telperionRotate( telperionTurned, objectNormal );",
      "#include <begin_vertex>", "transformed = telperionMoved;", "#include <project_vertex>",
    ].map(piece => vertexShader.indexOf(piece));
    expect(order.every(at => at >= 0)).toBe(true);
    expect(order).toEqual([...order].sort((a, b) => a - b));
    expect(vertexShader.replace(/telperion|aLimbId/g, "")).not.toBe(ShaderLib.standard.vertexShader);
    // The depth and distance shaders open their position the same way.
    for (const stock of [ShaderLib.depth, ShaderLib.distance, ShaderLib.lambert, ShaderLib.phong]) {
      expect(bendVertexShader(stock.vertexShader)).toContain("transformed = telperionMoved;");
    }
    expect(() => bendVertexShader("void main() {}")).toThrow('no "#include <common>" to bend the tree at');
    expect(() => bendVertexShader(ShaderLib.standard.vertexShader.replace("#include <begin_vertex>", ""))).toThrow('no "#include <begin_vertex>"');
  });

  it("casts its shadow through depth materials bent by the same poses, and so does its clone", () => {
    const shadows = (of: TelperionThreeTree) => meshes(of).map(mesh => [mesh.customDepthMaterial!, mesh.customDistanceMaterial!] as const);
    const [depth, distance] = shadows(tree)[0];
    expect(depth).toBeInstanceOf(MeshDepthMaterial);
    expect((depth as MeshDepthMaterial).depthPacking).toBe(RGBADepthPacking);
    expect(distance).toBeInstanceOf(MeshDistanceMaterial);
    // The leaves may hold a pair of their own, bent by the same poses.
    for (const [made, stock] of shadows(tree).flatMap(([a, b]) => [[a, ShaderLib.depth], [b, ShaderLib.distance]] as const)) {
      const shader = { vertexShader: stock.vertexShader, fragmentShader: stock.fragmentShader, uniforms: {} as Record<string, IUniform> };
      made.onBeforeCompile(shader as unknown as Compiled, undefined as never);
      expect(shader.vertexShader).toContain("transformed = telperionMoved;");
      expect(shader.uniforms.telperionPoses.value).toBe(texture);
    }
    const clone = tree.clone();
    shadows(clone).forEach((pair, k) => pair.forEach((made, i) => expect(made).toBe(shadows(tree)[k][i])));
    let freed = 0;
    depth.addEventListener("dispose", () => freed++);
    clone.dispose();
    expect(freed).toBe(0);
  });

  it("uploads the poses while a limb is off rest, and draws at rest without one", () => {
    const moving = compiled(material(meshes(tree)[0])).uniforms.telperionMoving as IUniform<boolean>;
    const rest = (texture.image.data as Float32Array).slice();
    let uploads = texture.version;
    expect(tree.updateMotion(0.5)).toBe(false);
    expect([moving.value, texture.version]).toEqual([false, uploads]);

    tree.setWind(0.7, 30, 0.4);
    let t = 0.5;
    for (let k = 0; k < 60; k++) {
      expect(tree.updateMotion(t += 1 / 60)).toBe(true);
      expect(texture.version).toBe(++uploads);
    }
    expect(moving.value).toBe(true);
    expect(texture.image.data).not.toEqual(rest);
    const tip = output.motion!.limbs[0].tipRest;
    expect(tree.deformPoint(0, tip)).toEqual(deformPoint(output.motion!.poses(), 0, tip));
    expect(Math.hypot(...tree.deformPoint(0, tip).map((v, k) => v - tip[k]))).toBeGreaterThan(1e-3);

    tree.setWind(0);
    expect(tree.updateMotion(t += 1 / 60)).toBe(false);
    expect([moving.value, texture.version]).toEqual([false, uploads]);
    expect(texture.image.data).toEqual(rest);
    expect(tree.deformPoint(0, tip).map((v, k) => v - tip[k]).every(d => Math.abs(d) < 1e-5)).toBe(true);

    const limb = output.motion!.limbs.findIndex(l => l.order === 1), { baseRest, tipRest } = output.motion!.limbs[limb];
    const centre = baseRest.map((v, k) => v + 0.8 * (tipRest[k] - v)) as [number, number, number];
    tree.setContacts([{ centre, radius: 0.5, push: [0, -1, 0] }]);
    for (let k = 0; k < 30; k++) tree.updateMotion(t += 1 / 60);
    expect(moving.value).toBe(true);
    expect(tree.deformPoint(limb, tipRest)[1]).toBeLessThan(tipRest[1] - 1e-3);
    expect(() => tree.setContacts([{ centre, radius: -1, push: [0, -1, 0] }])).toThrow("Tree core: contact.radius = -1");
    tree.setContacts([]);
    tree.setWind(0);
  });

  it("draws poses a consumer hands it, and refuses a count that is not its limbs'", () => {
    const moving = compiled(material(meshes(tree)[0])).uniforms.telperionMoving as IUniform<boolean>;
    const own = (texture.image.data as Float32Array).slice();
    own[16] = 0.1;
    const uploads = texture.version;
    tree.applyPoses(own);
    expect([moving.value, texture.version]).toEqual([true, uploads + 1]);
    expect(texture.image.data).toEqual(own);
    expect(tree.deformPoint(0, output.motion!.limbs[0].tipRest)).toEqual(deformPoint(own, 0, output.motion!.limbs[0].tipRest));
    expect(output.motion!.poses()).not.toEqual(own);
    expect(output.motion!.deformPoint(0, [0, 1, 0])).toHaveLength(3);
    expect(texture.image.data).toEqual(own);
    expect(() => tree.applyPoses(new Float32Array(POSE_FLOATS))).toThrow(`The tree's limbs take ${own.length} pose floats, not ${POSE_FLOATS}`);
  });

  it("frees the pose texture once, and then moves no more", () => {
    let freed = 0;
    texture.addEventListener("dispose", () => freed++);
    tree.dispose();
    tree.dispose();
    expect(freed).toBe(1);
    expect(() => tree.updateMotion(1)).toThrow("This tree does not move");
  });

  it("built from a solver already in the wind, starts moving with the poses it has", () => {
    const motion = output.motion!;
    motion.setWind(0.7);
    for (let k = 0, t = 300; k < 30; k++) motion.advance(t += 1 / 60);
    expect(motion.settled()).toBe(false);
    const late = buildThreeTree(output, oak);
    const { telperionMoving, telperionPoses } = compiled(material(meshes(late)[0])).uniforms;
    expect(telperionMoving.value).toBe(true);
    expect((telperionPoses.value as DataTexture).image.data).toEqual(motion.poses());
    late.dispose();
    motion.setWind(0);
  });

  it("names limb ids that do not fit what they move", () => {
    const short = { ...output, foliage: { ...output.foliage!, limbIds: output.foliage!.limbIds!.subarray(1) } };
    expect(() => buildThreeTree(short, oak)).toThrow(/^The foliage has \d+ vertices or placements and \d+ limb ids/);
    const { limbIds: _, ...chunk } = output.surface!.chunks[0];
    const bare = { ...output, surface: { ...output.surface!, chunks: [chunk] } };
    expect(() => buildThreeTree(bare, oak)).toThrow(/^The wood 0 has \d+ vertices or placements and no limb ids/);
  });
});

describe("flowers on a moving tree", () => {
  it("carry each floret's limb", () => {
    const output = engine.build(TELPERION, ALL);
    const tree = buildThreeTree(output, TELPERION);
    const flowers = meshes(tree).find(m => m.name === "flowers") as InstancedMesh;
    const ids = flowers.geometry.getAttribute("aLimbId");
    expect(ids).toBeInstanceOf(InstancedBufferAttribute);
    expect(ids.array).toBe(output.organ!.limbIds);
    expect(ids.count).toBe(flowers.count);
    expect(material(flowers).onBeforeCompile).not.toBe(Material.prototype.onBeforeCompile);
    tree.dispose();
  });

  it("move about the seat of their inflorescence, so that forking stalks stay joined", () => {
    const cherry: Family = { ...PRESETS.find(p => p.id === "yoshino-cherry")!, age: 9 };
    const family = structuredClone(cherry);
    Object.assign(family.bloom, { florets: 70, stalkBranching: 0.8 });
    const output = engine.build(family, ALL), { leaves, limbIds } = output.organ!;
    const tree = buildThreeTree(output, family);
    const flowers = meshes(tree).find(m => m.name === "flowers") as InstancedMesh;
    const seats = flowers.geometry.getAttribute("aSeat"), placed = flowers.instanceMatrix.array;
    let from = 0, clusters = 0;
    for (let i = 0; i < flowers.count; i++) if (leaves[3 * i + 2] >>> 31) {
      for (let k = from; k <= i; k++) {
        expect([seats.getX(k), seats.getY(k), seats.getZ(k)]).toEqual([...placed.slice(16 * i + 12, 16 * i + 15)]);
        expect(limbIds![k]).toBe(limbIds![i]);
      }
      from = i + 1;
      clusters++;
    }
    expect([from, clusters > 20]).toEqual([flowers.count, true]);
    tree.dispose();

    // Flowers without a rachis or a fork keep moving about their own feet.
    const plain = buildThreeTree(engine.build(cherry, ALL), cherry);
    expect(meshes(plain).find(m => m.name === "flowers")!.geometry.hasAttribute("aSeat")).toBe(false);
    plain.dispose();
  });
});

describe("a tree built without motion", () => {
  it("is the still tree it was: no limb attribute, no bent material, no pose texture, and it says how to move", () => {
    // Without the crown's light, which has a hook of its own, no material carries any.
    const tree = buildThreeTree(engine.build(oak, { surface: true, foliage: true }), oak, { crownLight: false });
    for (const mesh of meshes(tree)) {
      expect(mesh.geometry.hasAttribute("aLimbId")).toBe(false);
      expect(material(mesh).onBeforeCompile).toBe(Material.prototype.onBeforeCompile);
      expect([mesh.frustumCulled, mesh.customDepthMaterial, mesh.customDistanceMaterial]).toEqual([true, undefined, undefined]);
    }
    for (const act of [() => tree.setWind(0.5), () => tree.setContacts([]), () => tree.updateMotion(1), () => tree.applyPoses(new Float32Array(POSE_FLOATS)), () => tree.deformPoint(0, [0, 0, 0])]) {
      expect(act).toThrow("This tree does not move: build its output with { motion: true }");
    }
    tree.dispose();
  });
});
