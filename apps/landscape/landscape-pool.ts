import { compileModule } from "@telperion/render/module";
import { WorkerSlot, type Job, type Reply, type ReplyTo } from "./landscape-slot";
import type { CrownSummary, PackRequest, TreeHistory } from "./landscape-worker";

export type Placement = [x: number, y: number, z: number, yaw: number];
/** A tree's own placement, then each neighbour's placement and latest crown. */
export type Neighborhood = [Placement, [Placement, CrownSummary][]];

/** One simulated year of a tree. */
export interface GrownYear {
  readonly crown: CrownSummary;
  readonly age: number;
}

/** A tree's year packed for display, and its Hero mesh when it was asked. */
export interface PackedYear {
  readonly age: number;
  readonly packed: Uint8Array;
  readonly hero?: Uint8Array;
}

export type HeroMesh = { bytes: Uint8Array; age: number };
export type PlacedTrees = Map<number, { id: number; age: number }>;

/** What a tree grew from, kept to grow it again once no worker holds it. */
interface Kept {
  readonly family: string;
  /** Each year's age and neighbourhood; the crowns are shared by reference. */
  readonly years: [age: number, neighborhood?: Neighborhood][];
  /** It stands: its session is gone. */
  standing: boolean;
  /** Bytes of its latest pack. */
  packed: number;
  /** Some fifty numbers that pack left for the tree's full mesh; they name
   * their year, and serve no other. */
  widths?: Float64Array;
}

/** Most workers a pool starts. Each is a whole Wasm instance holding its
 * trees' sessions, and the render thread shows what all of them pack. */
const MAX_WORKERS = 12;
/** Bytes the workers that can be replaced may be larger than the trees they
 * hold, all together. Past that, what large trees' packs once took, the
 * worker with the most is replaced. */
const SPARE = 800 * 1024 * 1024;
/** Workers replaced at a time, each holding its trees twice for a moment. A
 * swollen one works on until its turn, so waiting takes no time. */
const MOVES = 2;
/** Memory a worker takes to grow a tree again for its full mesh, for each
 * byte of the tree's far pack: 27 to 57 over four species and five ages. The
 * pack has held gathered twigs since, 3 to 37 % more, so this errs high. */
const NEED_PER_BYTE = 57;
/** Memory the workers that grow standing trees again share: what the
 * browser's 1.5 GB for 1,024 trees leaves beside the page itself. */
const NEAR_ROOM = 750 * 1024 * 1024;

/**
 * Pool of module Web Workers that hold every growing tree's `GrowthSession`:
 * they step its years, pack the years the page shows and refine its Hero
 * mesh, all off the browser render thread. A tree that stands (`rest`) is
 * held by none; asked for again, it is grown again through the same years.
 */
export class LandscapeWorkerPool {
  private readonly slots: WorkerSlot[];
  private readonly trees = new Map<number, Kept>();
  /** The worker each dealt tree lives on (`assign`). */
  private readonly owner = new Map<number, number>();
  /** Standing trees to be refined that did not fit when they were asked for
   * (`refineNow`), the first asked first. */
  private readonly turns: { specId: number; go: () => void; reject: (err: Error) => void }[] = [];
  private disposed = false;
  /** A growing forest answers for the Hero meshes of its unsettled trees,
   * whose sessions run ahead of the year on screen (`ForestGrowth`). */
  heroSource: ((specId: number) => Promise<HeroMesh> | undefined) | null = null;

  constructor(workerCount?: number) {
    const cores =
      typeof navigator !== "undefined" && typeof navigator.hardwareConcurrency === "number"
        ? navigator.hardwareConcurrency
        : 4;
    const count = workerCount ?? Math.min(MAX_WORKERS, Math.max(2, cores - 1));
    const compiled = compileModule().catch(() => undefined);
    this.slots = Array.from({ length: count }, () => new WorkerSlot(compiled, () => this.replied()));
    for (const slot of this.slots) slot.crashed = err => this.cancel(err);
  }

  /** What a reply made room for. */
  private replied(): void {
    this.relieve();
    while (this.turns.length && this.fits(this.turns[0].specId)) this.turns.shift()!.go();
  }

  /** Replaces the worker with the most spare memory once those that can be
   * replaced have too much: the others give nothing back. */
  private relieve(): void {
    if (this.slots.filter(slot => slot.replacing).length >= MOVES) return;
    const movable = this.slots.filter(slot => slot.movable);
    if (movable.reduce((sum, { spare }) => sum + spare, 0) <= SPARE) return;
    void movable.sort((a, b) => b.spare - a.spare)[0].replace();
  }

