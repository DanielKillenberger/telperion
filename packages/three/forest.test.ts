import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { Box3, type BufferAttribute, Group, InstancedMesh, type InterleavedBufferAttribute, type Material, Matrix4, PerspectiveCamera, Raycaster, Vector3 } from "three";
import { TreeEngine, presetById } from "telperion";
import { buildThreeSteps, buildThreeTree } from "telperion/three";
import { ThreeForest, type ForestModel, type ForestOptions, type ForestQuality } from "telperion/forest";
import { limbsOf } from "./limbs";

/* What the forest chooses to draw. Its speed and look are measured on its
 * example page (apps/three-forest). */
let engine: TreeEngine, models: ForestModel[];
beforeAll(async () => {
  engine = await TreeEngine.create();
  models = ([["norway-spruce", 12], ["yoshino-cherry", 10]] as const).map(([id, age]) => {
    const family = structuredClone(presetById(id)!);
    family.age = age;
    return { family, output: engine.build(family, { surface: true, foliage: true, steps: true }) };
  });
});
afterAll(() => engine.dispose());

const HEIGHT = 1440, FOV = 50, METRE = HEIGHT / 2 / Math.tan(FOV * Math.PI / 360);
/** A camera at the origin, looking down -z. */
const camera = new PerspectiveCamera(FOV, 16 / 9, 0.1, 5000);
const at = (x: number, z: number, scale = 1) => new Matrix4().makeScale(scale, scale, scale).setPosition(x, -1.7, z);
const made = (options?: ForestOptions) => new ThreeForest(models, { maps: false, ...options });
/** What the forest shows now: each mesh with its placements, on one layer. */
const shown = (forest: ThreeForest, layer = 0) => (forest.children as InstancedMesh[]).filter(m => m.visible && m.count && m.layers.mask === 1 << layer);
const placed = (forest: ThreeForest, layer = 0) => shown(forest, layer).reduce((n, m) => n + m.count, 0);
/** Whether a mesh is one tree's cell, which stands where the tree does. */
const isCell = (m: InstancedMesh) => !m.matrixAutoUpdate;

