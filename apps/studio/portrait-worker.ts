import { initializeTreeCore, type Family } from "telperion";
import { toFamily } from "@telperion/render/family";
import { portrait, SIZE } from "./portrait-raster";
import { fromRecipe } from "./trees";

export type Preview = { url: string } | { error: string };

// The page has one canvas and one GPU device. Encode the tiny CPU image
// here so the browser can cache it across drawer mounts like any image.
self.onmessage = async ({ data }: MessageEvent<Family | string | { dusk: Family }>) => {
  try {
    const dusk = typeof data === "object" && "dusk" in data;
    const family = typeof data === "string" ? toFamily(fromRecipe(data)) : dusk ? data.dusk : data;
    const size = dusk ? SIZE * 2 : SIZE;
    const engine = await initializeTreeCore();
    const tree = engine.build(family, { structure: true, foliage: true, mask: false });
    const canvas = new OffscreenCanvas(size, size);
    const context = canvas.getContext("2d");
    if (!context) throw Error("Cannot create preview canvas");
    context.putImageData(new ImageData(portrait(family, tree, size, dusk), size, size), 0, 0);
    const reader = new FileReader();
    reader.onload = () => self.postMessage({ url: String(reader.result) } satisfies Preview);
    reader.onerror = () => self.postMessage({ error: "Cannot read preview" } satisfies Preview);
    reader.readAsDataURL(await canvas.convertToBlob());
  } catch (error) {
    self.postMessage({ error: String(error) } satisfies Preview);
  }
};
