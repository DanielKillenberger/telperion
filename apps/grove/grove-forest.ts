import type { WebForestRenderer } from "@telperion/render/bindings";
import type { LandscapeWorkerPool } from "../landscape/landscape-pool";

/** One tree of the grove: its rows as the wire carries them, and its place. */
export interface GroveTree {
  readonly family: string;
  readonly age: number;
  readonly label: string;
  readonly placement: readonly [x: number, y: number, z: number, yaw: number];
}

type Renderer = Pick<WebForestRenderer, "addPackedTree" | "leafCount" | "wantedHeroes" | "submitHeroMeshBytes">;
type Pool = Pick<LandscapeWorkerPool, "clear" | "assign" | "growPacked" | "refineHero">;

/**
 * The grove's trees, grown and packed on the Landscape's workers and placed
 * as each arrives, so the page only copies bytes. A tree close enough to be
 * drawn leaf by leaf has that detail made by the worker that grew it.
 */
export class GroveForest {
  /** The tree each index of the forest is, in the order they arrived. */
  private readonly planted: number[] = [];
  private readonly refining = new Set<number>();
  private live = true;

  constructor(private readonly pool: Pool, private readonly trees: readonly GroveTree[]) {
    pool.clear();
    // An old tree takes longest: each worker gets an even share of them.
    pool.assign(trees.map((_, id) => id).sort((a, b) => trees[b].age - trees[a].age || a - b));
  }

  /** Grows every tree at once, and places each in `renderer`, which may
   * still be starting. `placed` is told of each and the leaves it bears;
   * resolves once all stand. */
  async plant(renderer: Promise<Renderer>, placed: (tree: GroveTree, leaves: number) => void): Promise<void> {
    await Promise.all(this.trees.map(async ({ family, placement }, id) => {
      const [forest, packed] = await Promise.all([renderer, this.pool.growPacked(id, family)]);
      if (!this.live) return;
      const index = forest.addPackedTree(packed, family, ...placement);
      this.planted[index] = id;
      placed(this.trees[id], forest.leafCount(index));
    }));
  }

  /** Asks for the detail of the trees the camera came near. Call each frame. */
  refine(renderer: Renderer, failed: (reason: unknown) => void): void {
    for (const index of renderer.wantedHeroes()) {
      if (this.refining.has(index)) continue;
      this.refining.add(index);
      this.pool.refineHero(this.planted[index])
        .then(({ bytes }) => { if (this.live) renderer.submitHeroMeshBytes(index, bytes); })
        .catch((reason: unknown) => { if (this.live) failed(reason); })
        .finally(() => this.refining.delete(index));
    }
  }

  /** Forgets the grove; what its workers still send is let go. */
  stop(): void {
    this.live = false;
  }
}