describe("a forest", () => {
  it("draws a far tree with one step and a near one leaf by leaf", () => {
    const forest = made();
    forest.plant(0, at(0, -300));
    forest.update(camera, HEIGHT);
    expect(shown(forest).map(m => m.count)).toEqual([1, 1]);
    const near = forest.plant(0, at(0, -8));
    forest.update(camera, HEIGHT);
    const cells = shown(forest).filter(isCell);
    expect(cells.length).toBeGreaterThan(0);
    for (const cell of cells) expect(cell.matrix.equals(near.matrix)).toBe(true);
    forest.fell(near);
    forest.update(camera, HEIGHT);
    expect(shown(forest).some(isCell)).toBe(false);
    forest.dispose();
    expect(forest.children).toHaveLength(0);
  });

  it("lights a far tree's leaves as the steps alone do", () => {
    const { output, family } = models[0], forest = new ThreeForest(models), alone = buildThreeSteps(output, family);
    forest.plant(0, at(0, -300));
    forest.update(camera, HEIGHT);
    const [, leaves] = shown(forest), step = alone.steps.find(s => s.foliage.index!.count === leaves.geometry.index!.count)!.foliage;
    expect(leaves.geometry.getAttribute("aAlong").array).toEqual(step.getAttribute("aAlong").array);
    expect((leaves.material as Material).customProgramCacheKey()).toBe(alone.foliage.customProgramCacheKey());
    alone.dispose();
    forest.dispose();
  });

  it("draws a near tree's own limbs and the rest of its wood as gathered twigs", () => {
    const forest = made(), { surface, steps } = models[0].output, { under, wood } = steps!.twigs!;
    forest.plant(0, at(0, -8));
    forest.update(camera, HEIGHT);
    const [limbs, twigs, ...more] = shown(forest).filter(m => !isCell(m)).map(m => m.geometry);
    expect(more).toEqual([]);
    expect(twigs.index!.count).toBe(wood.indices.length);
    let thick = 0, all = 0;
    for (const { indices, barkChart } of surface!.chunks) for (let i = 0; i < indices.length; i += 3) {
      const range = barkChart[3] / 65535 * 1024, radius = (v: number) => (barkChart[4 * v + 2] / 65535) ** 2 * range;
      all++;
      if ([0, 1, 2].every(k => radius(indices[i + k]) >= under)) thick++;
    }
    expect(limbs.index!.count).toBe(3 * thick);
    expect(limbs.index!.count + twigs.index!.count).toBeLessThan(1.5 * all);
    forest.dispose();
  });

  it("draws a tree a few pixels tall with a step that casts no shadow", () => {
    const forest = made({ shadowLayer: 3 }), { levels } = models[0].output.steps!, first = levels.findIndex(level => !level.far);
    expect(first).toBeGreaterThan(0);
    forest.plant(0, at(0, -4000));
    forest.update(camera, HEIGHT);
    const corners = (layer: number) => shown(forest, layer).map(m => m.geometry.index!.count).sort();
    const own = (k: number) => [levels[k].foliage, levels[k].wood].map(part => part.indices.length).sort();
    expect(corners(0)).toEqual(own(0));
    expect(corners(3)).toEqual(own(first));
    forest.dispose();
  });

  it("lets its copy of a mesh go once the card has it", () => {
    const forest = made({ shadowLayer: 3 });
    forest.plant(0, at(0, -300));
    forest.update(camera, HEIGHT);
    for (const geometry of new Set([...shown(forest), ...shown(forest, 3)].map(m => m.geometry))) {
      const all = [...Object.values(geometry.attributes) as BufferAttribute[], geometry.index!], counts = all.map(a => a.count);
      expect(Math.min(...all.map(a => a.array.length))).toBeGreaterThan(0);
      for (const a of all) a.onUploadCallback();
      expect(all.map(a => a.array.length)).toEqual(all.map(() => 0));
      expect(all.map(a => a.count)).toEqual(counts);
      expect(geometry.boundingSphere!.radius).toBeGreaterThan(0);
    }
    forest.update(camera, HEIGHT);
    expect(placed(forest)).toBe(2);
    const { min, max } = new Box3().setFromObject(forest), { bounds } = models[0].output.surface!;
    expect(max.y - min.y).toBeGreaterThan(0.9 * (bounds!.max[1] - bounds!.min[1]));
    expect(max.z).toBeLessThan(-290);
    const near = forest.plant(0, at(0, -8)), ray = new Raycaster(new Vector3(0, 1, 0), new Vector3(0, 0, -1));
    forest.update(camera, HEIGHT);
    for (const layer of [0, 3]) {
      ray.layers.set(layer);
      expect(ray.intersectObject(forest)).toEqual([]);
    }
    forest.fell(near);
    forest.dispose();
  });

  it("holds a group to the pixels it may be wide", () => {
    const forest = made(), steps = models[0].output.steps!.levels;
    const crowns = new Map(steps.map(s => [s.foliage.indices.length, s.error]));
    const box = models[0].output.surface!.bounds!, reach = Math.hypot(box.max[0], box.max[2]) + 1;
    for (const away of [40, 60, 90, 150, 400]) {
      const tree = forest.plant(0, at(0, -away, 1.5));
      forest.update(camera, HEIGHT);
      const error = Math.max(...shown(forest).map(m => crowns.get(m.geometry.index!.count) ?? 0));
      if (error) expect(1.5 * error * METRE / (away + 1.5 * reach)).toBeLessThanOrEqual(9);
      else expect(away).toBeLessThan(80);
      forest.fell(tree);
    }
    forest.dispose();
  });

  it("draws at the limits its quality stands for, and at another's from the next update", () => {
    const forest = made(), limits = { ultra: [6, 1], high: [9, 1], medium: [12, 2], low: [16, 3] } as const;
    const drawn = (f: ThreeForest) => { f.update(camera, HEIGHT); return shown(f).map(m => `${m.geometry.index!.count} x ${m.count}`).sort(); };
    const plant = (f: ThreeForest) => { for (const z of [-8, -25, -60, -110, -200]) f.plant(0, at(0, z)); return f; };
    expect(plant(forest).quality).toBe("high");
    const seen = new Set<string>();
    for (const [name, [group, leaf]] of Object.entries(limits) as [ForestQuality, readonly [number, number]][]) {
      const same = plant(made({ group, leaf })), begun = plant(made({ quality: name }));
      forest.quality = name;
      const now = drawn(forest);
      expect(now).toEqual(drawn(same));
      expect(now).toEqual(drawn(begun));
      seen.add(now.join());
      same.dispose();
      begun.dispose();
    }
    expect(seen.size).toBe(4);
    const own = plant(made({ quality: "low", group: 6, leaf: 1 }));
    forest.quality = "ultra";
    expect(drawn(own)).toEqual(drawn(forest));
    expect(() => { forest.quality = "best" as ForestQuality; }).toThrow('no quality "best"');
    expect(() => made({ quality: "toString" as ForestQuality })).toThrow('no quality "toString"');
    expect(forest.quality).toBe("ultra");
    own.dispose();
    forest.dispose();
  });

  it("draws nothing behind the camera, but its shadow where it may fall in view", () => {
    const forest = made({ shadowLayer: 3 });
    forest.plant(1, at(0, 200));
    forest.update(camera, HEIGHT);
    expect([placed(forest), placed(forest, 3)]).toEqual([0, 0]);
    forest.plant(1, at(0, 12));
    forest.update(camera, HEIGHT);
    expect([placed(forest), placed(forest, 3)]).toEqual([0, 2]);
    forest.plant(1, at(0, -200));
    forest.update(camera, HEIGHT);
    expect([placed(forest), placed(forest, 3)]).toEqual([2, 4]);
    expect(shown(forest).every(m => !m.castShadow) && shown(forest, 3).every(m => m.castShadow)).toBe(true);
    forest.dispose();
  });

  it("keeps every other tree where it was when one goes or moves", () => {
    const forest = made(), trees = Array.from({ length: 100 }, (_, i) => forest.plant(i % 2, at(3 * (i - 50), -500)));
    forest.update(camera, HEIGHT);
    const meshes = new Set(shown(forest));
    expect(placed(forest)).toBe(200);
    forest.move(trees[7], at(0, -520));
    for (const i of [0, 40, 99]) forest.fell(trees[i]);
    forest.update(camera, HEIGHT);
    expect(shown(forest).every(m => meshes.has(m))).toBe(true);
    const spots = shown(forest).flatMap(m => Array.from({ length: m.count }, (_, i) => `${m.instanceMatrix.array[16 * i + 12]} ${m.instanceMatrix.array[16 * i + 14]}`));
    const left = trees.filter((_, i) => ![0, 40, 99].includes(i)).map(t => `${t.matrix.elements[12]} ${t.matrix.elements[14]}`);
    expect(spots.sort()).toEqual([...left, ...left].sort());
    expect(() => forest.fell(trees[40])).toThrow("does not stand in this forest");
    expect(() => forest.plant(2, at(0, 0))).toThrow("no model 2");
    forest.dispose();
  });

  it("holds every leaf and flower of a tree in one cell", () => {
    const forest = made(), { output } = models[1];
    forest.plant(1, at(0, -7));
    // A camera that sees all of the tree from as near.
    const wide = new PerspectiveCamera(170, 1, 0.01, 5000);
    forest.update(wide, 20 * HEIGHT);
    const leaves = shown(forest).filter(isCell).reduce((n, m) => n + m.count, 0);
    expect(leaves).toBe((output.foliage!.leaves.length + output.organ!.leaves.length) / 3);
    forest.dispose();
  });

  it("keeps each flower's own stage and seat in its cell", () => {
    const family = structuredClone(presetById("yoshino-cherry"));
    family.age = 10;
    Object.assign(family.bloom, { fruitSet: 1, seasonAdvance: 0.045 });
    const output = engine.build(family, { surface: true, foliage: true, steps: true });
    const forest = new ThreeForest([{ family, output }], { maps: false }), organ = output.organ!;
    const key = (x: number, y: number, z: number, stage: number[]) => [x, y, z, ...stage].map(n => n.toFixed(4)).join(" ");
    const whole = buildThreeTree(output, family, { maps: false });
    const seats = (whole.children.find(m => m.name === "flowers") as InstancedMesh).instanceMatrix.array;
    const own = Array.from(organ.development!, (word, i) => key(seats[16 * i + 12], seats[16 * i + 13], seats[16 * i + 14], [0, 8, 16, 24].map(k => (word >>> k & 255) / 255)));
    expect(new Set(organ.development).size).toBeGreaterThan(1);
    forest.plant(0, at(0, -7));
    forest.update(new PerspectiveCamera(170, 1, 0.01, 5000), 20 * HEIGHT);
    const drawn = shown(forest).filter(m => isCell(m) && m.geometry.hasAttribute("aStage")).flatMap(m => {
      const stage = m.geometry.getAttribute("aStage"), seat = m.geometry.getAttribute("aOrigin"), { array } = m.instanceMatrix;
      return Array.from({ length: m.count }, (_, i) => {
        expect([seat.getX(i), seat.getY(i), seat.getZ(i)]).toEqual([...array.slice(16 * i + 12, 16 * i + 15)]);
        return key(seat.getX(i), seat.getY(i), seat.getZ(i), [stage.getX(i), stage.getY(i), stage.getZ(i), stage.getW(i)]);
      });
    });
    expect(drawn.sort()).toEqual(own.sort());
    whole.dispose();
    forest.dispose();
  });

  it("keeps the turn of each cone in its cell", async () => {
    const family = structuredClone(presetById("scots-pine"));
    family.age = 10;
    Object.assign(family.bloom, { flowering: 1, florets: 1, rachis: 0, fruitSet: 1, petals: 1, stamens: 64, petalody: 1, axisGrowth: 1, persistence: 1, displayPhase: (family.bloom.opens + 0.8) % 1 });
    const output = engine.build(family, { surface: true, foliage: true, steps: true });
    const forest = new ThreeForest([{ family, output }], { maps: false, tsl: await import("three/tsl") });
    forest.plant(0, at(0, -7));
    forest.update(new PerspectiveCamera(170, 1, 0.01, 5000), 20 * HEIGHT);
    const drawn = shown(forest).filter(m => isCell(m) && m.geometry.hasAttribute("aSide"));
    expect(drawn.reduce((n, m) => n + m.count, 0)).toBe(output.organ!.development!.length);
    // A view of the matrices of its own cell, and of no other's.
    for (const { geometry: { attributes: { aSide } }, instanceMatrix } of drawn) expect((aSide as InterleavedBufferAttribute).data).toBe(instanceMatrix);
    forest.dispose();
  });

  it("follows a camera that rides on something", () => {
    const forest = made(), rig = new Group(), rider = new PerspectiveCamera(FOV, 16 / 9, 0.1, 5000);
    rig.add(rider);
    forest.plant(0, at(0, 300));
    forest.update(rider, HEIGHT);
    expect(placed(forest)).toBe(0);
    rig.rotation.y = Math.PI;
    forest.update(rider, HEIGHT);
    expect(placed(forest)).toBe(2);
    forest.dispose();
  });

  it("casts the crown's shadow of a tree beside the view, too", () => {
    const forest = made();
    forest.plant(0, at(0, 6));
    forest.update(camera, HEIGHT);
    expect(shown(forest).filter(isCell).length).toBeGreaterThan(0);
    forest.dispose();
  });

  it.each(["norway-spruce", "oregon-white-oak", "yoshino-cherry"])("gets the same limbs of a %s from a surface of limbs alone", id => {
    const family = structuredClone(presetById(id));
    family.age = 15;
    const rest = { foliage: true, steps: true, motion: true };
    const whole = engine.build(family, { surface: true, ...rest }), kept = engine.build(family, { surface: "limbs", ...rest });
    const { under } = whole.steps!.twigs!, size = ({ surface }: typeof whole) => surface!.chunks.reduce((n, c) => n + c.indices.length, 0);
    const limbs = limbsOf(whole.surface!.chunks, under);
    expect(limbs.length).toBeGreaterThan(0);
    expect(limbsOf(kept.surface!.chunks, under)).toEqual(limbs);
    expect(size(kept)).toBe(limbs.reduce((n, c) => n + c.indices.length, 0));
    expect(size(kept)).toBeLessThan(size(whole) / 2);
    expect(kept.surface!.bounds).toEqual(whole.surface!.bounds);
    expect([kept.foliage, kept.organ, kept.steps]).toEqual([whole.foliage, whole.organ, whole.steps]);
  });

  it("is refused limbs without the steps that draw the rest", () => {
    expect(() => engine.build(models[0].family, { surface: "limbs", foliage: true })).toThrow("steps");
  });

  it("refuses a model without steps by name", () => {
    const { family } = models[0];
    expect(() => new ThreeForest([{ family, output: engine.build(family, { surface: true, foliage: true }) }])).toThrow("Model 0");
  });
});
