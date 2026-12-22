import { describe, expect, it, vi } from "vitest";
import type { ColliderOverlayData, DiagnosticMode, View } from "@telperion/render";
import type { Orbit } from "@telperion/render/orbit";
import { OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { publish, publishing, type Fields } from "./publish";
import {
  captureLiveStudioThumbnail,
  captureStageThumbnail,
  drawSquareThumbnail,
  encodeWebpThumbnail,
  fitSquareOrbit,
  squareCropRect,
  THUMBNAIL_BACKGROUND,
  THUMBNAIL_MAX_BYTES,
  THUMBNAIL_QUALITIES,
  THUMBNAIL_SIZE,
  type LiveStudioCaptureState,
  type ThumbnailStage,
  type VisibilitySource,
} from "./thumbnail";

const variedPixels = new Uint8ClampedArray([120, 180, 220, 255, 60, 90, 40, 255]);
const blankTransparent = new Uint8ClampedArray([0, 0, 0, 0, 0, 0, 0, 0]);
const blankSolid = new Uint8ClampedArray([23, 34, 30, 255, 23, 34, 30, 255]);

const sampleFields: Fields = {
  common_name: "Yoshino cherry",
  scientific_name: "Prunus × yedoensis",
  tags: ["cherry", "flowering"],
  author: "ada",
  licence: "CC BY 4.0",
  summary: "",
  notes: "Spring bloom",
  sources: ["https://example.org/cherry"],
  citations: {},
};

function makeFakeCanvas({
  width = 1600,
  height = 900,
  pixels = variedPixels,
  blobForQuality,
  dataUrlForQuality,
}: {
  width?: number;
  height?: number;
  pixels?: Uint8ClampedArray;
  blobForQuality?: (type: string, quality: number) => Blob | null;
  dataUrlForQuality?: (type: string, quality: number) => string;
} = {}) {
  const ops: {
    drawArgs: number[][];
    fillRects: { fillStyle: string; composite: string; rect: number[] }[];
    qualities: number[];
    outSizes: number[][];
  } = { drawArgs: [], fillRects: [], qualities: [], outSizes: [] };

  const outCanvas = {
    width: 0,
    height: 0,
    getContext(kind: string) {
      if (kind !== "2d") return null;
      const ctx = {
        imageSmoothingEnabled: false,
        imageSmoothingQuality: "low",
        globalCompositeOperation: "source-over",
        fillStyle: "",
        drawImage(_src: unknown, ...args: number[]) {
          ops.outSizes.push([outCanvas.width, outCanvas.height]);
          ops.drawArgs.push(args);
        },
        getImageData: () => ({ data: pixels }),
        fillRect(x: number, y: number, w: number, h: number) {
          ops.fillRects.push({
            fillStyle: ctx.fillStyle,
            composite: ctx.globalCompositeOperation,
            rect: [x, y, w, h],
          });
        },
      };
      return ctx;
    },
    ...(blobForQuality ? {
      toBlob(cb: (blob: Blob | null) => void, type: string, quality: number) {
        ops.qualities.push(quality);
        cb(blobForQuality(type, quality));
      },
    } : {}),
    ...(dataUrlForQuality ? {
      toDataURL(type: string, quality: number) {
        ops.qualities.push(quality);
        return dataUrlForQuality(type, quality);
      },
    } : {}),
  };

  const source = {
    width,
    height,
    ownerDocument: { createElement: () => outCanvas },
  };
  return {
    source: source as unknown as HTMLCanvasElement,
    out: outCanvas as unknown as HTMLCanvasElement,
    ops,
  };
}

function makeVisibility(initialHidden = false): VisibilitySource & { setHidden(next: boolean): void; listenerCount(): number } {
  let hidden = initialHidden;
  const listeners = new Set<() => void>();
  return {
    get hidden() { return hidden; },
    get visibilityState(): DocumentVisibilityState { return hidden ? "hidden" : "visible"; },
    addEventListener(_type, listener) { listeners.add(listener); },
    removeEventListener(_type, listener) { listeners.delete(listener); },
    setHidden(next: boolean) {
      hidden = next;
      for (const listener of [...listeners]) listener();
    },
    listenerCount: () => listeners.size,
  };
}

/** Simulates `crates/telperion-render/src/camera.rs`'s `hero_pose` for tests. */
function heroOrbitFor(bounds: { min: readonly [number, number, number]; max: readonly [number, number, number] }, width: number, height: number): Orbit {
  const aspect = width / height;
  const yaw = (115 * Math.PI) / 180;
  const elevation = (13.415 * Math.PI) / 180;
  const [sinYaw, cosYaw] = [Math.sin(yaw), Math.cos(yaw)];
  const [sinUp, cosUp] = [Math.sin(elevation), Math.cos(elevation)];
  const back = [cosUp * sinYaw, sinUp, cosUp * cosYaw];
  const right = [cosYaw, 0, -sinYaw];
  const up = [-sinUp * sinYaw, cosUp, -sinUp * cosYaw];
  const t = Math.tan((38 * Math.PI) / 360);
  const half = [
    (bounds.max[0] - bounds.min[0]) * 0.5,
    (bounds.max[1] - bounds.min[1]) * 0.5,
    (bounds.max[2] - bounds.min[2]) * 0.5,
  ];
  const target: readonly [number, number, number] = [
    (bounds.min[0] + bounds.max[0]) * 0.5,
    (bounds.min[1] + bounds.max[1]) * 0.5,
    (bounds.min[2] + bounds.max[2]) * 0.5,
  ];
  const kv = 1.15 / t;
  const kh = 1.15 / (t * Math.max(aspect, 0.1));
  const edges = [
    up.map(v => v * kv),
    up.map(v => -v * kv),
    right.map(v => v * kh),
    right.map(v => -v * kh),
  ];
  let distance = 0;
  for (const e of edges) {
    const d = Math.hypot(half[0] * (back[0] + e[0]), half[1] * (back[1] + e[1]), half[2] * (back[2] + e[2]));
    if (d > distance) distance = d;
  }
  return { target, yaw, elevation, distance, closest: distance / 16, furthest: distance * 8 };
}

/** Verifies every axis-aligned support point of the crown ellipsoid projects inside the cropped square. */
function maxCropNdc(orbit: Orbit, width: number, height: number, bounds: { min: readonly [number, number, number]; max: readonly [number, number, number] }) {
  const aspect = width / height;
  const tCrop = Math.tan((38 * Math.PI) / 360) * Math.min(1, aspect);
  const [sinYaw, cosYaw] = [Math.sin(orbit.yaw), Math.cos(orbit.yaw)];
  const [sinUp, cosUp] = [Math.sin(orbit.elevation), Math.cos(orbit.elevation)];
  const back = [cosUp * sinYaw, sinUp, cosUp * cosYaw];
  const right = [cosYaw, 0, -sinYaw];
  const up = [-sinUp * sinYaw, cosUp, -sinUp * cosYaw];
  const half = [
    (bounds.max[0] - bounds.min[0]) * 0.5,
    (bounds.max[1] - bounds.min[1]) * 0.5,
    (bounds.max[2] - bounds.min[2]) * 0.5,
  ];
  const center = [
    (bounds.min[0] + bounds.max[0]) * 0.5,
    (bounds.min[1] + bounds.max[1]) * 0.5,
    (bounds.min[2] + bounds.max[2]) * 0.5,
  ];
  const eye = [
    orbit.target[0] + back[0] * orbit.distance,
    orbit.target[1] + back[1] * orbit.distance,
    orbit.target[2] + back[2] * orbit.distance,
  ];
  let worst = 0;
  // Sample points over the inscribed ellipsoid surface.
  for (let i = 0; i <= 24; i++) {
    const phi = (i / 24) * Math.PI;
    for (let j = 0; j < 24; j++) {
      const theta = (j / 24) * Math.PI * 2;
      const p = [
        center[0] + half[0] * Math.sin(phi) * Math.cos(theta),
        center[1] + half[1] * Math.cos(phi),
        center[2] + half[2] * Math.sin(phi) * Math.sin(theta),
      ];
      const rel = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
      const depth = -(rel[0] * back[0] + rel[1] * back[1] + rel[2] * back[2]);
      const x = Math.abs((rel[0] * right[0] + rel[1] * right[1] + rel[2] * right[2]) / (depth * tCrop));
      const y = Math.abs((rel[0] * up[0] + rel[1] * up[1] + rel[2] * up[2]) / (depth * tCrop));
      worst = Math.max(worst, x, y);
    }
  }
  return worst;
}

describe("WebGPU thumbnail framing and crop", () => {
  it("computes a centered square crop for landscape, portrait and square canvases", () => {
    expect(squareCropRect(1920, 1080)).toEqual({ sx: 420, sy: 0, side: 1080 });
    expect(squareCropRect(750, 1334)).toEqual({ sx: 0, sy: 292, side: 750 });
    expect(squareCropRect(512, 512)).toEqual({ sx: 0, sy: 0, side: 512 });
  });

  it("fits the crown ellipsoid inside the cropped square across desktop, tall, shrub and portrait viewports (S4)", () => {
    const cases = [
      {
        name: "1.5×1.2×1.5 m shrub at 1056×1080",
        bounds: { min: [-0.75, 0, -0.75] as const, max: [0.75, 1.2, 0.75] as const },
        width: 1056,
        height: 1080,
      },
      {
        name: "4×25×4 m tall tree at 1056×1080",
        bounds: { min: [-2, 0, -2] as const, max: [2, 25, 2] as const },
        width: 1056,
        height: 1080,
      },
      {
        name: "8×10×8 m intermediate crown at 390×844 portrait",
        bounds: { min: [-4, 0, -4] as const, max: [4, 10, 4] as const },
        width: 390,
        height: 844,
        minDistance: 31.79,
      },
    ];

    for (const c of cases) {
      const hero = heroOrbitFor(c.bounds, c.width, c.height);
      const fitted = fitSquareOrbit(hero, c.width, c.height, c.bounds);
      if (c.minDistance) {
        expect(fitted.distance, c.name).toBeGreaterThanOrEqual(c.minDistance);
      }
      // Every point on the inscribed crown ellipsoid sits strictly inside the cropped square with margin (~1/1.15 ≈ 0.87).
      expect(maxCropNdc(fitted, c.width, c.height, c.bounds), c.name).toBeLessThanOrEqual(1 / 1.15 + 1e-3);
    }

    // Respects orbit.furthest ceiling (hero distance is ~29.19 m, needed ~36.4 m).
    const portraitBounds = { min: [-4, 0, -4] as const, max: [4, 10, 4] as const };
    const tight = { ...heroOrbitFor(portraitBounds, 390, 844), furthest: 33 };
    expect(fitSquareOrbit(tight, 390, 844, portraitBounds).distance).toBe(33);
  });

  it("center-crops to 512×512, composites an opaque background, and rejects blank frames", () => {
    const good = makeFakeCanvas({ width: 1600, height: 900, pixels: variedPixels });
    const out = drawSquareThumbnail(good.source);
    expect(out.width).toBe(THUMBNAIL_SIZE);
    expect(out.height).toBe(THUMBNAIL_SIZE);
    expect(good.ops.drawArgs).toEqual([[350, 0, 900, 900, 0, 0, 512, 512]]);
    expect(good.ops.fillRects).toEqual([
      { fillStyle: THUMBNAIL_BACKGROUND, composite: "destination-over", rect: [0, 0, 512, 512] },
    ]);

    expect(() => drawSquareThumbnail(makeFakeCanvas({ width: 0, height: 900 }).source)).toThrow("capture-unavailable");
    expect(() => drawSquareThumbnail(makeFakeCanvas({ pixels: blankTransparent }).source)).toThrow("capture-blank");
    expect(() => drawSquareThumbnail(makeFakeCanvas({ pixels: blankSolid }).source)).toThrow("capture-blank");
  });
});

describe("WebP quality stepping", () => {
  it("steps through descending qualities until the WebP fits within 60 KiB", async () => {
    const fake = makeFakeCanvas({
      blobForQuality: (type, q) => {
        const size = q > 0.5 ? 80_000 : 42_000;
        return new Blob([new Uint8Array(size)], { type });
      },
    });
    const blob = await encodeWebpThumbnail(fake.out);
    expect(blob.type).toBe("image/webp");
    expect(blob.size).toBe(42_000);
    expect(fake.ops.qualities).toEqual([0.88, 0.75, 0.62, 0.48]);
  });

  it("supports data-URL encoding when toBlob is absent, and refuses oversized or non-WebP output", async () => {
    const viaDataUrl = makeFakeCanvas({
      dataUrlForQuality: (type, q) =>
        q > 0.7
          ? `data:${type};base64,` + Buffer.alloc(70_000, 1).toString("base64")
          : `data:${type};base64,` + Buffer.alloc(12_000, 2).toString("base64"),
    });
    const blob = await encodeWebpThumbnail(viaDataUrl.out);
    expect(blob.type).toBe("image/webp");
    expect(blob.size).toBe(12_000);
    expect(viaDataUrl.ops.qualities).toEqual([0.88, 0.75, 0.62]);

    const tooLarge = makeFakeCanvas({
      blobForQuality: type => new Blob([new Uint8Array(THUMBNAIL_MAX_BYTES + 1)], { type }),
    });
    await expect(encodeWebpThumbnail(tooLarge.out)).rejects.toThrow("under 60 KiB");
    expect(tooLarge.ops.qualities).toEqual([...THUMBNAIL_QUALITIES]);

    const pngOnly = makeFakeCanvas({
      blobForQuality: () => new Blob([new Uint8Array(5000)], { type: "image/png" }),
    });
    await expect(encodeWebpThumbnail(pngOnly.out)).rejects.toThrow("Cannot encode a WebP");
  });
});

describe("captureStageThumbnail", () => {
  function fakeStage(
    canvas: HTMLCanvasElement,
    initialOrbit: Orbit,
    framedOrbit: Orbit,
    hooks: {
      initialView?: View;
      initialFigure?: boolean;
      onFrame?: () => void;
      onSetView?: (next: View) => void;
      capture?: ThumbnailStage["capture"];
    } = {},
  ) {
    let orbit: Orbit | null = initialOrbit;
    let view: View = hooks.initialView ?? "leaf";
    let figure = hooks.initialFigure ?? true;
    let diag: DiagnosticMode = "lod-tier";
    const savedColliders: ColliderOverlayData = { geometry: new Float32Array(7), runs: new Uint32Array([0]) };
    let colliders: ColliderOverlayData | null = savedColliders;
    const log: string[] = [];

    const stage: ThumbnailStage = {
      orbit: () => orbit,
      look: next => { orbit = next; log.push(`look:${next.distance.toFixed(2)}`); },
      frame: () => {
        orbit = framedOrbit;
        log.push("frame");
        hooks.onFrame?.();
      },
      setView: next => {
        const wasLeaf = view === "leaf";
        view = next;
        log.push(`view:${next}`);
        if ((next === "leaf") !== wasLeaf) orbit = framedOrbit;
        hooks.onSetView?.(next);
      },
      figure: () => figure,
      setFigure: visible => { figure = visible; log.push(`figure:${visible}`); },
      setDiagnosticMode: mode => { diag = mode; log.push(`diag:${mode}`); },
      setColliders: value => { colliders = value; log.push(`colliders:${value ? "on" : "off"}`); },
      capture: hooks.capture ?? (async <T>(read: (c: HTMLCanvasElement) => T) => {
        log.push(`capture@${view}:fig=${figure}:${orbit?.distance.toFixed(2)}`);
        return read(canvas);
      }),
    };
    return {
      stage,
      savedColliders,
      state: () => ({ orbit, view, figure, diag, colliders, log }),
    };
  }

  it("frames whole front view, hides scale figure and overlays during capture, and restores exact state afterward", async () => {
    const userOrbit: Orbit = { target: [0, 1.3, 0], yaw: 1.2, elevation: 0.1, distance: 0.4, closest: 0.05, furthest: 2 };
    const shrubBounds = { min: [-1.2, 0, -1.2] as const, max: [1.2, 0.8, 1.2] as const };
    const heroOrbit = heroOrbitFor(shrubBounds, 1600, 1000);
    const fake = makeFakeCanvas({
      width: 1600,
      height: 1000,
      blobForQuality: type => new Blob([new Uint8Array(18_000)], { type }),
    });
    const { stage, savedColliders, state } = fakeStage(fake.source, userOrbit, heroOrbit);

    const blob = await captureStageThumbnail(stage, {
      canvas: fake.source,
      currentView: "leaf",
      bounds: shrubBounds,
      diagnosticMode: "lod-tier",
      lodFrozen: false,
      colliders: savedColliders,
    });

    expect(blob.type).toBe("image/webp");
    expect(blob.size).toBe(18_000);
    const after = state();
    expect(after.log.some(entry => entry.startsWith("capture@whole:fig=false:"))).toBe(true);
    expect(after.log.indexOf("figure:false")).toBeLessThan(after.log.findIndex(e => e.startsWith("capture@")));
    expect(after.view).toBe("leaf");
    expect(after.orbit).toEqual(userOrbit);
    expect(after.figure).toBe(true);
    expect(after.diag).toBe("lod-tier");
    expect(after.colliders).toBe(savedColliders);
  });

  it("centres the tree for the crop where a phone's controls had it off centre, and gives the frame back", async () => {
    const orbit: Orbit = { target: [0, 6, 0], yaw: 0, elevation: 0.2, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas({ width: 1170, height: 2532, blobForQuality: type => new Blob([new Uint8Array(9_000)], { type }) });
    const { stage } = fakeStage(fake.source, orbit, orbit, { initialView: "whole" });
    const phone = { top: 60, right: 0, bottom: 130, left: 0 };
    let free: typeof phone | null = phone;
    let shot: typeof phone | null | undefined;
    const { capture } = stage;
    stage.setFree = next => { const was = free; free = next as typeof phone | null; return was; };
    stage.capture = read => { shot = free; return capture(read); };

    await captureStageThumbnail(stage, { canvas: fake.source });
    expect(shot).toBeNull();
    expect(free).toBe(phone);
  });

  it("restores scale figure to false when it was already hidden before capture", async () => {
    const userOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas({
      width: 1200,
      height: 900,
      blobForQuality: type => new Blob([new Uint8Array(14_000)], { type }),
    });
    const { stage, state } = fakeStage(fake.source, userOrbit, userOrbit, {
      initialView: "whole",
      initialFigure: false,
    });

    await captureStageThumbnail(stage, { canvas: fake.source, currentView: "whole" });
    const after = state();
    expect(after.log.some(entry => entry.startsWith("capture@whole:fig=false:"))).toBe(true);
    expect(after.figure).toBe(false);
    expect(after.log).not.toContain("figure:true");
  });

  it("restores saved orbit and scale figure even when stage.frame() mutates orbit and throws (S1)", async () => {
    const userOrbit: Orbit = { target: [0, 2, 0], yaw: 2, elevation: 0.2, distance: 5, closest: 0.5, furthest: 80 };
    const heroOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas();
    const { stage, savedColliders, state } = fakeStage(fake.source, userOrbit, heroOrbit, {
      initialView: "whole",
      onFrame: () => { throw Error("gpu-camera-error"); },
    });

    await expect(captureStageThumbnail(stage, {
      canvas: fake.source,
      currentView: "whole",
      diagnosticMode: "wind-activity",
      colliders: savedColliders,
    })).rejects.toThrow("gpu-camera-error");

    const after = state();
    expect(after.orbit).toEqual(userOrbit);
    expect(after.figure).toBe(true);
    expect(after.diag).toBe("wind-activity");
    expect(after.colliders).toBe(savedColliders);
  });

  it("restores saved view and orbit when leaving leaf view throws mid-transition (S1)", async () => {
    const userOrbit: Orbit = { target: [0, 0, 0], yaw: 0.8, elevation: 0.2, distance: 0.35, closest: 0.05, furthest: 2 };
    const heroOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas();
    let threw = false;
    const { stage, state } = fakeStage(fake.source, userOrbit, heroOrbit, {
      initialView: "leaf",
      onSetView: next => {
        if (next === "whole" && !threw) {
          threw = true;
          throw Error("view-switch-failed");
        }
      },
    });

    await expect(captureStageThumbnail(stage, {
      canvas: fake.source,
      currentView: "leaf",
    })).rejects.toThrow("view-switch-failed");

    const after = state();
    expect(after.view).toBe("leaf");
    expect(after.orbit).toEqual(userOrbit);
  });

  it("restores single-tree scale figure when pair mode activates mid-capture and later exits (S7)", async () => {
    const userOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas();
    let paired = false;
    let drawnFigure = true;
    let savedPairFigure: boolean | null = null;
    let rejectCapture: ((err: Error) => void) | null = null;

    const stage: ThumbnailStage = {
      orbit: () => userOrbit,
      look: () => {},
      frame: () => {},
      setView: () => {},
      figure: () => (paired ? (savedPairFigure ?? true) : drawnFigure),
      setFigure: visible => {
        if (paired) savedPairFigure = visible;
        else drawnFigure = visible;
      },
      capture: () => new Promise((_, reject) => { rejectCapture = reject; }),
    };

    const attempt = captureStageThumbnail(stage, {
      canvas: fake.source,
      currentView: "whole",
      visibility: makeVisibility(false),
    });

    await vi.waitFor(() => expect(rejectCapture).not.toBeNull());
    expect(drawnFigure).toBe(false);

    // Pair mode activates mid-capture: snapshots temporarily hidden figure=false and fails pending capture.
    savedPairFigure = drawnFigure;
    paired = true;
    drawnFigure = false;
    rejectCapture!(Error("capture-unavailable"));

    await expect(attempt).rejects.toThrow("capture-unavailable");
    // While still paired, pair rendering keeps drawnFigure=false, while saved single-tree figure is restored to true.
    expect(drawnFigure).toBe(false);
    expect(stage.figure!()).toBe(true);

    // Leaving pair mode restores the single tree's figure to true.
    paired = false;
    drawnFigure = savedPairFigure!;
    savedPairFigure = null;
    expect(drawnFigure).toBe(true);
    expect(stage.figure!()).toBe(true);
  });

  it("refuses capture when LOD freeze is active without touching freeze state or camera (S2)", async () => {
    const userOrbit: Orbit = { target: [0, 3, 0], yaw: 1.5, elevation: 0.25, distance: 4.5, closest: 0.5, furthest: 80 };
    const heroOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas();
    const { stage, savedColliders, state } = fakeStage(fake.source, userOrbit, heroOrbit, { initialView: "bare" });

    await expect(captureStageThumbnail(stage, {
      canvas: fake.source,
      currentView: "bare",
      diagnosticMode: "lod-tier",
      lodFrozen: true,
      colliders: savedColliders,
    })).rejects.toThrow(/^capture-lod-frozen/);

    const after = state();
    expect(after.log).toEqual([]);
    expect(after.view).toBe("bare");
    expect(after.orbit).toEqual(userOrbit);
    expect(after.diag).toBe("lod-tier");
    expect(after.colliders).toBe(savedColliders);
  });

  it("rejects immediately on visibility loss during capture, restores stage, ignores late frame, and lets the next publish succeed (S5)", async () => {
    const userOrbit: Orbit = { target: [0, 2, 0], yaw: 1.1, elevation: 0.2, distance: 6, closest: 0.5, furthest: 80 };
    const heroOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas({
      blobForQuality: type => new Blob([new Uint8Array(16_000)], { type }),
    });
    const visibility = makeVisibility(false);
    let deliverLateFrame: (() => void) | null = null;
    let captureAttempt = 0;

    const { stage, savedColliders, state } = fakeStage(fake.source, userOrbit, heroOrbit, {
      initialView: "bare",
      capture: async <T>(read: (c: HTMLCanvasElement) => T) => {
        captureAttempt++;
        if (captureAttempt === 1) {
          return await new Promise<T>(resolve => {
            deliverLateFrame = () => resolve(read(fake.source));
          });
        }
        return read(fake.source);
      },
    });

    const job = vi.fn(async () => ({ buildMs: 55 })) as unknown as typeof import("./trees").libraryJob;
    const send = vi.fn(async () => new Response(JSON.stringify({ id: "t-2", url: "/?tree=t-2" }), {
      status: 201,
      headers: { "content-type": "application/json" },
    })) as unknown as typeof fetch;

    const first = publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      capture: async signal => ({
        blob: await captureStageThumbnail(stage, {
          canvas: fake.source,
          currentView: "bare",
          diagnosticMode: "lod-tier",
          colliders: savedColliders,
          signal,
          visibility,
        }),
        buildMs: 42,
      }),
      job,
      send,
      origin: "https://telperion.test",
    });

    await vi.waitFor(() => expect(deliverLateFrame).not.toBeNull());
    // Tab hides before the scheduled animation frame arrives.
    visibility.setHidden(true);

    await expect(first).rejects.toThrow("studio-hidden");
    expect(publishing()).toBe(false);
    expect(visibility.listenerCount()).toBe(0);
    // Stage was restored immediately before any late frame arrived.
    expect(state().view).toBe("bare");
    expect(state().orbit).toEqual(userOrbit);
    expect(state().figure).toBe(true);
    expect(state().colliders).toBe(savedColliders);

    // Late rAF delivery after hiding is safely ignored (does not draw or throw).
    const drawsBefore = fake.ops.drawArgs.length;
    deliverLateFrame!();
    await Promise.resolve();
    expect(fake.ops.drawArgs.length).toBe(drawsBefore);

    // Tab becomes visible again: a subsequent publication succeeds cleanly.
    visibility.setHidden(false);
    const second = await publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      capture: async signal => ({
        blob: await captureStageThumbnail(stage, {
          canvas: fake.source,
          currentView: "bare",
          diagnosticMode: "lod-tier",
          colliders: savedColliders,
          signal,
          visibility,
        }),
        buildMs: 42,
      }),
      job,
      send,
      origin: "https://telperion.test",
    });
    expect(second).toEqual({ id: "t-2", url: "https://telperion.test/?tree=t-2" });
    expect(publishing()).toBe(false);
  });
});

