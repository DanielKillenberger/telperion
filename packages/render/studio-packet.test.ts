import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { wire } from "telperion/internal/wire";
import { NORWAY_SPRUCE } from "telperion/presets";
import init, { WebStudioWorker } from "./render/telperion_render.js";

/* Wasm memory never shrinks, so what packing a tree takes at its peak stays
 * with the worker, and a large tree's packet is hundreds of megabytes. A Norway
 * spruce's is 43; packing it took 171 until it was written in pieces. */
it("packs a tree without room for its packet", async () => {
  const { memory } = await init({ module_or_path: readFileSync(new URL("./telperion-render.wasm", import.meta.url)) });
  const worker = new WebStudioWorker(), family = wire(NORWAY_SPRUCE);
  worker.glimpse(family);
  const grown = memory.buffer.byteLength;
  const packet = worker.build(family, false);
  expect(packet.byteLength).toBeGreaterThan(2 ** 24);
  expect(memory.buffer.byteLength - grown).toBeLessThan(packet.byteLength / 4);
  expect(new TextDecoder().decode(packet.subarray(0, 4))).toBe("STP1");
}, 60_000);