  get size(): number {
    return this.slots.length;
  }

  private cancel(err: Error): void {
    for (const slot of this.slots) slot.cancel(err);
    for (const { reject } of this.turns.splice(0)) reject(err);
  }

  /** Deals trees to the workers, heaviest first and back and forth, so
   * each holds an even share of the ones that grow longest: late in a
   * forest's growth those are the only work left, and a year takes as long
   * as its busiest worker. Call before a tree's first step; a tree not dealt
   * goes by its id. */
  assign(heaviestFirst: readonly number[]): void {
    const { size } = this;
    heaviestFirst.forEach((specId, i) => {
      const turn = i % (2 * size);
      this.owner.set(specId, turn < size ? turn : 2 * size - 1 - turn);
    });
  }

  /** Grows tree `specId` whole, without neighbours, and lets it stand. */
  growPacked(specId: number, familyJson: string): Promise<Uint8Array> {
    const horizon = 0xffff_ffff; // the worker stops at the family's own age
    const tree: Kept = { family: familyJson, years: [[horizon]], standing: false, packed: 0 };
    this.trees.set(specId, tree);
    const mesh = this.request<"mesh">({ type: "grow", specId, familyJson });
    this.rest(specId);
    return mesh.then(({ buffer, widths }) => {
      [tree.packed, tree.widths] = [buffer.byteLength, widths];
      return new Uint8Array(buffer);
    });
  }

  /** Tree `specId` stands at the age it was asked for: the worker lets its
   * session go once the work already queued for the tree is done. */
  rest(specId: number): void {
    const tree = this.trees.get(specId);
    if (!tree || tree.standing) return;
    tree.standing = true;
    // A reset cancels this; the session goes with it.
    this.request<"released">({ type: "release", specId }).catch(() => {});
  }

  /** How to grow a standing tree again; none for one a worker holds. */
  private again(specId: number): TreeHistory | undefined {
    const tree = this.trees.get(specId);
    if (!tree?.standing) return undefined;
    return {
      familyJson: tree.family,
      years: tree.years.map(([targetAge, near]) => ({ targetAge, neighborJson: near && JSON.stringify(near) })),
    };
  }

  /** Tree `specId` moves on: a mesh of it as it stands is asked for first,
   * whether it fits or not. */
  private hurry(specId: number): void {
    for (let i = 0; i < this.turns.length;) {
      if (this.turns[i].specId === specId) this.turns.splice(i, 1)[0].go();
      else i++;
    }
  }

  /** Grows tree `specId` to `targetAge` under its neighbours' crowns. */
  async stepTree(
    specId: number,
    familyJson: string,
    targetAge: number,
    neighborhood?: Neighborhood,
  ): Promise<GrownYear> {
    const known = this.trees.get(specId);
    const tree = known ?? { family: familyJson, years: [], standing: false, packed: 0 };
    this.trees.set(specId, tree);
    this.hurry(specId);
    const again = this.again(specId);
    tree.standing = false;
    tree.years.push([targetAge, neighborhood]);
    const { crown, age } = await this.request<"grown">({
      type: "step", specId, targetAge, again,
      familyJson: known ? "" : familyJson,
      neighborJson: neighborhood && JSON.stringify(neighborhood),
    });
    return { crown, age };
  }

  /** Packs the year tree `specId` stands at once the steps already asked of
   * it are done. A step asked later waits for the pack. */
  async packYear(specId: number, pack: PackRequest): Promise<PackedYear> {
    // The tree it was asked of: another may have its number by the answer.
    const tree = this.trees.get(specId);
    const { age, packed, hero, widths } = await this.request<"packed">({
      type: "pack", specId, pack, again: this.again(specId),
    });
    if (tree) [tree.packed, tree.widths] = [packed.byteLength, widths];
    return { age, packed: new Uint8Array(packed), hero: hero && new Uint8Array(hero) };
  }

  /** Whether tree `specId` would be refined at once if it was asked for now. */
  admits(specId: number): boolean {
    return !this.trees.get(specId)?.standing || (!this.turns.length && this.fits(specId));
  }

