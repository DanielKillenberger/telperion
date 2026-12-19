/* Live WebGPU Library thumbnail capture: frames a clean whole-tree front shot,
 * reads the swapchain synchronously inside `stage.capture`, restores the user's
 * view, camera and inspection overlays, and encodes a 512×512 opaque WebP under
 * the Library's 60 KiB upload ceiling (`library/upload.ts`). */

import type { ColliderOverlayData, DiagnosticMode, Point, View } from "@telperion/render";
import type { Orbit } from "@telperion/render/orbit";

export const THUMBNAIL_SIZE = 512;
export const THUMBNAIL_MAX_BYTES = 60 * 1024;
export const THUMBNAIL_QUALITIES = [0.88, 0.75, 0.62, 0.48, 0.34, 0.22, 0.12] as const;
export const THUMBNAIL_BACKGROUND = "#17221e";

export interface ThumbnailCapture {
  blob: Blob;
  buildMs?: number;
}

export interface ThumbnailBounds {
  min: Point;
  max: Point;
}

export interface ThumbnailStage {
  orbit(): Orbit | null;
  look(orbit: Orbit): void;
  frame(): void;
  setView(view: View): void;
  setDiagnosticMode?(mode: DiagnosticMode): void;
  setLodFrozen?(frozen: boolean): void;
  setColliders?(colliders: ColliderOverlayData | null): void;
  capture<T>(read: (canvas: HTMLCanvasElement) => T): Promise<T>;
}

export interface CaptureStageOptions {
  canvas?: HTMLCanvasElement | null;
  currentView?: View;
  bounds?: ThumbnailBounds | null;
  diagnosticMode?: DiagnosticMode;
  lodFrozen?: boolean;
  colliders?: ColliderOverlayData | null;
  signal?: AbortSignal;
  size?: number;
  maxBytes?: number;
  qualities?: readonly number[];
}

export function squareCropRect(width: number, height: number) {
  const side = Math.min(width, height);
  return {
    sx: Math.floor((width - side) / 2),
    sy: Math.floor((height - side) / 2),
    side,
  };
}

/** Pulls back from the hero pose only when the square center crop would clip
 *  a wide shrub on a landscape canvas or a tall tree on a portrait canvas. */
export function fitSquareOrbit(
  framed: Orbit,
  width: number,
  height: number,
  bounds: ThumbnailBounds,
): Orbit {
  if (width <= 0 || height <= 0) return framed;
  const aspect = width / height;
  const h = Math.max(bounds.max[1] - bounds.min[1], 1e-4);
  const w = Math.hypot(bounds.max[0] - bounds.min[0], bounds.max[2] - bounds.min[2]);
  let scale = 1;
  if (aspect > 1) {
    scale = Math.min(aspect, w / h);
  } else if (aspect < 1) {
    scale = Math.min(1 / aspect, h / Math.max(w, 1e-4));
  }
  if (!(scale > 1)) return framed;
  const distance = Math.min(framed.furthest, framed.distance * scale);
  return distance > framed.distance ? { ...framed, distance } : framed;
}

/** True when every pixel is transparent or shares the exact same RGBA value. */
export function isBlankFrame(ctx: CanvasRenderingContext2D, width: number, height: number): boolean {
  const { data } = ctx.getImageData(0, 0, width, height);
  if (data.length < 4) return true;
  let maxAlpha = 0;
  let varied = false;
  const r0 = data[0], g0 = data[1], b0 = data[2], a0 = data[3];
  for (let i = 0; i < data.length; i += 4) {
    const a = data[i + 3];
    if (a > maxAlpha) maxAlpha = a;
    if (!varied && (data[i] !== r0 || data[i + 1] !== g0 || data[i + 2] !== b0 || a !== a0)) {
      varied = true;
    }
    if (maxAlpha > 0 && varied) return false;
  }
  return true;
}

/** Center-crops and resizes a live WebGPU canvas onto an opaque square 2D canvas.
 *  Must run synchronously inside `stage.capture(...)` before swapchain presentation. */
export function drawSquareThumbnail(canvas: HTMLCanvasElement, size = THUMBNAIL_SIZE): HTMLCanvasElement {
  if (!canvas.width || !canvas.height) throw Error("capture-unavailable");
  const out = canvas.ownerDocument.createElement("canvas");
  out.width = size;
  out.height = size;
  const ctx = out.getContext("2d");
  if (!ctx) throw Error("capture-unavailable");
  const { sx, sy, side } = squareCropRect(canvas.width, canvas.height);
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(canvas, sx, sy, side, side, 0, 0, size, size);
  if (isBlankFrame(ctx, size, size)) throw Error("capture-blank");
  // Guarantee an opaque alpha channel so Chromium emits lossy opaque `VP8 `
  // (without an `ALPH` chunk), matching `library/upload.ts`'s `checkWebP`.
  ctx.globalCompositeOperation = "destination-over";
  ctx.fillStyle = THUMBNAIL_BACKGROUND;
  ctx.fillRect(0, 0, size, size);
  ctx.globalCompositeOperation = "source-over";
  return out;
}

