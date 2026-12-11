import type { CrownSummary, WorkerRequest, WorkerResponse } from "./landscape-worker";

export type Placement = [x: number, y: number, z: number, yaw: number];
type Neighborhood = [Placement, [Placement, CrownSummary][]];

export interface WaveMesh {
  readonly bytes: Uint8Array;
  readonly crown: CrownSummary;
}

type Job<T = WorkerRequest> = T extends { jobId: number } ? Omit<T, "jobId"> : never;

type WorkerMesh = { bytes: Uint8Array; crown: CrownSummary | null };

interface PendingJob {
  resolve: (mesh: WorkerMesh) => void;
  reject: (err: Error) => void;
}

/**
 * Pool of module Web Workers that run `GrowthSession` coarse generation and
 * retained-session Hero refinement off the browser render thread.
 */
export class LandscapeWorkerPool {
  private readonly workers: Worker[];
  private readonly pending = new Map<number, PendingJob>();
  private nextJobId = 1;
  private disposed = false;

  constructor(workerCount?: number) {
    const cores =
      typeof navigator !== "undefined" && typeof navigator.hardwareConcurrency === "number"
        ? navigator.hardwareConcurrency
        : 4;
    const count = workerCount ?? Math.min(6, Math.max(2, cores - 1));
    this.workers = Array.from({ length: count }, () => {
      const worker = new Worker(new URL("./landscape-worker.ts", import.meta.url), {
        type: "module",
      });
      worker.onmessage = (ev: MessageEvent<WorkerResponse>) => {
        const msg = ev.data;
        const job = this.pending.get(msg.jobId);
        if (!job) return;
        this.pending.delete(msg.jobId);
        if (msg.type === "mesh") {
          job.resolve({ bytes: new Uint8Array(msg.buffer), crown: msg.crown });
        } else {
          job.reject(new Error(msg.message));
        }
      };
      worker.onerror = (ev: ErrorEvent) => {
        const err = new Error(ev.message || "Tree worker crashed");
        for (const [id, job] of this.pending) {
          this.pending.delete(id);
          job.reject(err);
        }
      };
      return worker;
    });
  }

  get size(): number {
    return this.workers.length;
  }

  private owner(specId: number): Worker {
    return this.workers[specId % this.workers.length];
  }

  growCoarse(
    specId: number,
    familyJson: string,
    foliagePrefix: number,
    minWoodRadius: number,
  ): Promise<Uint8Array> {
    return this.request({ type: "grow", specId, familyJson, foliagePrefix, minWoodRadius })
      .then(({ bytes }) => bytes);
  }

  async advanceTreeCoarse(
    specId: number,
    familyJson: string,
    targetAge: number,
    foliagePrefix: number,
    minWoodRadius: number,
    neighborhood?: Neighborhood,
  ): Promise<WaveMesh> {
    const { bytes, crown } = await this.request({
      type: "grow", specId, familyJson, targetAge, foliagePrefix, minWoodRadius,
      neighborJson: JSON.stringify(neighborhood),
    });
    if (!crown) throw new Error("Missing growth wave crown");
    return { bytes, crown };
  }

  refineHero(specId: number): Promise<Uint8Array> {
    return this.request({ type: "refine", specId }).then(({ bytes }) => bytes);
  }

  growFloor(count: number): Promise<Uint8Array> {
    return this.request({ type: "floor", count }).then(({ bytes }) => bytes);
  }

  private request(job: Job): Promise<WorkerMesh> {
    if (this.disposed) return Promise.reject(new Error("Worker pool disposed"));
    const jobId = this.nextJobId++;
    return new Promise((resolve, reject) => {
      this.pending.set(jobId, { resolve, reject });
      const req: WorkerRequest = { ...job, jobId };
      this.owner(job.type === "floor" ? 0 : job.specId).postMessage(req);
    });
  }

  clear(): void {
    if (this.disposed) return;
    for (const job of this.pending.values()) job.reject(new Error("Valley reset"));
    this.pending.clear();
    const req: WorkerRequest = { type: "clear" };
    for (const worker of this.workers) {
      worker.postMessage(req);
    }
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    const err = new Error("Worker pool disposed");
    for (const [, job] of this.pending) {
      job.reject(err);
    }
    this.pending.clear();
    for (const worker of this.workers) {
      worker.terminate();
    }
  }
}