  /** One that must be grown again waits until it fits beside those being
   * grown again, unless there are none. A worker that grows the forest is
   * there anyway, and lets a full mesh pass the growth it has waiting. */
  private fits(specId: number): boolean {
    if (!this.trees.get(specId)?.standing) return true;
    const slot = this.freest();
    if (slot.grows) return true;
    const near = this.slots.filter(({ running, grows }) => running && !grows);
    if (near.every(({ queue }) => !queue.length)) return true;
    const beside = near.reduce((sum, other) => sum + (other === slot ? 0 : other.mark), 0);
    return !slot.queue.length && beside + Math.max(slot.mark, this.need(specId)) <= NEAR_ROOM;
  }

  private need(specId: number): number {
    return NEED_PER_BYTE * (this.trees.get(specId)?.packed ?? 0);
  }

  /** The full mesh of the year tree `specId` shows. */
  refineHero(specId: number): Promise<HeroMesh> {
    return this.heroSource?.(specId) ?? this.refineNow(specId);
  }

  /** The full mesh of the last year tree `specId` took, once it fits. */
  async refineNow(specId: number): Promise<HeroMesh> {
    const { buffer, age } = await new Promise<ReplyTo<"mesh">>((resolve, reject) => {
      const go = () => resolve(this.request<"mesh">({
        type: "refine", specId, again: this.again(specId), widths: this.trees.get(specId)?.widths,
      }));
      if (this.admits(specId)) go();
      else this.turns.push({ specId, go, reject });
    });
    if (age === undefined) throw new Error("Missing Hero age");
    return { bytes: new Uint8Array(buffer), age };
  }

  /** Lets go of all the worker holds of tree `specId`, which left the
   * forest. Work queued for it before still runs. */
  async release(specId: number): Promise<void> {
    this.hurry(specId);
    const held = this.trees.get(specId)?.standing === false;
    this.trees.delete(specId);
    if (held) await this.request<"released">({ type: "release", specId });
  }

  growFloor(count: number): Promise<Uint8Array> {
    return this.request<"mesh">({ type: "floor", count })
      .then(({ buffer }) => new Uint8Array(buffer));
  }

  private request<K extends Reply["type"]>(job: Job): Promise<ReplyTo<K>> {
    if (this.disposed) return Promise.reject(new Error("Worker pool disposed"));
    const id = job.type === "floor" ? 0 : job.specId;
    const again = job.type !== "step" && "again" in job && job.again;
    const slot = again ? this.freest() : this.slotOf(id);
    const { queue, holds } = slot;
    if (again) slot.mark = Math.max(slot.mark, this.need(id));
    if (job.type === "release") holds.delete(id);
    else if (job.type === "step") {
      holds.add(id);
      slot.spent = true;
    }
    // Only the head has crossed the worker boundary. Pass waiting years
    // of other trees, keeping same-session dependencies and Hero order.
    let at = queue.length;
    if (job.type === "refine") {
      while (at > 1) {
        const before = queue[at - 1].request;
        const passes = before.type !== "floor" && before.type !== "refine";
        if (!passes || before.specId === id) break;
        at--;
      }
    }
    return slot.ask(job, at) as Promise<ReplyTo<K>>;
  }

  private slotOf(specId: number): WorkerSlot {
    return this.slots[this.owner.get(specId) ?? specId % this.size];
  }

  /** The slot with the least work, one whose worker runs before another, and
   * of those the one that already took the most memory. */
  private freest(): WorkerSlot {
    return this.slots.reduce((best, slot) => (slot.work - best.work || best.mark - slot.mark) < 0 ? slot : best);
  }

  clear(): void {
    if (this.disposed) return;
    this.cancel(new Error("Valley reset"));
    this.trees.clear();
    this.owner.clear();
    this.heroSource = null;
    for (const slot of this.slots) slot.clear();
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.cancel(new Error("Worker pool disposed"));
    for (const slot of this.slots) slot.end();
  }
}

export const HERO_LOOKAHEAD_S = 0.8;

// Growing trees already have worker sessions. A standing tree has to grow
// again for its full mesh. Keep just the next upload and one behind it in
// preparation, counting completed meshes waiting for the render thread.
export function heroRequestLimit(growing: boolean, workers: number, ready: number): number {
  if (!growing) return Math.max(0, 2 - ready);
  const limit = Math.max(2, workers);
  return ready < limit ? limit : 0;
}

// The worker can be one summer ahead of the displayed tree, or the
// displayed tree can advance while a result waits for upload budget.
export function discardMismatchedHeroes(
  ready: { treeId: number; age: number }[], placed: PlacedTrees,
) {
  for (let i = ready.length - 1; i >= 0; i--) {
    if (placed.get(ready[i].treeId)?.age !== ready[i].age) ready.splice(i, 1);
  }
}
