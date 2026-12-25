/* A thousand trees of a game, each grown from its own seed in the landscape
 * page's workers, planted as they arrive and refined as the camera nears. */
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import type { WebForestRenderer } from "@telperion/render/bindings";
import { discardMismatchedHeroes, LandscapeWorkerPool, nextHeroIndex, type HeroMesh } from "../landscape/landscape-pool";

export interface Seedling { readonly preset: string; readonly seed: number; readonly age: number; readonly x: number; readonly z: number; readonly yaw: number }

const FAR = { foliagePrefix: 0.3, minWoodRadius: 0.014, fullWood: false, hero: false };
const SPECIES = ["silver-birch", "european-beech", "norway-spruce", "oregon-white-oak"];
const SPACING_M = 7;

/** A small repeatable random number per tree and question, 0 to 1. */
function chance(seed: number, question: number): number {
  let h = Math.imul(seed ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(question + 1, 0xc2b2ae35);
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d);
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39);
  return ((h ^ (h >>> 15)) >>> 0) / 2 ** 32;
}

/** `count` places on a loose grid around a clearing at the origin. */
export function wood(count: number, clearing = 12): Seedling[] {
  const places: [number, number][] = [];
  const half = Math.ceil(Math.sqrt(count) / 2) + 3;
  for (let i = -half; i <= half; i++) for (let k = -half; k <= half; k++) places.push([i * SPACING_M, k * SPACING_M]);
  return places.filter(([x, z]) => Math.hypot(x, z) > clearing)
    .sort((a, b) => Math.hypot(...a) - Math.hypot(...b)).slice(0, count)
    .map(([x, z], i) => seedling(i + 1, x + 4 * (chance(i, 1) - 0.5), z + 4 * (chance(i, 2) - 0.5)));
}

export function seedling(seed: number, x: number, z: number): Seedling {
  return {
    preset: SPECIES[Math.floor(chance(seed, 3) * SPECIES.length)], seed, x, z,
    age: 12 + Math.floor(chance(seed, 4) * 44), yaw: chance(seed, 5) * 2 * Math.PI,
  };
}

export class Grove {
  readonly pool = new LandscapeWorkerPool();
  /** The page's tree behind each index of the forest. */
  private readonly standing = new Map<number, { id: number; age: number }>();
  private readonly refining = new Set<number>();
  private readonly ready: (HeroMesh & { treeId: number; id: number })[] = [];
  private nextId = 0;
  private lastHero = 0;
  /** Each hand-over to the forest on the page's own thread, in milliseconds. */
  readonly plantingMs: number[] = [];
  failed = 0;

  constructor(private readonly forest: WebForestRenderer) {
    forest.setTierPolicy(16, 220, 150, 0.3, 0.08);
    forest.enableSmoothTransitions();
  }

  get size(): number { return this.standing.size; }

  /** Grows `tree` in a worker and plants it. Returns its index. */
  async plant(tree: Seedling): Promise<number> {
    const family = presetById(tree.preset);
    family.skeleton.seed = tree.seed;
    family.age = tree.age;
    const id = this.nextId++, json = wire(family);
    const { packed, age } = await this.pool.stepTree(id, json, tree.age, undefined, FAR);
    const from = performance.now();
    const index = this.forest.plantPackedTree(packed!, json, tree.x, 0, tree.z, tree.yaw);
    this.plantingMs.push(performance.now() - from);
    this.standing.set(index, { id, age });
    return index;
  }

  async plantAll(trees: readonly Seedling[]): Promise<void> {
    let next = 0;
    const hand = async () => {
      while (next < trees.length) await this.plant(trees[next++]);
    };
    await Promise.all(Array.from({ length: this.pool.size * 2 }, hand));
  }

  remove(index: number): void {
    this.forest.removeTree(index);
    this.standing.delete(index);
  }

  /** Once a frame: hands over a refined tree and asks for the next ones. */
  tend(moving: boolean): void {
    discardMismatchedHeroes(this.ready, this.standing);
    const now = performance.now();
    const at = nextHeroIndex(this.ready, this.forest, now - this.lastHero, moving ? 4 : 0);
    const [mesh] = at < 0 ? [] : this.ready.splice(at, 1);
    if (mesh && this.standing.get(mesh.treeId)?.id === mesh.id) {
      this.forest.submitHeroMeshBytes(mesh.treeId, mesh.bytes);
      this.lastHero = now;
    }
    for (const treeId of this.forest.wantedHeroes()) {
      if (this.refining.size + this.ready.length >= 6) break;
      const tree = this.standing.get(treeId);
      if (!tree || this.refining.has(treeId) || this.ready.some(m => m.treeId === treeId)) continue;
      this.refining.add(treeId);
      void this.pool.refineHero(tree.id)
        .then(hero => { this.ready.push({ treeId, id: tree.id, ...hero }); }, () => { this.failed++; })
        .finally(() => this.refining.delete(treeId));
    }
  }
}
