import type {
  DetailLevel,
  WorkerExportOptions,
  WorkerExportSummary,
  WorkerRequest,
  WorkerResponse,
} from "./export-worker";

export type { DetailLevel, WorkerExportOptions, WorkerExportSummary };

/** Locked operator defaults: Static wood (Skinned rig opt-in), Foliage on,
 *  Colliders on, Full wood and foliage detail. */
export const DEFAULT_EXPORT_OPTIONS: WorkerExportOptions = {
  skin: false,
  foliage: true,
  colliders: true,
  woodDetail: "full",
  foliageDetail: "full",
};

/** Immutable snapshot of the latest accepted tree on the Studio stage. */
export interface SpecimenSnapshot {
  revision: number;
  wire: string;
  name: string;
  age: number;
  seed: number;
  exploring: boolean;
  custom: boolean;
}

export interface ColliderInspectionResult {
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

export interface PreparedExportResult {
  revision: number;
  preparedId: number;
  summary: WorkerExportSummary;
  loadMs: number;
  durationMs: number;
}

export interface EncodedGlbResult {
  revision: number;
  preparedId: number;
  buffer: ArrayBuffer;
  byteLength: number;
  durationMs: number;
}

export interface ExportDiagnostics {
  workersCreated: number;
  workersActive: number;
  activeUrls: number;
  fitsCompleted: number;
  preparesCompleted: number;
  encodesCompleted: number;
  lastLoadMs: number | null;
  lastFitMs: number | null;
  lastPrepareMs: number | null;
  lastEncodeMs: number | null;
}

declare global {
  interface Window {
    telperionExportDiagnostics?: ExportDiagnostics;
  }
}

export interface WorkerLike {
  onmessage: ((event: MessageEvent<WorkerResponse>) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
  onmessageerror?: ((event: MessageEvent) => void) | null;
  postMessage(message: WorkerRequest): void;
  terminate(): void;
}

export type WorkerFactory = () => WorkerLike;

export class ExportCancelledError extends Error {
  constructor(message = "Export cancelled") {
    super(message);
    this.name = "ExportCancelledError";
  }
}

/** Converts a display name into a clean lowercase slug for default filenames. */
export function slugifyName(name: string, fallback: string): string {
  const cleaned = name
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return cleaned || fallback;
}

/** Derives `<species-or-look-slug>-<age>y-seed-<seed>.glb` from an accepted specimen. */
export function deriveFilename(
  specimen: Pick<SpecimenSnapshot, "name" | "age" | "seed" | "exploring" | "custom">,
): string {
  const fallback = specimen.exploring ? "tree-space" : "custom-tree";
  const rawName = specimen.exploring
    ? "tree-space"
    : specimen.custom && (!specimen.name || specimen.name === "Custom tree")
      ? "custom-tree"
      : specimen.name;
  const slug = slugifyName(rawName, fallback);
  const age = Math.max(1, Math.round(specimen.age));
  const seed = Math.trunc(specimen.seed);
  return `${slug}-${age}y-seed-${seed}.glb`;
}

/** Sanitizes user-edited filenames: strips separators/control chars and keeps one `.glb`. */
export function sanitizeFilename(raw: string, fallback: string): string {
  const withoutControls = raw
    // eslint-disable-next-line no-control-regex
    .replace(/[\x00-\x1f\x7f]/g, "")
    .replace(/[\\/<>:"|?*]+/g, "-")
    .replace(/-+/g, "-")
    .trim();
  const base = withoutControls
    .replace(/(?:\.glb)+$/i, "")
    .replace(/^[.-]+|[.-]+$/g, "")
    .trim();
  if (!base) {
    return fallback.toLowerCase().endsWith(".glb") ? fallback : `${fallback}.glb`;
  }
  return `${base}.glb`;
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes < 1024) return `${Math.round(bytes)} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function formatFitErrorCm(metres: number | null): string {
  if (metres === null || !Number.isFinite(metres)) return "unavailable";
  return `${(metres * 100).toFixed(1)} cm`;
}

export interface DownloadHandle {
  url: string;
  filename: string;
  byteLength: number;
  trigger(): void;
  revoke(): void;
}

export interface DownloadEnv {
  createBlob?: (buffer: ArrayBuffer) => Blob;
  createObjectURL?: (blob: Blob) => string;
  revokeObjectURL?: (url: string) => void;
  triggerLink?: (url: string, filename: string) => void;
}

/** Builds a `model/gltf-binary` Blob + object URL and triggers a browser download. */
export function createGlbDownload(
  buffer: ArrayBuffer,
  filename: string,
  env: DownloadEnv = {},
): DownloadHandle {
  const makeBlob =
    env.createBlob ?? ((buf: ArrayBuffer) => new Blob([buf], { type: "model/gltf-binary" }));
  const makeUrl = env.createObjectURL ?? ((blob: Blob) => URL.createObjectURL(blob));
  const freeUrl = env.revokeObjectURL ?? ((url: string) => URL.revokeObjectURL(url));
  const click =
    env.triggerLink ??
    ((url: string, name: string) => {
      const link = document.createElement("a");
      link.href = url;
      link.download = name;
      link.style.display = "none";
      document.body.appendChild(link);
      link.click();
      link.remove();
    });

  const blob = makeBlob(buffer);
  const url = makeUrl(blob);
  let revoked = false;
  return {
    url,
    filename,
    byteLength: buffer.byteLength,
    trigger() {
      if (revoked) throw new Error("Download URL has been released.");
      click(url, filename);
    },
    revoke() {
      if (revoked) return;
      revoked = true;
      freeUrl(url);
    },
  };
}

interface PendingRequest {
  requestId: number;
  revision: number;
  onProgress?: (stage: string) => void;
  resolve: (value: unknown) => void;
  reject: (reason: unknown) => void;
}

function defaultFactory(): WorkerLike {
  return new Worker(new URL("./export-worker.ts", import.meta.url), { type: "module" });
}

/** Dedicated lazy Web Worker client with explicit cancellation, revision guards,
 *  and linear-memory reclamation via termination. */
export class ExportWorkerClient {
  private readonly factory: WorkerFactory;
  private worker: WorkerLike | null = null;
  private nextRequestId = 1;
  private pending: PendingRequest | null = null;
  private activeDownloads = new Set<DownloadHandle>();
  private readonly metrics: ExportDiagnostics = {
    workersCreated: 0,
    workersActive: 0,
    activeUrls: 0,
    fitsCompleted: 0,
    preparesCompleted: 0,
    encodesCompleted: 0,
    lastLoadMs: null,
    lastFitMs: null,
    lastPrepareMs: null,
    lastEncodeMs: null,
  };

  constructor(factory: WorkerFactory = defaultFactory) {
    this.factory = factory;
    this.publish();
  }

  private publish(): void {
    if (typeof window !== "undefined") {
      window.telperionExportDiagnostics = { ...this.metrics };
    }
  }

  diagnostics(): ExportDiagnostics {
    return { ...this.metrics };
  }

  private ensureWorker(): WorkerLike {
    if (this.worker !== null) return this.worker;
    const worker = this.factory();
    this.metrics.workersCreated += 1;
    this.metrics.workersActive = 1;
    this.publish();
    worker.onmessage = (event: MessageEvent<WorkerResponse>) => {
      this.handleMessage(event.data);
    };
    worker.onerror = (event: ErrorEvent) => {
      const message =
        event?.message || "The export worker encountered a runtime error and was reset.";
      this.failAndReset(new Error(message));
    };
    worker.onmessageerror = () => {
      this.failAndReset(new Error("The export worker returned an unreadable message."));
    };
    this.worker = worker;
    return worker;
  }

  private handleMessage(msg: WorkerResponse): void {
    const req = this.pending;
    if (req === null || req.requestId !== msg.requestId) return;
    if (msg.type === "progress") {
      req.onProgress?.(msg.stage);
      return;
    }
    this.pending = null;
    if (msg.type === "error") {
      // Always reset the worker after a runtime/Wasm error so retries never
      // reuse a trapped or memory-exhausted Wasm instance.
      this.terminateWorkerOnly();
      req.reject(new Error(msg.message));
      return;
    }
    if (msg.type === "colliders") {
      this.metrics.fitsCompleted += 1;
      if (msg.loadMs > 0) this.metrics.lastLoadMs = msg.loadMs;
      this.metrics.lastFitMs = msg.durationMs;
      this.publish();
      req.resolve({
        revision: msg.revision,
        count: msg.count,
        maxFitErrorM: msg.maxFitErrorM,
        geometry: msg.geometry,
        runs: msg.runs,
        orders: msg.orders,
        parents: msg.parents,
        loadMs: msg.loadMs,
        durationMs: msg.durationMs,
      } satisfies ColliderInspectionResult);
      return;
    }
    if (msg.type === "prepared") {
      this.metrics.preparesCompleted += 1;
      if (msg.loadMs > 0) this.metrics.lastLoadMs = msg.loadMs;
      this.metrics.lastPrepareMs = msg.durationMs;
      this.publish();
      req.resolve({
        revision: msg.revision,
        preparedId: msg.preparedId,
        summary: msg.summary,
        loadMs: msg.loadMs,
        durationMs: msg.durationMs,
      } satisfies PreparedExportResult);
      return;
    }
    if (msg.type === "encoded") {
      this.metrics.encodesCompleted += 1;
      this.metrics.lastEncodeMs = msg.durationMs;
      this.publish();
      req.resolve({
        revision: msg.revision,
        preparedId: msg.preparedId,
        buffer: msg.buffer,
        byteLength: msg.byteLength,
        durationMs: msg.durationMs,
      } satisfies EncodedGlbResult);
    }
  }

  private failAndReset(error: Error): void {
    const req = this.pending;
    this.pending = null;
    this.terminateWorkerOnly();
    req?.reject(error);
  }

  private terminateWorkerOnly(): void {
    if (this.worker !== null) {
      this.worker.onmessage = null;
      this.worker.onerror = null;
      this.worker.terminate();
      this.worker = null;
      this.metrics.workersActive = 0;
      this.publish();
    }
  }

  private send<T>(
    build: (requestId: number) => WorkerRequest,
    revision: number,
    onProgress?: (stage: string) => void,
  ): Promise<T> {
    if (this.pending !== null) {
      // Terminate synchronous obsolete work immediately so the new request starts promptly.
      this.cancel("Superseded by a newer request");
    }
    const requestId = this.nextRequestId++;
    return new Promise<T>((resolve, reject) => {
      let worker: WorkerLike;
      try {
        worker = this.ensureWorker();
      } catch (error) {
        this.terminateWorkerOnly();
        reject(error instanceof Error ? error : new Error(String(error)));
        return;
      }
      this.pending = {
        requestId,
        revision,
        onProgress,
        resolve: resolve as (v: unknown) => void,
        reject,
      };
      try {
        worker.postMessage(build(requestId));
      } catch (error) {
        this.pending = null;
        this.terminateWorkerOnly();
        reject(error instanceof Error ? error : new Error(String(error)));
      }
    });
  }

  inspectColliders(
    revision: number,
    wire: string,
    onProgress?: (stage: string) => void,
  ): Promise<ColliderInspectionResult> {
    return this.send(
      (requestId) => ({ type: "inspectColliders", requestId, revision, wire }),
      revision,
      onProgress,
    );
  }

  prepare(
    revision: number,
    wire: string,
    options: WorkerExportOptions,
    onProgress?: (stage: string) => void,
  ): Promise<PreparedExportResult> {
    return this.send(
      (requestId) => ({ type: "prepare", requestId, revision, wire, options }),
      revision,
      onProgress,
    );
  }

  encode(
    revision: number,
    preparedId: number,
    onProgress?: (stage: string) => void,
  ): Promise<EncodedGlbResult> {
    return this.send(
      (requestId) => ({ type: "encode", requestId, revision, preparedId }),
      revision,
      onProgress,
    );
  }

  /** Cancels in-flight work and terminates the worker to reclaim Wasm memory. */
  cancel(reason = "Export cancelled"): void {
    const req = this.pending;
    this.pending = null;
    this.terminateWorkerOnly();
    req?.reject(new ExportCancelledError(reason));
  }

  /** Releases Wasm linear memory by terminating an idle worker while keeping
   *  active Blob download URLs intact for "Download again". */
  reclaimMemory(): void {
    if (this.pending === null) {
      this.terminateWorkerOnly();
    }
  }

  /** Releases prepared state inside a running worker without killing it. */
  releasePrepared(): void {
    if (this.worker !== null && this.pending === null) {
      this.worker.postMessage({ type: "release" });
    }
  }

  /** Tracks an object URL download so disposal/replacement revokes it deterministically. */
  registerDownload(handle: DownloadHandle): DownloadHandle {
    this.activeDownloads.add(handle);
    this.metrics.activeUrls = this.activeDownloads.size;
    this.publish();
    const originalRevoke = handle.revoke.bind(handle);
    handle.revoke = () => {
      if (this.activeDownloads.delete(handle)) {
        this.metrics.activeUrls = this.activeDownloads.size;
        this.publish();
      }
      originalRevoke();
    };
    return handle;
  }

  revokeDownloads(): void {
    for (const handle of [...this.activeDownloads]) {
      handle.revoke();
    }
  }

  /** Terminates any active worker and revokes all active download URLs. */
  dispose(): void {
    this.cancel("Studio unmounted");
    this.revokeDownloads();
  }
}
