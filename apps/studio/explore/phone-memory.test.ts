import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { initSync, WebStudioWorker } from "@telperion/render/bindings";
import { toFamily } from "@telperion/render/family";
import { wire } from "telperion/internal/wire";
import { newTree } from "./causes";
import { phonePreview } from "./phone-memory";

it("gives only the disposable preview a 500 MiB memory and stops the 2,084 MiB tree", () => {
  const file = readFileSync(new URL("../../../packages/render/telperion-render.wasm", import.meta.url));
  const { memory } = initSync({ module: phonePreview(file) });
  const worker = new WebStudioWorker();
  const tree = (n: number) => wire(toFamily(newTree(n)));
  expect(worker.glimpse(tree(3))).toContain("height_m");
  expect(worker.build(tree(3), false).length).toBeGreaterThan(0);
  expect(() => worker.glimpse(tree(1707934002))).toThrow(/twig layer needs .* bytes/);
  const pages = memory.buffer.byteLength / 65536;
  expect(pages).toBeLessThanOrEqual(8000);
  expect(() => memory.grow(8001 - pages)).toThrow(RangeError);
}, 30_000);

it("refuses unexpected module layouts instead of starting without the maximum", () => {
  expect(() => phonePreview(new Uint8Array(8))).toThrow(/No memory/);
  expect(() => phonePreview(new Uint8Array([...new Uint8Array(8), 5, 3, 1, 1, 8]))).toThrow(/Unexpected memory/);
});