function dataUrlToBlob(url: string): Blob | null {
  if (!url.startsWith("data:image/webp;base64,")) return null;
  const raw = atob(url.slice(url.indexOf(",") + 1));
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return new Blob([bytes], { type: "image/webp" });
}

async function canvasToWebpBlob(canvas: HTMLCanvasElement, quality: number): Promise<Blob | null> {
  if (typeof canvas.toBlob === "function") {
    return await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, "image/webp", quality));
  }
  if (typeof canvas.toDataURL === "function") {
    return dataUrlToBlob(canvas.toDataURL("image/webp", quality));
  }
  return null;
}

/** Encodes a 2D canvas as WebP, stepping down quality until it fits `maxBytes`. */
export async function encodeWebpThumbnail(
  canvas: HTMLCanvasElement,
  {
    maxBytes = THUMBNAIL_MAX_BYTES,
    qualities = THUMBNAIL_QUALITIES,
  }: { maxBytes?: number; qualities?: readonly number[] } = {},
): Promise<Blob> {
  let sawWebp = false;
  for (const quality of qualities) {
    const blob = await canvasToWebpBlob(canvas, quality);
    if (!blob || blob.type !== "image/webp") continue;
    sawWebp = true;
    if (blob.size > 0 && blob.size <= maxBytes) return blob;
  }
  throw Error(
    sawWebp
      ? `Cannot encode a WebP thumbnail under ${Math.round(maxBytes / 1024)} KiB.`
      : "Cannot encode a WebP under 60 KiB in this browser.",
  );
}

export function raceAbort<T>(work: Promise<T>, signal?: AbortSignal): Promise<T> {
  if (!signal) return work;
  if (signal.aborted) return Promise.reject(Error("Cancelled"));
  return new Promise<T>((resolve, reject) => {
    const onAbort = () => reject(Error("Cancelled"));
    signal.addEventListener("abort", onAbort, { once: true });
    work.then(
      value => { signal.removeEventListener("abort", onAbort); resolve(value); },
      error => { signal.removeEventListener("abort", onAbort); reject(error); },
    );
  });
}

function safely(fn: () => void) {
  try { fn(); } catch { /* stage may have been disposed during capture */ }
}

/** Captures a framed whole-tree front 512×512 WebP thumbnail from a live WebGPU
 *  `Stage`, restoring the previous view, orbit and overlays immediately afterward. */
export async function captureStageThumbnail(
  stage: ThumbnailStage,
  options: CaptureStageOptions = {},
): Promise<Blob> {
  const {
    canvas: sourceCanvas,
    currentView = "whole",
    bounds = null,
    diagnosticMode = "off",
    lodFrozen = false,
    colliders = null,
    signal,
    size = THUMBNAIL_SIZE,
    maxBytes = THUMBNAIL_MAX_BYTES,
    qualities = THUMBNAIL_QUALITIES,
  } = options;

  if (signal?.aborted) throw Error("Cancelled");
  if (typeof document !== "undefined" && document.visibilityState === "hidden") {
    throw Error("studio-hidden");
  }

  const savedOrbit = stage.orbit();
  let viewChanged = false;
  let cameraChanged = false;
  let diagChanged = false;
  let lodChanged = false;
  let collidersCleared = false;
  let squareCanvas: HTMLCanvasElement;

  try {
    if (diagnosticMode !== "off" && stage.setDiagnosticMode) {
      stage.setDiagnosticMode("off");
      diagChanged = true;
    }
    if (lodFrozen && stage.setLodFrozen) {
      stage.setLodFrozen(false);
      lodChanged = true;
    }
    if (colliders && stage.setColliders) {
      stage.setColliders(null);
      collidersCleared = true;
    }
    if (currentView !== "whole") {
      stage.setView("whole");
      viewChanged = true;
    }
    stage.frame();
    cameraChanged = true;

    const framed = stage.orbit();
    const width = sourceCanvas?.width ?? 0;
    const height = sourceCanvas?.height ?? 0;
    if (framed && bounds && width > 0 && height > 0) {
      const adjusted = fitSquareOrbit(framed, width, height, bounds);
      if (adjusted !== framed) stage.look(adjusted);
    }

    squareCanvas = await raceAbort(
      stage.capture(canvas => drawSquareThumbnail(canvas, size)),
      signal,
    );
  } finally {
    if (viewChanged) safely(() => stage.setView(currentView));
    if (cameraChanged && savedOrbit) safely(() => stage.look(savedOrbit));
    if (collidersCleared && stage.setColliders) safely(() => stage.setColliders!(colliders));
    if (lodChanged && stage.setLodFrozen) safely(() => stage.setLodFrozen!(true));
    if (diagChanged && stage.setDiagnosticMode) safely(() => stage.setDiagnosticMode!(diagnosticMode));
  }

  if (signal?.aborted) throw Error("Cancelled");
  return encodeWebpThumbnail(squareCanvas, { maxBytes, qualities });
}
