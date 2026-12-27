import type { CutOutcome, CutRegion, Obstacle } from "@telperion/render/environment";
import {
  validateGrowthResponse,
  type GrowthWorkerRequest,
  type GrowthWorkerResponse,
} from "./growth-protocol";

/* ------------------------------------------------------------------ *
 * STUDIO GROWTH WORKER CLIENT
 *
 * Owns one dedicated Studio growth Web Worker, tracks in-flight RPCs
 * by monotonic requestId, validates every worker response at the
 * postMessage boundary, and cancels superseded work cleanly without
 * piling up a backlog.
 * ------------------------------------------------------------------ */

export interface WorkerLike {
  postMessage(message: GrowthWorkerRequest): void;
  terminate(): void;
  onmessage: ((event: MessageEvent<unknown>) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
}

export interface StepPacket {
  readonly buffer: ArrayBuffer;
  readonly committed: number;
  readonly horizon: number;
  readonly pickBuffer?: ArrayBuffer;
}

export interface GrowthClient {
  build(familyWire: string, includeWindMaps: boolean): Promise<ArrayBuffer>;
  beginGrowth(familyWire: string): Promise<number>;
  setObstacles(obstacles: readonly Obstacle[]): Promise<void>;
  growTo(age: number): Promise<number>;
  cut(region: CutRegion): Promise<CutOutcome>;
  step(
    at: number,
    unfolding: boolean,
    includeWindMaps: boolean,
    includePickWood: boolean,
  ): Promise<StepPacket>;
  release(): void;
  dispose(): void;
}

interface Pending {
  resolve: (response: GrowthWorkerResponse) => void;
  reject: (error: Error) => void;
}

export function phonePreviewWorker(): WorkerLike {
  return new Worker(new URL("./growth-worker.ts", import.meta.url), { type: "module", name: "phone-preview" });
}

function defaultWorkerFactory(): WorkerLike {
  return new Worker(new URL("./growth-worker.ts", import.meta.url), { type: "module" });
}

/** The generator answered, and will not grow this tree. Any other error is the worker's own. */
export class GrowthRefused extends Error {}

export class GrowthWorkerClient implements GrowthClient {
  private worker: WorkerLike | null = null;
  private disposed = false;
  private nextId = 1;
  private pending = new Map<number, Pending>();
  private readonly factory: () => WorkerLike;

  constructor(factory: () => WorkerLike = defaultWorkerFactory) {
    this.factory = factory;
  }

  private ensureWorker(): WorkerLike {
    if (this.disposed) {
      throw new Error("Studio growth worker has been disposed.");
    }
    if (this.worker !== null) return this.worker;
    const worker = this.factory();
    worker.onmessage = (event: MessageEvent<unknown>) => {
      const response = validateGrowthResponse(event.data);
      if (response === null) {
        const raw = event.data as { requestId?: unknown } | null;
        if (
          typeof raw === "object" &&
          raw !== null &&
          typeof raw.requestId === "number" &&
          Number.isSafeInteger(raw.requestId)
        ) {
          const entry = this.pending.get(raw.requestId);
          if (entry) {
            this.pending.delete(raw.requestId);
            entry.reject(new Error("Malformed studio growth worker response."));
          }
        }
        return;
      }
      const entry = this.pending.get(response.requestId);
      if (!entry) return;
      this.pending.delete(response.requestId);
      if (response.type === "error") {
        entry.reject(response.fault ? new Error(response.message) : new GrowthRefused(response.message));
      } else {
        entry.resolve(response);
      }
    };
    worker.onerror = (event: ErrorEvent) => {
      const message = event.message || "Studio growth worker failed unexpectedly.";
      this.failAll(new Error(message));
      this.worker?.terminate();
      this.worker = null;
    };
    this.worker = worker;
    return worker;
  }

  private failAll(error: Error): void {
    const entries = [...this.pending.values()];
    this.pending.clear();
    for (const entry of entries) entry.reject(error);
  }

