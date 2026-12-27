import { initializeTreeCore, type Family } from "telperion";
import { portrait } from "./portrait-raster";
import { smallPicture } from "./small-picture";
import { validateFamily } from "../../library/schema";

// Never run a submitted family on the UI thread.
self.onmessage = async ({ data }: MessageEvent<{ family: Family; capture: boolean }>) => {
  try {
    const { family, capture } = data;
    const engine = await initializeTreeCore();
    const tree = engine.build(family, { structure: true, foliage: capture, mask: false });
    validateFamily(family);
    if (!capture) return self.postMessage({ buildMs: tree.diagnostics.timings.buildMs });
    const canvas = new OffscreenCanvas(512, 512);
    const ctx = canvas.getContext("2d")!;
    ctx.putImageData(new ImageData(portrait(family, tree, 512), 512, 512), 0, 0);
    ctx.globalCompositeOperation = "destination-over";
    ctx.fillStyle = "#17221e";
    ctx.fillRect(0, 0, 512, 512);
    const blob = await smallPicture((type, quality) => canvas.convertToBlob({ type, quality }), 60 * 1024, [.88, .7, .5, .3, .12]);
    self.postMessage({ blob, buildMs: tree.diagnostics.timings.buildMs });
  } catch (error) {
    self.postMessage({ error: error instanceof Error ? error.message : String(error) });
  }
};
