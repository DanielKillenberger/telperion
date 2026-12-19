import { describe, expect, it, vi } from "vitest";
import type { ColliderOverlayData, DiagnosticMode, View } from "@telperion/render";
import type { Orbit } from "@telperion/render/orbit";
import { OPENING_PARAMS } from "@telperion/render/params";
import { publish, type Fields } from "./publish";
import {
  captureStageThumbnail,
  drawSquareThumbnail,
  encodeWebpThumbnail,
  fitSquareOrbit,
  squareCropRect,
  THUMBNAIL_BACKGROUND,
  THUMBNAIL_MAX_BYTES,
  THUMBNAIL_QUALITIES,
  THUMBNAIL_SIZE,
  type ThumbnailStage,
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

describe("WebGPU thumbnail framing and crop", () => {
  it("computes a centered square crop for landscape, portrait and square canvases", () => {
    expect(squareCropRect(1920, 1080)).toEqual({ sx: 420, sy: 0, side: 1080 });
    expect(squareCropRect(750, 1334)).toEqual({ sx: 0, sy: 292, side: 750 });
    expect(squareCropRect(512, 512)).toEqual({ sx: 0, sy: 0, side: 512 });
  });

  it("pulls back only when the center square crop would clip a wide shrub or tall portrait tree", () => {
    const hero: Orbit = { target: [0, 5, 0], yaw: 0.4, elevation: 0.3, distance: 10, closest: 1, furthest: 80 };
    // Tall spruce on landscape: height dominates horizontal diagonal, no pullback needed.
    const spruce = { min: [-2, 0, -2] as const, max: [2, 16, 2] as const };
    expect(fitSquareOrbit(hero, 1600, 900, spruce)).toBe(hero);
    // Wide rosemary shrub on landscape: horizontal span > height, pulls back up to canvas aspect.
    const shrub = { min: [-1.5, 0, -1.5] as const, max: [1.5, 0.8, 1.5] as const };
    expect(fitSquareOrbit(hero, 1600, 900, shrub).distance).toBeCloseTo(10 * (1600 / 900));
    // Tall spruce on portrait canvas: height > horizontal span, pulls back up to 1 / aspect.
    expect(fitSquareOrbit(hero, 600, 1200, spruce).distance).toBeCloseTo(20);
    // Square canvas never pulls back.
    expect(fitSquareOrbit(hero, 900, 900, shrub)).toBe(hero);
    // Respects furthest limit.
    expect(fitSquareOrbit({ ...hero, furthest: 12 }, 1600, 900, shrub).distance).toBe(12);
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
  function fakeStage(canvas: HTMLCanvasElement, initialOrbit: Orbit, framedOrbit: Orbit, failCapture?: Error) {
    let orbit: Orbit | null = initialOrbit;
    let view: View = "leaf";
    let diag: DiagnosticMode = "lod-tier";
    let frozen = true;
    const savedColliders: ColliderOverlayData = { geometry: new Float32Array(7), runs: new Uint32Array([0]) };
    let colliders: ColliderOverlayData | null = savedColliders;
    const log: string[] = [];

    const stage: ThumbnailStage = {
      orbit: () => orbit,
      look: next => { orbit = next; log.push(`look:${next.distance.toFixed(2)}`); },
      frame: () => { orbit = framedOrbit; log.push("frame"); },
      setView: next => { view = next; log.push(`view:${next}`); },
      setDiagnosticMode: mode => { diag = mode; log.push(`diag:${mode}`); },
      setLodFrozen: value => { frozen = value; log.push(`frozen:${value}`); },
      setColliders: value => { colliders = value; log.push(`colliders:${value ? "on" : "off"}`); },
      async capture<T>(read: (c: HTMLCanvasElement) => T) {
        log.push(`capture@${view}:${orbit?.distance.toFixed(2)}`);
        if (failCapture) throw failCapture;
        return read(canvas);
      },
    };
    return {
      stage,
      savedColliders,
      state: () => ({ orbit, view, diag, frozen, colliders, log }),
    };
  }

  it("frames whole front view, hides overlays during capture, and restores exact state afterward", async () => {
    const userOrbit: Orbit = { target: [0, 1.3, 0], yaw: 1.2, elevation: 0.1, distance: 0.4, closest: 0.05, furthest: 2 };
    const heroOrbit: Orbit = { target: [0, 0.5, 0], yaw: 0.4, elevation: 0.3, distance: 3, closest: 0.5, furthest: 40 };
    const shrubBounds = { min: [-1.2, 0, -1.2] as const, max: [1.2, 0.8, 1.2] as const };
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
      lodFrozen: true,
      colliders: savedColliders,
    });

    expect(blob.type).toBe("image/webp");
    expect(blob.size).toBe(18_000);
    const after = state();
    // Captured in whole view with square-fit distance pullback (3 * 1.6 = 4.80).
    expect(after.log).toContain("capture@whole:4.80");
    // Exact user state restored.
    expect(after.view).toBe("leaf");
    expect(after.orbit).toEqual(userOrbit);
    expect(after.diag).toBe("lod-tier");
    expect(after.frozen).toBe(true);
    expect(after.colliders).toBe(savedColliders);
  });

  it("restores view, orbit and overlays even when capture fails", async () => {
    const userOrbit: Orbit = { target: [0, 2, 0], yaw: 2, elevation: 0.2, distance: 5, closest: 0.5, furthest: 80 };
    const heroOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    const fake = makeFakeCanvas({ pixels: blankTransparent });
    const { stage, savedColliders, state } = fakeStage(fake.source, userOrbit, heroOrbit);

    await expect(captureStageThumbnail(stage, {
      canvas: fake.source,
      currentView: "bare",
      diagnosticMode: "wind-activity",
      lodFrozen: true,
      colliders: savedColliders,
    })).rejects.toThrow("capture-blank");

    const after = state();
    expect(after.view).toBe("bare");
    expect(after.orbit).toEqual(userOrbit);
    expect(after.diag).toBe("wind-activity");
    expect(after.frozen).toBe(true);
    expect(after.colliders).toBe(savedColliders);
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
    const job = vi.fn(async (_family: unknown, capture: boolean) => {
      jobCalls.push(capture);
      return { buildMs: 91 };
    }) as unknown as typeof import("./trees").libraryJob;
    const { send, uploads } = okFetch();

    const result = await publish(OPENING_PARAMS, sampleFields, "tok", new AbortController().signal, {
      capture: async () => ({ blob: gpuBlob, buildMs: 47 }),
      job,
      send,
      origin: "https://telperion.test",
    });

    expect(result).toEqual({ id: "tree-42", url: "https://telperion.test/?tree=tree-42" });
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
