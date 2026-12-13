import init, {
  inspectColliders,
  PreparedExport,
} from "./export-wasm/telperion_studio_export.js";

export type DetailLevel = "full" | "balanced" | "light";

export interface WorkerExportOptions {
  skin: boolean;
  foliage: boolean;
  colliders: boolean;
  woodDetail: DetailLevel;
  foliageDetail: DetailLevel;
}

export interface WorkerExportSummary {
  woodTriangles: number;
  foliageTriangles: number;
  foliageElementTriangles: number;
  foliageInstances: number;
  capsuleCount: number;
  maxFitErrorM: number | null;
  jointCount: number;
  estimatedBytes: number;
  estimatedPeakBytes?: number;
}

export type WorkerRequest =
  | { type: "inspectColliders"; requestId: number; revision: number; wire: string }
  | {
      type: "prepare";
      requestId: number;
      revision: number;
      wire: string;
      options: WorkerExportOptions;
    }
  | { type: "encode"; requestId: number; revision: number; preparedId: number }
  | { type: "release" };

export type WorkerResponse =
  | { type: "progress"; requestId: number; revision: number; stage: string }
  | {
      type: "colliders";
      requestId: number;
      revision: number;
      count: number;
      maxFitErrorM: number | null;
      geometry: Float32Array;
      runs: Uint32Array;
      orders: Uint32Array;
      parents: Uint32Array;
      loadMs: number;
      durationMs: number;
    }
  | {
      type: "prepared";
      requestId: number;
      revision: number;
      preparedId: number;
      summary: WorkerExportSummary;
      loadMs: number;
      durationMs: number;
    }
  | {
      type: "encoded";
      requestId: number;
      revision: number;
      preparedId: number;
      buffer: ArrayBuffer;
      byteLength: number;
      durationMs: number;
    }
  | { type: "error"; requestId: number; revision: number; message: string };

let ready: Promise<void> | null = null;
let loaded = false;
let nextPreparedId = 1;
let current: {
  preparedId: number;
  revision: number;
  wire: string;
  prepared: PreparedExport;
} | null = null;

function releasePrepared(): void {
  if (current !== null) {
    current.prepared.free();
    current = null;
  }
}

async function ensureModule(requestId: number, revision: number): Promise<number> {
  if (loaded) return 0;
  post({ type: "progress", requestId, revision, stage: "Loading exporter" });
  const started = performance.now();
  ready ??= init({
    module_or_path: new URL("./telperion-studio-export.wasm", import.meta.url),
  }).then(
    () => {
      loaded = true;
    },
    (error) => {
      ready = null;
      throw error;
    },
  );
  await ready;
  return performance.now() - started;
}

function post(message: WorkerResponse, transfer?: Transferable[]): void {
  if (transfer && transfer.length > 0) {
    self.postMessage(message, transfer);
  } else {
    self.postMessage(message);
  }
}

self.onmessage = async ({ data }: MessageEvent<WorkerRequest>) => {
  if (data.type === "release") {
    releasePrepared();
    return;
  }
  const { requestId, revision } = data;
  try {
    const loadMs = await ensureModule(requestId, revision);
    if (data.type === "inspectColliders") {
      post({ type: "progress", requestId, revision, stage: "Fitting capsules" });
      const started = performance.now();
      const reuse =
        current !== null &&
        current.revision === revision &&
        current.wire === data.wire &&
        current.prepared.hasColliders();
      const inspection = reuse
        ? current!.prepared.takeInspection()
        : inspectColliders(data.wire);
      try {
        const count = inspection.count();
        const maxFitErrorM = inspection.maxFitErrorM() ?? null;
        const geometry = inspection.takeGeometry();
        const runs = inspection.takeRuns();
        const orders = inspection.takeOrders();
        const parents = inspection.takeParents();
        const durationMs = performance.now() - started;
        post(
          {
            type: "colliders",
            requestId,
            revision,
            count,
            maxFitErrorM,
            geometry,
            runs,
            orders,
            parents,
            loadMs,
            durationMs,
          },
          [geometry.buffer, runs.buffer, orders.buffer, parents.buffer],
        );
      } finally {
        inspection.free();
      }
      return;
    }

    if (data.type === "prepare") {
      releasePrepared();
      post({ type: "progress", requestId, revision, stage: "Growing tree" });
      const started = performance.now();
      const prepared = PreparedExport.prepare(data.wire, JSON.stringify(data.options));
      const preparedId = nextPreparedId++;
      current = { preparedId, revision, wire: data.wire, prepared };
      const summary = JSON.parse(prepared.summaryJson()) as WorkerExportSummary;
      const durationMs = performance.now() - started;
      post({
        type: "prepared",
        requestId,
        revision,
        preparedId,
        summary,
        loadMs,
        durationMs,
      });
      return;
    }

    if (data.type === "encode") {
      if (
        current === null ||
        current.preparedId !== data.preparedId ||
        current.revision !== revision
      ) {
        throw new Error("Prepared export is no longer current; prepare again.");
      }
      post({ type: "progress", requestId, revision, stage: "Writing GLB" });
      const started = performance.now();
      const bytes = current.prepared.encodeGlb();
      const buffer = bytes.buffer as ArrayBuffer;
      const durationMs = performance.now() - started;
      post(
        {
          type: "encoded",
          requestId,
          revision,
          preparedId: data.preparedId,
          buffer,
          byteLength: bytes.byteLength,
          durationMs,
        },
        [buffer],
      );
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    post({ type: "error", requestId, revision, message });
  }
};
