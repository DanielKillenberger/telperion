/* Live WebGPU Library thumbnail capture: frames a clean whole-tree front shot,
 * reads the swapchain synchronously inside `stage.capture`, restores the user's
 * view, camera and inspection overlays, and encodes a 512×512 opaque WebP under
 * the Library's 60 KiB upload ceiling (`library/upload.ts`). */

import type { ColliderOverlayData, DiagnosticMode, Point, View } from "@telperion/render";
import { toFamily } from "@telperion/render/family";
import type { Insets } from "@telperion/render/rust-stage";
import { difference } from "@telperion/render/look";
import type { Orbit } from "@telperion/render/orbit";
import type { GrowerParams } from "@telperion/render/params";

export const THUMBNAIL_SIZE = 512;
export const THUMBNAIL_MAX_BYTES = 60 * 1024;
export const THUMBNAIL_QUALITIES = [0.88, 0.75, 0.62, 0.48, 0.34, 0.22, 0.12] as const;
export const THUMBNAIL_BACKGROUND = "#17221e";

/** Renderer camera constants (`crates/telperion-render/src/camera.rs`). */
const FIELD_OF_VIEW_DEG = 38;
const FRAME_MARGIN = 1.15;

export interface ThumbnailCapture {
  blob: Blob;
  buildMs?: number;
}

export interface ThumbnailBounds {
  min: Point;
  max: Point;
}

export interface VisibilitySource {
  readonly hidden?: boolean;
  readonly visibilityState?: DocumentVisibilityState;
  addEventListener(type: "visibilitychange", listener: () => void): void;
  removeEventListener(type: "visibilitychange", listener: () => void): void;
}

export interface ThumbnailStage {
  orbit(): Orbit | null;
  look(orbit: Orbit): void;
  frame(): void;
  setFree?(insets: Insets | null, glide?: boolean): Insets | null;
  setView(view: View): void;
  figure?(): boolean;
  setFigure?(visible: boolean): void;
  setDiagnosticMode?(mode: DiagnosticMode): void;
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
  visibility?: VisibilitySource | null;
  size?: number;
  maxBytes?: number;
  qualities?: readonly number[];
}

export interface LiveStudioCaptureState {
  ready: boolean;
  refused: boolean;
  measuring: boolean;
  growing: string | null;
  working: GrowerParams | null;
  params: GrowerParams;
  view: View;
  exploring: boolean;
  paired: boolean;
  shaped: boolean;
  sceneModified: boolean;
  displayedAge: number;
  stats: { bounds: ThumbnailBounds; buildMs: number } | null;
  stage: ThumbnailStage | null;
  canvas: HTMLCanvasElement | null;
  diagnosticMode: DiagnosticMode;
  lodFrozen: boolean;
  colliders: ColliderOverlayData | null;
  wait?: () => Promise<void>;
}

function isHidden(source: VisibilitySource | null | undefined): boolean {
  if (!source) return false;
  return source.hidden === true || source.visibilityState === "hidden";
}

function defaultVisibility(): VisibilitySource | null {
  return typeof document !== "undefined" ? document : null;
}

export function squareCropRect(width: number, height: number) {
  const side = Math.min(width, height);
  return {
    sx: Math.floor((width - side) / 2),
    sy: Math.floor((height - side) / 2),
    side,
  };
}

/** Solves the minimum distance along `framed`'s camera ray so the crown
 *  ellipsoid inscribed in `bounds` fits inside all four edges of the cropped
 *  center square at the renderer's 38° vertical FOV and 1.15 frame margin
 *  (`crates/telperion-render/src/camera.rs`, `reach_along`). */