describe("captureLiveStudioThumbnail guards (S2 & S3)", () => {
  function studioFixture(overrides: Partial<LiveStudioCaptureState> = {}) {
    const fake = makeFakeCanvas({
      blobForQuality: type => new Blob([new Uint8Array(12_000)], { type }),
    });
    const orbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const captureSpy = vi.fn(async <T>(read: (c: HTMLCanvasElement) => T) => read(fake.source));
    const stage: ThumbnailStage = {
      orbit: () => orbit,
      look: vi.fn(),
      frame: vi.fn(),
      setView: vi.fn(),
      setDiagnosticMode: vi.fn(),
      setColliders: vi.fn(),
      capture: captureSpy,
    };
    const state: LiveStudioCaptureState = {
      ready: true,
      refused: false,
      measuring: false,
      growing: null,
      working: OPENING_PARAMS,
      params: OPENING_PARAMS,
      view: "whole",
      exploring: false,
      paired: false,
      shaped: false,
      sceneModified: false,
      displayedAge: OPENING_PARAMS.family.age,
      stats: { bounds: { min: [-3, 0, -3], max: [3, 12, 3] }, buildMs: 38 },
      stage,
      canvas: fake.source,
      diagnosticMode: "off",
      lodFrozen: false,
      colliders: null,
      ...overrides,
    };
    return { state, stage, captureSpy, fake };
  }

  it("refuses scene-shaped/pruned trees and historical-year inspection without touching the stage (S3)", async () => {
    const shaped = studioFixture({ shaped: true });
    await expect(
      captureLiveStudioThumbnail(() => shaped.state, OPENING_PARAMS, new AbortController().signal, makeVisibility(false)),
    ).rejects.toThrow(/^capture-scene-mismatch/);
    expect(shaped.captureSpy).not.toHaveBeenCalled();

    const obstacles = studioFixture({ sceneModified: true });
    await expect(
      captureLiveStudioThumbnail(() => obstacles.state, OPENING_PARAMS, new AbortController().signal, makeVisibility(false)),
    ).rejects.toThrow(/^capture-scene-mismatch/);
    expect(obstacles.captureSpy).not.toHaveBeenCalled();

    const historical = studioFixture({ displayedAge: OPENING_PARAMS.family.age - 5 });
    await expect(
      captureLiveStudioThumbnail(() => historical.state, OPENING_PARAMS, new AbortController().signal, makeVisibility(false)),
    ).rejects.toThrow(/^capture-scene-mismatch/);
    expect(historical.captureSpy).not.toHaveBeenCalled();
  });

  it("refuses if parameters change mid-capture so the thumbnail can never depict a different tree (S3)", async () => {
    const { state, fake } = studioFixture();
    const edited: GrowerParams = { ...OPENING_PARAMS, seed: OPENING_PARAMS.seed + 1 };
    state.stage = {
      ...state.stage!,
      async capture<T>(read: (c: HTMLCanvasElement) => T) {
        // User or agent edits seed while the capture frame is in flight.
        state.params = edited;
        state.working = edited;
        return read(fake.source);
      },
    };

    await expect(
      captureLiveStudioThumbnail(() => state, OPENING_PARAMS, new AbortController().signal, makeVisibility(false)),
    ).rejects.toThrow(/^capture-stale-tree/);
  });
});

