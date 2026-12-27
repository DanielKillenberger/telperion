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
type Pool = Pick<LandscapeWorkerPool, "clear" | "assign" | "growPacked" | "admits" | "refineHero">;

/**
 * The grove's trees, grown and packed on the Landscape's workers and placed
 * in their order, so the page only copies bytes: what sets one tree's leaves
 * apart from the next one's follows from its place in that order. A tree close
 * enough to be drawn leaf by leaf is grown again for that detail, on
 * whichever worker is freest.
 */
export class GroveForest {
  private readonly refining = new Set<number>();
  private live = true;

  constructor(private readonly pool: Pool, private readonly trees: readonly GroveTree[]) {
    pool.clear();
    // An old tree takes longest: each worker gets an even share of them.
    pool.assign(trees.map((_, id) => id).sort((a, b) => trees[b].age - trees[a].age || a - b));
  }

  /** Grows every tree at once, and places each in `renderer`, which may
   * still be starting, once those before it stand. `placed` is told of each
   * and the leaves it bears; resolves once all stand. */
  async plant(renderer: Promise<Renderer>, placed: (tree: GroveTree, leaves: number) => void): Promise<void> {
    const grown = this.trees.map(({ family }, id) => this.pool.growPacked(id, family));
    // One that fails is told of at its turn.
    grown.forEach((tree) => tree.catch(() => {}));
    const forest = await renderer;
    for (const tree of this.trees) {
      // Taken off the list, so its bytes are let go once it stands.
      const packed = await grown.shift()!;
      if (!this.live) return;
      placed(tree, forest.leafCount(forest.addPackedTree(packed, tree.family, ...tree.placement)));
    }
  }

  /** Asks for the detail of the trees the camera came near as the workers have
   * room, but for one that failed only once. Call each frame. */
  refine(renderer: Renderer, failed: (reason: unknown) => void): void {
    for (const index of renderer.wantedHeroes()) {
      if (this.refining.has(index)) continue;
      if (!this.pool.admits(index)) break; // the most pressing goes first
      this.refining.add(index);
      this.pool.refineHero(index)
        .then(({ bytes }) => {
          if (this.live) renderer.submitHeroMeshBytes(index, bytes);
          this.refining.delete(index);
        })
        .catch((reason: unknown) => { if (this.live) failed(reason); });
    }
  }

  /** Forgets the grove; what its workers still send is let go. */
  stop(): void {
    this.live = false;
  }
}
