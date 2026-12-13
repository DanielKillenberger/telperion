import { describe, expect, it, vi } from "vitest";
import {
  createGlbDownload,
  DEFAULT_EXPORT_OPTIONS,
  deriveFilename,
  ExportCancelledError,
  ExportWorkerClient,
  formatBytes,
  formatFitErrorCm,
  sanitizeFilename,
  type WorkerLike,
} from "./export-client";
import type { WorkerRequest, WorkerResponse } from "./export-worker";

class MockWorker implements WorkerLike {
  onmessage: ((event: MessageEvent<WorkerResponse>) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  onmessageerror: ((event: MessageEvent) => void) | null = null;
  posted: WorkerRequest[] = [];
  terminated = false;

  postMessage(message: WorkerRequest): void {
    this.posted.push(message);
  }

  terminate(): void {
    this.terminated = true;
  }

  emit(data: WorkerResponse): void {
    this.onmessage?.({ data } as MessageEvent<WorkerResponse>);
  }

  fail(message: string): void {
    this.onerror?.({ message } as ErrorEvent);
  }
}

describe("Studio export defaults and naming", () => {
  it("uses operator-locked defaults (static wood, foliage on, colliders on, full detail)", () => {
    expect(DEFAULT_EXPORT_OPTIONS).toEqual({
      skin: false,
      foliage: true,
      colliders: true,
      woodDetail: "full",
      foliageDetail: "full",
    });
  });

  it("derives and sanitizes filenames across species, custom, and explore specimens", () => {
    expect(
      deriveFilename({ name: "Oregon White Oak", age: 80, seed: 42, exploring: false, custom: false }),
    ).toBe("oregon-white-oak-80y-seed-42.glb");
    expect(
      deriveFilename({ name: "Tree-Space Blend", age: 50, seed: 7, exploring: true, custom: false }),
    ).toBe("tree-space-50y-seed-7.glb");
    expect(
      deriveFilename({ name: "Custom tree", age: 25, seed: 9, exploring: false, custom: true }),
    ).toBe("custom-tree-25y-seed-9.glb");

    expect(sanitizeFilename("  ../weird/tree:name*.glb.glb ", "fallback.glb")).toBe(
      "weird-tree-name.glb",
    );
    expect(sanitizeFilename("oak\x00\x1f-80y", "fallback.glb")).toBe("oak-80y.glb");
    expect(sanitizeFilename("   .glb  ", "oregon-white-oak-80y-seed-42.glb")).toBe(
      "oregon-white-oak-80y-seed-42.glb",
    );
  });

  it("formats byte sizes and measured fit errors cleanly", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(10 * 1024)).toBe("10.0 KB");
    expect(formatBytes(10.9 * 1024 * 1024)).toBe("10.9 MB");
    expect(formatFitErrorCm(0.018)).toBe("1.8 cm");
    expect(formatFitErrorCm(0)).toBe("0.0 cm");
    expect(formatFitErrorCm(null)).toBe("unavailable");
  });
});

