import type { CrownSummary, PackRequest, TreeHistory, WorkerRequest, WorkerResponse } from "./landscape-worker";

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

type Job<T = WorkerRequest> = T extends { jobId: number } ? Omit<T, "jobId"> : never;

export type HeroMesh = { bytes: Uint8Array; age: number };
export type PlacedTrees = Map<number, { id: number; age: number }>;

type Reply = Exclude<WorkerResponse, { type: "error" }>;
type ReplyTo<K extends Reply["type"]> = Extract<Reply, { type: K }>;

interface PendingJob {
  request: Exclude<WorkerRequest, { type: "clear" }>;
  resolve: (reply: Reply) => void;
  reject: (err: Error) => void;
}

/** What a tree grew from, kept to grow it again once no worker holds it. */
interface Kept {
  readonly family: string;
  /** Each year's age and neighbourhood; the crowns are shared by reference. */
  readonly years: [age: number, neighborhood?: Neighborhood][];
  /** It stands: its session is gone. */
  standing: boolean;
  /** Bytes of its latest pack. */
  packed: number;
}

/** A place for a worker: it runs while there is work or a session to hold. */
interface Slot {
  worker?: Worker;
  readonly queue: PendingJob[];
  /** Trees whose session it holds. */
  readonly holds: Set<number>;
  /** Its worker grew a share of the forest: its memory is that large. */
  spent: boolean;
  /** The most memory a tree grown again in its worker needed. */
  mark: number;
  idle?: ReturnType<typeof setTimeout>;
}

/** Most workers a pool starts. Each is a whole Wasm instance holding its
 * trees' sessions, and the render thread shows what all of them pack. */
const MAX_WORKERS = 12;
/** Milliseconds an idle worker that grew one tree at a time waits for more.
 * One that held a share of the forest ends as soon as it holds none: Wasm
 * memory never shrinks, so only its end gives the memory back. */
const IDLE_MS = 1000;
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
  private readonly slots: Slot[];
  private readonly trees = new Map<number, Kept>();
  /** The worker each dealt tree lives on (`assign`). */
  private readonly owner = new Map<number, number>();
  /** Standing trees to be refined that did not fit when they were asked for
   * (`refineNow`), the first asked first. */
  private readonly turns: { specId: number; go: () => void; reject: (err: Error) => void }[] = [];
  private nextJobId = 1;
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
    this.slots = Array.from({ length: count }, () => ({ queue: [], holds: new Set<number>(), spent: false, mark: 0 }));
    for (const slot of this.slots) this.start(slot);
  }

  private start(slot: Slot): Worker {
    const { queue } = slot;
    const worker = new Worker(new URL("./landscape-worker.ts", import.meta.url), {
      type: "module",
    });
    worker.onmessage = (ev: MessageEvent<WorkerResponse>) => {
      const msg = ev.data;
      const job = queue[0];
      if (job?.request.jobId !== msg.jobId) return; // reply from a cleared valley
      queue.shift();
      if (queue.length) this.send(slot);
      else this.idle(slot);
      while (this.turns.length && this.fits(this.turns[0].specId)) this.turns.shift()!.go();
      if (msg.type === "error") job.reject(new Error(msg.message));
      else job.resolve(msg);
    };
    worker.onerror = (ev: ErrorEvent) => {
      const err = new Error(ev.message || "Tree worker crashed");
      this.cancel(err);
    };
    slot.worker = worker;
    return worker;
  }

  /** Hands the job at the head of the queue to its worker. */
  private send(slot: Slot): void {
    clearTimeout(slot.idle);
    (slot.worker ?? this.start(slot)).postMessage(slot.queue[0].request);
  }

  /** Ends a worker that nothing needs, unless work comes first. */
  private idle(slot: Slot): void {
    clearTimeout(slot.idle);
    if (slot.holds.size) return;
    const end = () => {
      slot.worker?.terminate();
      slot.worker = undefined;
      slot.spent = false;
      slot.mark = 0;
    };
    if (slot.spent) end();
    else slot.idle = setTimeout(end, IDLE_MS);
  }

  get size(): number {
    return this.slots.length;
  }

  private cancel(err: Error): void {
    for (const { queue } of this.slots) {
      for (const job of queue) job.reject(err);
      queue.length = 0;
    }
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
    this.trees.set(specId, { family: familyJson, years: [[horizon]], standing: false, packed: 0 });
    const mesh = this.request<"mesh">({ type: "grow", specId, familyJson });
    this.rest(specId);
    return mesh.then(({ buffer }) => {
      this.weigh(specId, buffer);
      return new Uint8Array(buffer);
    });
  }

  private weigh(specId: number, { byteLength }: ArrayBuffer): void {
    const tree = this.trees.get(specId);
    if (tree) tree.packed = byteLength;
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
    const { age, packed, hero } = await this.request<"packed">({
      type: "pack", specId, pack, again: this.again(specId),
    });
    this.weigh(specId, packed);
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
    const grows = ({ holds, queue }: Slot) => holds.size > 0 || queue.some(({ request }) => request.type === "grow");
    const slot = this.freest();
    if (grows(slot)) return true;
    const near = this.slots.filter((other) => other.worker && !grows(other));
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
      const go = () => resolve(this.request<"mesh">({ type: "refine", specId, again: this.again(specId) }));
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
    const jobId = this.nextJobId++;
    return new Promise<Reply>((resolve, reject) => {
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
      queue.splice(at, 0, { request: { ...job, jobId }, resolve, reject });
      if (at === 0) this.send(slot);
    }) as Promise<ReplyTo<K>>;
  }

  private slotOf(specId: number): Slot {
    return this.slots[this.owner.get(specId) ?? specId % this.size];
  }

  /** The slot with the least work, one whose worker runs before another, and
   * of those the one that already took the most memory. */
  private freest(): Slot {
    const work = ({ worker, queue }: Slot) => queue.length + (worker ? 0 : 0.5);
    return this.slots.reduce((best, slot) => (work(slot) - work(best) || best.mark - slot.mark) < 0 ? slot : best);
  }

  clear(): void {
    if (this.disposed) return;
    this.cancel(new Error("Valley reset"));
    this.trees.clear();
    this.owner.clear();
    this.heroSource = null;
    const req: WorkerRequest = { type: "clear" };
    for (const slot of this.slots) {
      slot.holds.clear();
      slot.worker?.postMessage(req);
      slot.spent = false; // the next valley grows in it
      this.idle(slot);
    }
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.cancel(new Error("Worker pool disposed"));
    for (const { worker, idle } of this.slots) {
      clearTimeout(idle);
      worker?.terminate();
    }
  }
}

export const HERO_LOOKAHEAD_S = 0.8;

// The worker can be one summer ahead of the displayed tree, or the
// displayed tree can advance while a result waits for upload budget.
export function discardMismatchedHeroes(
  ready: { treeId: number; age: number }[], placed: PlacedTrees,
) {
  for (let i = ready.length - 1; i >= 0; i--) {
    if (placed.get(ready[i].treeId)?.age !== ready[i].age) ready.splice(i, 1);
  }
}