describe("publish() live WebGPU capture and fallback contract", () => {
  const okFetch = () => {
    const uploads: { body: Blob; headers: Record<string, string> }[] = [];
    const send = vi.fn(async (_url: string | URL | Request, init?: RequestInit) => {
      uploads.push({
        body: init!.body as Blob,
        headers: init!.headers as Record<string, string>,
      });
      return new Response(JSON.stringify({ id: "tree-42", url: "/?tree=tree-42" }), {
        status: 201,
        headers: { "content-type": "application/json" },
      });
    }) as unknown as typeof fetch;
    return { send, uploads };
  };

  it("uploads the live WebGPU WebP thumbnail and still runs worker validation with capture: false", async () => {
    const gpuBytes = new Uint8Array([0x52, 0x49, 0x46, 0x46, 1, 2, 3, 4]);
    const gpuBlob = new Blob([gpuBytes], { type: "image/webp" });
    const jobCalls: boolean[] = [];
    const seenParams: GrowerParams[] = [];
    const job = vi.fn(async (_family: unknown, capture: boolean) => {
      jobCalls.push(capture);
      return { buildMs: 91 };
    }) as unknown as typeof import("./trees").libraryJob;
    const { send, uploads } = okFetch();

    const result = await publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      capture: async (_signal, params) => {
        seenParams.push(params);
        return { blob: gpuBlob, buildMs: 47 };
      },
      job,
      send,
      origin: "https://telperion.test",
    });

    expect(result).toEqual({ id: "tree-42", url: "https://telperion.test/?tree=tree-42" });
    expect(seenParams).toEqual([OPENING_PARAMS]);
    expect(jobCalls).toEqual([false]);
    expect(uploads).toHaveLength(1);
    const jsonBytes = Number(uploads[0].headers["X-Tree-Bytes"]);
    const uploaded = new Uint8Array(await uploads[0].body.arrayBuffer());
    const meta = JSON.parse(new TextDecoder().decode(uploaded.slice(0, jsonBytes)));
    expect(meta.metrics.buildMs).toBe(47);
    expect(Array.from(uploaded.slice(jsonBytes))).toEqual(Array.from(gpuBytes));
  });

  it("NEVER silently falls back to portrait-raster.ts when live WebGPU capture fails", async () => {
    const job = vi.fn(async () => ({ blob: new Blob([new Uint8Array(8)], { type: "image/webp" }), buildMs: 12 })) as unknown as typeof import("./trees").libraryJob;
    const { send } = okFetch();

    await expect(publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      capture: async () => { throw Error("capture-blank"); },
      job,
      send,
      origin: "https://telperion.test",
    })).rejects.toThrow("capture-blank");
    expect(job).not.toHaveBeenCalled();

    // Oversized WebGPU blob is also refused without falling back.
    await expect(publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      capture: async () => ({ blob: new Blob([new Uint8Array(THUMBNAIL_MAX_BYTES + 1)], { type: "image/webp" }) }),
      job,
      send,
      origin: "https://telperion.test",
    })).rejects.toThrow("under 60 KiB");
    expect(job).not.toHaveBeenCalled();
  });

  it("falls back to portrait-raster.ts worker only when no live WebGPU capturer is supplied", async () => {
    const rasterBytes = new Uint8Array([9, 8, 7, 6]);
    const jobCalls: boolean[] = [];
    const job = vi.fn(async (_family: unknown, capture: boolean) => {
      jobCalls.push(capture);
      return { blob: new Blob([rasterBytes], { type: "image/webp" }), buildMs: 123 };
    }) as unknown as typeof import("./trees").libraryJob;
    const { send, uploads } = okFetch();

    await publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      job,
      send,
      origin: "https://telperion.test",
    });

    expect(jobCalls).toEqual([true]);
    const jsonBytes = Number(uploads[0].headers["X-Tree-Bytes"]);
    const uploaded = new Uint8Array(await uploads[0].body.arrayBuffer());
    expect(Array.from(uploaded.slice(jsonBytes))).toEqual(Array.from(rasterBytes));
  });
});
