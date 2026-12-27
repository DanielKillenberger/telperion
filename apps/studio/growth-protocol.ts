import type { CutOutcome } from "@telperion/render/environment";

/* ------------------------------------------------------------------ *
 * STUDIO GROWTH WORKER PROTOCOL & MESSAGE BOUNDARY VALIDATION
 *
 * Every message crossing `postMessage` (both main -> worker and
 * worker -> main) is validated strictly at runtime before touching
 * Wasm state or uploading buffers to the GPU.
 * ------------------------------------------------------------------ */

export type GrowthWorkerRequest =
  | {
      readonly type: "build";
      readonly requestId: number;
      readonly familyWire: string;
      readonly includeWindMaps: boolean;
    }
  | {
      readonly type: "measure";
      readonly requestId: number;
      readonly familyWire: string;
    }
  | {
      readonly type: "glimpse";
      readonly requestId: number;
      readonly familyWire: string;
    }
  | {
      readonly type: "beginGrowth";
      readonly requestId: number;
      readonly familyWire: string;
    }
  | {
      readonly type: "setObstacles";
      readonly requestId: number;
      readonly obstaclesJson: string;
    }
  | {
      readonly type: "growTo";
      readonly requestId: number;
      readonly age: number;
    }
  | {
      readonly type: "cut";
      readonly requestId: number;
      readonly regionJson: string;
    }
  | {
      readonly type: "step";
      readonly requestId: number;
      readonly at: number;
      readonly unfolding: boolean;
      readonly includeWindMaps: boolean;
      readonly includePickWood: boolean;
    }
  | { readonly type: "release" };

export type GrowthWorkerResponse =
  | {
      readonly type: "packet";
      readonly requestId: number;
      readonly buffer: ArrayBuffer;
      readonly committed?: number;
      readonly horizon?: number;
      readonly pickBuffer?: ArrayBuffer;
    }
  | {
      readonly type: "measured";
      readonly requestId: number;
      readonly metricsJson: string;
    }
  | {
      readonly type: "begun";
      readonly requestId: number;
      readonly horizon: number;
    }
  | {
      readonly type: "ok";
      readonly requestId: number;
      readonly committed?: number;
    }
  | {
      readonly type: "cut";
      readonly requestId: number;
      readonly outcome: CutOutcome;
    }
  | {
      readonly type: "error";
      readonly requestId: number;
      readonly message: string;
      /** The worker itself failed: its module did not start, or fell over. */
      readonly fault?: true;
    };

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isRequestId(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 1;
}

function isNonNegativeInt(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

function isCutOutcome(value: unknown): value is CutOutcome {
  if (!isObject(value)) return false;
  return (
    isNonNegativeInt(value.severed) &&
    isNonNegativeInt(value.removedSegments) &&
    isFiniteNumber(value.removedCarbon) &&
    isFiniteNumber(value.removedReserve)
  );
}

/** Validates an untrusted message received by the Studio growth Web Worker. */
export function validateGrowthRequest(raw: unknown): GrowthWorkerRequest | null {
  if (!isObject(raw) || typeof raw.type !== "string") return null;
  if (raw.type === "release") return { type: "release" };
  if (!isRequestId(raw.requestId)) return null;
  const requestId = raw.requestId;

  switch (raw.type) {
    case "build":
      if (typeof raw.familyWire !== "string" || typeof raw.includeWindMaps !== "boolean") return null;
      return {
        type: "build",
        requestId,
        familyWire: raw.familyWire,
        includeWindMaps: raw.includeWindMaps,
      };
    case "measure":
    case "glimpse":
      if (typeof raw.familyWire !== "string") return null;
      return { type: raw.type, requestId, familyWire: raw.familyWire };
    case "beginGrowth":
      if (typeof raw.familyWire !== "string") return null;
      return { type: "beginGrowth", requestId, familyWire: raw.familyWire };
    case "setObstacles":
      if (typeof raw.obstaclesJson !== "string") return null;
      return { type: "setObstacles", requestId, obstaclesJson: raw.obstaclesJson };
    case "growTo":
      if (!isFiniteNumber(raw.age) || raw.age < 0) return null;
      return { type: "growTo", requestId, age: raw.age };
    case "cut":
      if (typeof raw.regionJson !== "string") return null;
      return { type: "cut", requestId, regionJson: raw.regionJson };
    case "step":
      if (
        !isFiniteNumber(raw.at) ||
        raw.at < 0 ||
        typeof raw.unfolding !== "boolean" ||
        typeof raw.includeWindMaps !== "boolean" ||
        typeof raw.includePickWood !== "boolean"
      ) {
        return null;
      }
      return {
        type: "step",
        requestId,
        at: raw.at,
        unfolding: raw.unfolding,
        includeWindMaps: raw.includeWindMaps,
        includePickWood: raw.includePickWood,
      };
    default:
      return null;
  }
}

/** Validates an untrusted message received by the main thread from the worker. */
export function validateGrowthResponse(raw: unknown): GrowthWorkerResponse | null {
  if (!isObject(raw) || typeof raw.type !== "string" || !isRequestId(raw.requestId)) return null;
  const requestId = raw.requestId;

  switch (raw.type) {
    case "packet":
      if (!(raw.buffer instanceof ArrayBuffer)) return null;
      if (raw.committed !== undefined && !isNonNegativeInt(raw.committed)) return null;
      if (raw.horizon !== undefined && !isNonNegativeInt(raw.horizon)) return null;
      if (raw.pickBuffer !== undefined && !(raw.pickBuffer instanceof ArrayBuffer)) return null;
      return {
        type: "packet",
        requestId,
        buffer: raw.buffer,
        ...(raw.committed !== undefined && { committed: raw.committed }),
        ...(raw.horizon !== undefined && { horizon: raw.horizon }),
        ...(raw.pickBuffer !== undefined && { pickBuffer: raw.pickBuffer }),
      };
    case "measured":
      if (typeof raw.metricsJson !== "string") return null;
      return { type: "measured", requestId, metricsJson: raw.metricsJson };
    case "begun":
      if (!isNonNegativeInt(raw.horizon)) return null;
      return { type: "begun", requestId, horizon: raw.horizon };
    case "ok":
      if (raw.committed !== undefined && !isNonNegativeInt(raw.committed)) return null;
      return {
        type: "ok",
        requestId,
        ...(raw.committed !== undefined && { committed: raw.committed }),
      };
    case "cut":
      if (!isCutOutcome(raw.outcome)) return null;
      return { type: "cut", requestId, outcome: raw.outcome };
    case "error":
      if (typeof raw.message !== "string") return null;
      return { type: "error", requestId, message: raw.message, ...(raw.fault === true && { fault: true }) };
    default:
      return null;
  }
}