  private send<T extends GrowthWorkerResponse["type"]>(
    buildRequest: (requestId: number) => GrowthWorkerRequest,
    expectedType: T,
  ): Promise<Extract<GrowthWorkerResponse, { type: T }>> {
    const worker = this.ensureWorker();
    const requestId = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(requestId, {
        resolve: (response) => {
          if (response.type !== expectedType) {
            reject(new Error(`Unexpected worker response "${response.type}" (expected "${expectedType}").`));
            return;
          }
          resolve(response as Extract<GrowthWorkerResponse, { type: T }>);
        },
        reject,
      });
      try {
        worker.postMessage(buildRequest(requestId));
      } catch (error) {
        this.pending.delete(requestId);
        reject(error instanceof Error ? error : new Error(String(error)));
      }
    });
  }

  async build(familyWire: string, includeWindMaps: boolean): Promise<ArrayBuffer> {
    const res = await this.send(
      (requestId) => ({ type: "build", requestId, familyWire, includeWindMaps }),
      "packet",
    );
    return res.buffer;
  }

  /** Builds the family without drawing it and returns its measures (species_metrics), with the shape's digest. */
  async measure(familyWire: string): Promise<Record<string, unknown>> {
    const res = await this.send((requestId) => ({ type: "measure", requestId, familyWire }), "measured");
    return JSON.parse(res.metricsJson) as Record<string, unknown>;
  }

  /** Grows the family as it is drawn and returns the few measures a sheet
   *  chooses by. A `build` of the same family that follows does not grow it again. */
  async glimpse(familyWire: string): Promise<Record<string, unknown>> {
    const res = await this.send((requestId) => ({ type: "glimpse", requestId, familyWire }), "measured");
    return JSON.parse(res.metricsJson) as Record<string, unknown>;
  }

  async beginGrowth(familyWire: string): Promise<number> {
    const res = await this.send(
      (requestId) => ({ type: "beginGrowth", requestId, familyWire }),
      "begun",
    );
    return res.horizon;
  }

  async setObstacles(obstacles: readonly Obstacle[]): Promise<void> {
    const obstaclesJson = JSON.stringify(obstacles);
    await this.send(
      (requestId) => ({ type: "setObstacles", requestId, obstaclesJson }),
      "ok",
    );
  }

  async growTo(age: number): Promise<number> {
    const res = await this.send(
      (requestId) => ({ type: "growTo", requestId, age }),
      "ok",
    );
    if (res.committed === undefined) {
      throw new Error("Studio growth worker omitted committed year for growTo.");
    }
    return res.committed;
  }

  async cut(region: CutRegion): Promise<CutOutcome> {
    const regionJson = JSON.stringify(region);
    const res = await this.send(
      (requestId) => ({ type: "cut", requestId, regionJson }),
      "cut",
    );
    return res.outcome;
  }

  async step(
    at: number,
    unfolding: boolean,
    includeWindMaps: boolean,
    includePickWood: boolean,
  ): Promise<StepPacket> {
    const res = await this.send(
      (requestId) => ({
        type: "step",
        requestId,
        at,
        unfolding,
        includeWindMaps,
        includePickWood,
      }),
      "packet",
    );
    if (res.committed === undefined || res.horizon === undefined) {
      throw new Error("Studio growth worker omitted growth metadata for step.");
    }
    if (includePickWood && res.pickBuffer === undefined) {
      throw new Error("Studio growth worker omitted requested wood-pick snapshot.");
    }
    return {
      buffer: res.buffer,
      committed: res.committed,
      horizon: res.horizon,
      pickBuffer: res.pickBuffer,
    };
  }

  /** Starts the worker and its module ahead, so the first tree does not wait
   *  for them. Where none starts, the first tree asked for says so. */
  warm(): void {
    try { this.ensureWorker(); } catch { return; }
    this.release();
  }

  release(): void {
    if (this.worker === null || this.disposed) return;
    try {
      this.worker.postMessage({ type: "release" });
    } catch {
      // Worker may already be terminating.
    }
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.stop();
  }

  /** Interrupt a synchronous build. A later request starts a fresh worker. */
  stop(): void {
    this.failAll(new Error("Studio growth worker disposed."));
    if (this.worker !== null) {
      this.worker.onerror = this.worker.onmessage = null;
      this.worker.terminate();
      this.worker = null;
    }
  }
}