describe("ExportWorkerClient lifecycle, cancellation, stale replies, and refusal recovery", () => {
  it("stays dormant with zero workers until first request, then runs progress and completion", async () => {
    const workers: MockWorker[] = [];
    const client = new ExportWorkerClient(() => {
      const w = new MockWorker();
      workers.push(w);
      return w;
    });

    expect(client.diagnostics().workersCreated).toBe(0);
    expect(client.diagnostics().workersActive).toBe(0);

    const stages: string[] = [];
    const pending = client.inspectColliders(1, '{"age":15}', (s) => stages.push(s));
    expect(workers).toHaveLength(1);
    expect(client.diagnostics().workersCreated).toBe(1);
    expect(client.diagnostics().workersActive).toBe(1);

    const req = workers[0].posted[0];
    expect(req.type).toBe("inspectColliders");
    if (req.type !== "inspectColliders") throw new Error("unexpected");

    workers[0].emit({ type: "progress", requestId: req.requestId, revision: 1, stage: "Loading exporter" });
    workers[0].emit({ type: "progress", requestId: req.requestId, revision: 1, stage: "Fitting capsules" });
    workers[0].emit({
      type: "colliders",
      requestId: req.requestId,
      revision: 1,
      count: 2,
      maxFitErrorM: 0.019,
      geometry: new Float32Array(14),
      runs: new Uint32Array([0, 1]),
      orders: new Uint32Array([0, 1]),
      parents: new Uint32Array([0xffffffff, 0]),
      loadMs: 42,
      durationMs: 18,
    });

    const result = await pending;
    expect(stages).toEqual(["Loading exporter", "Fitting capsules"]);
    expect(result.count).toBe(2);
    expect(result.maxFitErrorM).toBeCloseTo(0.019);
    expect(client.diagnostics().fitsCompleted).toBe(1);
    expect(client.diagnostics().lastLoadMs).toBe(42);
    client.dispose();
    expect(workers[0].terminated).toBe(true);
    expect(client.diagnostics().workersActive).toBe(0);
  });

  it("terminates obsolete work on supersede or cancel and ignores late replies", async () => {
    const workers: MockWorker[] = [];
    const client = new ExportWorkerClient(() => {
      const w = new MockWorker();
      workers.push(w);
      return w;
    });

    const first = client.prepare(1, '{"age":15}', DEFAULT_EXPORT_OPTIONS);
    const firstWorker = workers[0];
    const firstReq = firstWorker.posted[0];

    // Rapid option/revision change supersedes the first request immediately.
    const second = client.prepare(2, '{"age":20}', { ...DEFAULT_EXPORT_OPTIONS, skin: true });
    await expect(first).rejects.toBeInstanceOf(ExportCancelledError);
    expect(firstWorker.terminated).toBe(true);
    expect(workers).toHaveLength(2);

    // A late reply on the dead worker cannot resolve or interfere with the newer request.
    if (firstReq.type === "prepare") {
      firstWorker.emit({
        type: "prepared",
        requestId: firstReq.requestId,
        revision: 1,
        preparedId: 1,
        summary: {
          woodTriangles: 100,
          foliageTriangles: 200,
          foliageElementTriangles: 6,
          foliageInstances: 33,
          capsuleCount: 5,
          maxFitErrorM: 0.01,
          jointCount: 0,
          estimatedBytes: 10000,
        },
        loadMs: 10,
        durationMs: 5,
      });
    }

    const secondReq = workers[1].posted[0];
    if (secondReq.type !== "prepare") throw new Error("unexpected");
    workers[1].emit({
      type: "prepared",
      requestId: secondReq.requestId,
      revision: 2,
      preparedId: 2,
      summary: {
        woodTriangles: 500,
        foliageTriangles: 600,
        foliageElementTriangles: 6,
        foliageInstances: 100,
        capsuleCount: 12,
        maxFitErrorM: 0.015,
        jointCount: 8,
        estimatedBytes: 50000,
      },
      loadMs: 0,
      durationMs: 12,
    });

    const prepared = await second;
    expect(prepared.revision).toBe(2);
    expect(prepared.summary.jointCount).toBe(8);

    // Cancelling during encode terminates the worker cleanly.
    const encoding = client.encode(2, 2);
    client.cancel("Cancelled during write");
    await expect(encoding).rejects.toBeInstanceOf(ExportCancelledError);
    expect(workers[1].terminated).toBe(true);
    expect(client.diagnostics().workersActive).toBe(0);
  });

  it("recovers cleanly from named memory refusals, worker traps, and failed Blob construction", async () => {
    const workers: MockWorker[] = [];
    const client = new ExportWorkerClient(() => {
      const w = new MockWorker();
      workers.push(w);
      return w;
    });

    // 1. Named 32-bit address-space / memory refusal preserves required byte count
    //    AND terminates the worker so retries start with clean linear memory.
    const memReq = client.prepare(1, '{"age":200}', DEFAULT_EXPORT_OPTIONS);
    const req1 = workers[0].posted[0];
    if (req1.type !== "prepare") throw new Error("unexpected");
    workers[0].emit({
      type: "error",
      requestId: req1.requestId,
      revision: 1,
      message: "the glb needs 1200000000 bytes and the machine did not give them",
    });
    await expect(memReq).rejects.toThrow("1200000000 bytes");
    expect(workers[0].terminated).toBe(true);
    expect(client.diagnostics().workersActive).toBe(0);

    // 2. Worker trap via onerror resets the fresh worker cleanly.
    const trapReq = client.prepare(1, '{"age":200}', DEFAULT_EXPORT_OPTIONS);
    expect(workers).toHaveLength(2);
    workers[1].fail("RuntimeError: memory access out of bounds");
    await expect(trapReq).rejects.toThrow("memory access out of bounds");
    expect(workers[1].terminated).toBe(true);
    expect(client.diagnostics().workersActive).toBe(0);

    // 3. Subsequent export on a fresh worker succeeds.
    const retryReq = client.prepare(1, '{"age":15}', {
      ...DEFAULT_EXPORT_OPTIONS,
      woodDetail: "light",
      foliageDetail: "light",
    });
    expect(workers).toHaveLength(3);
    const req3 = workers[2].posted[0];
    if (req3.type !== "prepare") throw new Error("unexpected");
    workers[2].emit({
      type: "prepared",
      requestId: req3.requestId,
      revision: 1,
      preparedId: 3,
      summary: {
        woodTriangles: 1200,
        foliageTriangles: 300,
        foliageElementTriangles: 6,
        foliageInstances: 50,
        capsuleCount: 10,
        maxFitErrorM: 0.012,
        jointCount: 0,
        estimatedBytes: 42000,
      },
      loadMs: 30,
      durationMs: 14,
    });
    const prepared = await retryReq;
    expect(prepared.preparedId).toBe(3);

    // 4. Failed Blob construction surfaces cleanly without leaking an object URL.
    const buf = new Uint8Array([0x67, 0x6c, 0x54, 0x46]).buffer;
    expect(() =>
      createGlbDownload(buf, "oak-15y-seed-42.glb", {
        createBlob: () => {
          throw new Error("QuotaExceededError: Blob allocation failed");
        },
      }),
    ).toThrow("Blob allocation failed");

    // 5. Healthy download creates model/gltf-binary Blob, reclaims worker memory while
    //    keeping "Download again" alive, and revokes on dispose.
    const revoked: string[] = [];
    const triggered: Array<{ url: string; filename: string }> = [];
    let observedType = "";
    const handle = client.registerDownload(
      createGlbDownload(buf, "oak-15y-seed-42.glb", {
        createBlob: (b) => {
          const blob = new Blob([b], { type: "model/gltf-binary" });
          observedType = blob.type;
          return blob;
        },
        createObjectURL: () => "blob:mock-1",
        revokeObjectURL: (u) => revoked.push(u),
        triggerLink: (url, filename) => triggered.push({ url, filename }),
      }),
    );
    expect(observedType).toBe("model/gltf-binary");
    expect(client.diagnostics().activeUrls).toBe(1);
    handle.trigger();
    client.reclaimMemory();
    expect(workers[2].terminated).toBe(true);
    expect(client.diagnostics().workersActive).toBe(0);
    // Download again still works from the Blob URL after worker memory reclamation.
    handle.trigger();
    expect(triggered).toHaveLength(2);
    expect(triggered[0]).toEqual({ url: "blob:mock-1", filename: "oak-15y-seed-42.glb" });

    client.dispose();
    expect(revoked).toEqual(["blob:mock-1"]);
    expect(client.diagnostics().activeUrls).toBe(0);
    expect(client.diagnostics().workersActive).toBe(0);
  });

  it("converts synchronous Worker constructor failures into rejected promises and recovers on retry", async () => {
    let attempts = 0;
    let healthyWorker: MockWorker | null = null;
    const client = new ExportWorkerClient(() => {
      attempts += 1;
      if (attempts === 1) {
        throw new Error("SecurityError: Worker construction blocked");
      }
      healthyWorker = new MockWorker();
      return healthyWorker;
    });

    await expect(client.prepare(1, '{"age":15}', DEFAULT_EXPORT_OPTIONS)).rejects.toThrow(
      "Worker construction blocked",
    );
    expect(client.diagnostics().workersActive).toBe(0);

    const retry = client.prepare(1, '{"age":15}', DEFAULT_EXPORT_OPTIONS);
    expect(healthyWorker).not.toBeNull();
    const req = healthyWorker!.posted[0];
    if (req.type !== "prepare") throw new Error("unexpected");
    healthyWorker!.emit({
      type: "prepared",
      requestId: req.requestId,
      revision: 1,
      preparedId: 1,
      summary: {
        woodTriangles: 100,
        foliageTriangles: 0,
        foliageElementTriangles: 0,
        foliageInstances: 0,
        capsuleCount: 4,
        maxFitErrorM: 0.01,
        jointCount: 0,
        estimatedBytes: 4096,
      },
      loadMs: 5,
      durationMs: 2,
    });
    const res = await retry;
    expect(res.preparedId).toBe(1);
    client.dispose();
  });
});