export function fitSquareOrbit(
  framed: Orbit,
  width: number,
  height: number,
  bounds: ThumbnailBounds,
): Orbit {
  if (width <= 0 || height <= 0) return framed;
  const aspect = width / height;
  // The center square crop (side = min(width, height)) has equal half-angle
  // tangent `tan(fov / 2) * min(1, aspect)` on both horizontal and vertical axes.
  const tCrop = Math.tan((FIELD_OF_VIEW_DEG * Math.PI) / 360) * Math.max(0.1, Math.min(1, aspect));
  const [sinYaw, cosYaw] = [Math.sin(framed.yaw), Math.cos(framed.yaw)];
  const [sinUp, cosUp] = [Math.sin(framed.elevation), Math.cos(framed.elevation)];
  const back: readonly [number, number, number] = [cosUp * sinYaw, sinUp, cosUp * cosYaw];
  const right: readonly [number, number, number] = [cosYaw, 0, -sinYaw];
  const up: readonly [number, number, number] = [-sinUp * sinYaw, cosUp, -sinUp * cosYaw];
  const half: readonly [number, number, number] = [
    (bounds.max[0] - bounds.min[0]) * 0.5,
    (bounds.max[1] - bounds.min[1]) * 0.5,
    (bounds.max[2] - bounds.min[2]) * 0.5,
  ];
  const off: readonly [number, number, number] = [
    (bounds.min[0] + bounds.max[0]) * 0.5 - framed.target[0],
    (bounds.min[1] + bounds.max[1]) * 0.5 - framed.target[1],
    (bounds.min[2] + bounds.max[2]) * 0.5 - framed.target[2],
  ];
  const k = FRAME_MARGIN / tCrop;
  const edges: readonly (readonly [number, number, number])[] = [
    [up[0] * k, up[1] * k, up[2] * k],
    [-up[0] * k, -up[1] * k, -up[2] * k],
    [right[0] * k, right[1] * k, right[2] * k],
    [-right[0] * k, -right[1] * k, -right[2] * k],
  ];
  let needed = 0;
  for (const edge of edges) {
    const dx = back[0] + edge[0];
    const dy = back[1] + edge[1];
    const dz = back[2] + edge[2];
    const reach = off[0] * dx + off[1] * dy + off[2] * dz + Math.hypot(half[0] * dx, half[1] * dy, half[2] * dz);
    if (reach > needed) needed = reach;
  }
  if (!(needed > framed.distance)) return framed;
  const distance = Math.min(framed.furthest, needed);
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

export function raceAbort<T>(
  work: Promise<T>,
  signal?: AbortSignal,
  visibility?: VisibilitySource | null,
): Promise<T> {
  if (signal?.aborted) return Promise.reject(Error("Cancelled"));
  if (isHidden(visibility)) return Promise.reject(Error("studio-hidden"));
  if (!signal && !visibility) return work;
  return new Promise<T>((resolve, reject) => {
    let done = false;
    const cleanup = () => {
      signal?.removeEventListener("abort", onAbort);
      visibility?.removeEventListener("visibilitychange", onVisibility);
    };
    const finish = (fn: () => void) => {
      if (done) return;
      done = true;
      cleanup();
      fn();
    };
    const onAbort = () => finish(() => reject(Error("Cancelled")));
    const onVisibility = () => {
      if (isHidden(visibility)) finish(() => reject(Error("studio-hidden")));
    };
    signal?.addEventListener("abort", onAbort, { once: true });
    visibility?.addEventListener("visibilitychange", onVisibility);
    work.then(
      value => finish(() => resolve(value)),
      error => finish(() => reject(error)),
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
    visibility = defaultVisibility(),
    size = THUMBNAIL_SIZE,
    maxBytes = THUMBNAIL_MAX_BYTES,
    qualities = THUMBNAIL_QUALITIES,
  } = options;

  if (signal?.aborted) throw Error("Cancelled");
  if (isHidden(visibility)) throw Error("studio-hidden");
  if (lodFrozen) {
    throw Error("capture-lod-frozen · Unfreeze LOD (press L) before publishing so the live thumbnail can frame the whole tree without overwriting your frozen LOD selection.");
  }

  const savedOrbit = stage.orbit();
  const savedFigure = stage.figure ? stage.figure() : true;
  let free: Insets | null = null;
  let viewArmed = false;
  let cameraArmed = false;
  let diagArmed = false;
  let collidersArmed = false;
  let figureArmed = false;
  let cancelled = false;
  let squareCanvas: HTMLCanvasElement | null = null;

  try {
    if (diagnosticMode !== "off" && stage.setDiagnosticMode) {
      diagArmed = true;
      stage.setDiagnosticMode("off");
    }
    if (colliders && stage.setColliders) {
      collidersArmed = true;
      stage.setColliders(null);
    }
    if (stage.setFigure) {
      figureArmed = true;
      stage.setFigure(false);
    }
    // The crop is the canvas's centre, so the tree stands there for the shot.
    free = stage.setFree?.(null) ?? null;
    // Arm camera restoration BEFORE any view or framing call because leaving
    // leaf view implicitly frames and `stage.frame()` mutates orbit before GPU upload.
    cameraArmed = true;
    if (currentView !== "whole") {
      viewArmed = true;
      stage.setView("whole");
    }
    stage.frame();

    const framed = stage.orbit();
    const width = sourceCanvas?.width ?? 0;
    const height = sourceCanvas?.height ?? 0;
    if (framed && bounds && width > 0 && height > 0) {
      const adjusted = fitSquareOrbit(framed, width, height, bounds);
      if (adjusted !== framed) stage.look(adjusted);
    }

    const frameCapture = stage.capture(canvas => {
      if (cancelled) return null;
      return drawSquareThumbnail(canvas, size);
    });
    // Suppress unhandled rejection if a late frame fails after abort/hide already rejected.
    void frameCapture.catch(() => {});

    try {
      squareCanvas = await raceAbort(frameCapture, signal, visibility);
    } catch (error) {
      cancelled = true;
      throw error;
    }
  } finally {
    if (viewArmed) safely(() => stage.setView(currentView));
    if (cameraArmed && savedOrbit) safely(() => stage.look(savedOrbit));
    if (free) safely(() => stage.setFree?.(free, false));
    if (figureArmed && stage.setFigure) safely(() => stage.setFigure!(savedFigure));
    if (collidersArmed && stage.setColliders) safely(() => stage.setColliders!(colliders));
    if (diagArmed && stage.setDiagnosticMode) safely(() => stage.setDiagnosticMode!(diagnosticMode));
  }

  if (signal?.aborted) throw Error("Cancelled");
  if (!squareCanvas) throw Error("capture-unavailable");
  return encodeWebpThumbnail(squareCanvas, { maxBytes, qualities });
}

function sameSpecimen(a: GrowerParams | null, b: GrowerParams): boolean {
  if (!a) return false;
  if (a === b) return true;
  if (a.seed !== b.seed || a.family.age !== b.family.age) return false;
  return difference(toFamily(a), toFamily(b)) === null;
}

function assertCleanSpecimen(state: LiveStudioCaptureState, expected: GrowerParams) {
  if (state.paired) throw Error("Exit Two Trees before publishing.");
  if (state.measuring) throw Error("capture-busy · Wait for GPU timing measurement to finish before publishing.");
  if (state.refused) throw Error("Current tree parameters were refused; adjust them before publishing.");
  if (state.lodFrozen) {
    throw Error("capture-lod-frozen · Unfreeze LOD (press L) before publishing so the live thumbnail can frame the whole tree without overwriting your frozen LOD selection.");
  }
  if (state.shaped || state.sceneModified || state.displayedAge !== expected.family.age) {
    throw Error("capture-scene-mismatch · Clear scene obstacles, pruning, and historical-year inspection so the published thumbnail matches the open-sky tree at its requested age.");
  }
}

/** Captures a verified live WebGPU thumbnail for `expected` from Studio state,
 *  refusing scene-modified/historical/frozen-LOD states and aborting if the
 *  rendered tree diverges from `expected` before or during capture. */
export async function captureLiveStudioThumbnail(
  readState: () => LiveStudioCaptureState,
  expected: GrowerParams,
  signal: AbortSignal,
  visibility: VisibilitySource | null = defaultVisibility(),
): Promise<ThumbnailCapture> {
  if (signal.aborted) throw Error("Cancelled");
  if (isHidden(visibility)) throw Error("studio-hidden");
  let state = readState();
  assertCleanSpecimen(state, expected);
  if (!state.ready || !state.stage || !state.canvas) {
    throw Error("Wait for the WebGPU preview to finish starting.");
  }
  if (!sameSpecimen(state.params, expected)) {
    throw Error("capture-stale-tree · The tree changed before capture; publish again once it settles.");
  }
  if ((!sameSpecimen(state.working, expected) || state.growing !== null || !state.stats) && !state.exploring && state.wait) {
    await raceAbort(state.wait(), signal, visibility);
    state = readState();
  }
  assertCleanSpecimen(state, expected);
  if (!state.ready || !state.stage || !state.canvas) {
    throw Error("Wait for the WebGPU preview to finish starting.");
  }
  if (!sameSpecimen(state.params, expected) || !sameSpecimen(state.working, expected) || state.growing !== null || !state.stats) {
    throw Error("Wait for the tree to finish growing before publishing.");
  }

  const blob = await captureStageThumbnail(state.stage, {
    canvas: state.canvas,
    currentView: state.exploring ? "whole" : state.view,
    bounds: state.stats.bounds,
    diagnosticMode: state.diagnosticMode,
    lodFrozen: state.lodFrozen,
    colliders: state.colliders,
    signal,
    visibility,
  });

  // Verify the stage still depicts the exact open-sky specimen being uploaded.
  const after = readState();
  assertCleanSpecimen(after, expected);
  if (!sameSpecimen(after.params, expected) || !sameSpecimen(after.working, expected) || after.growing !== null || !after.stats) {
    throw Error("capture-stale-tree · The tree changed while capturing the thumbnail; publish again.");
  }

  return { blob, buildMs: after.stats.buildMs };
}
