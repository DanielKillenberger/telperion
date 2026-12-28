import { afterEach, expect, it, vi } from "vitest";
import { forestCapture } from "./forest-capture.mjs";

afterEach(() => vi.unstubAllGlobals());

it.each(["bgra8unorm", "rgba8unorm"])("resolves bright gaps in linear light on %s", async format => {
  vi.stubGlobal("GPUBufferUsage", { COPY_DST: 1, MAP_READ: 2 });
  vi.stubGlobal("GPUTextureUsage", { COPY_SRC: 1 });
  vi.stubGlobal("GPUMapMode", { READ: 1 });
  const bytes = new Uint8Array(512);
  const staging = {
    mapAsync: async () => {}, getMappedRange: () => bytes.buffer,
    unmap: () => {}, destroy: vi.fn(),
  };
  const device = {
    createBuffer: () => staging,
    createCommandEncoder: () => ({ copyTextureToBuffer() {}, finish() {} }),
    queue: { submit() {} },
  };
  const context = {
    getConfiguration: () => ({ format, device, usage: 16 }),
    configure: vi.fn(), getCurrentTexture() {},
  };
  const offset = vi.fn();
  const renderer = {
    setPixelOffset: offset,
    draw: () => {
      const [x, y] = offset.mock.lastCall!;
      // A quarter-white pixel above an opaque red one with row padding.
      bytes.fill(x > 0 && y > 0 ? 255 : 0, 0, 3);
      bytes[256 + (format === "bgra8unorm" ? 2 : 0)] = 255;
      return '{"skipped":false}';
    },
  };
  const canvas = { width: 1, height: 2, getContext: () => context };
  const settle = vi.fn();
  const capture = forestCapture(canvas, renderer, { settle });
  const result = await capture.read();
  expect(settle).toHaveBeenCalledTimes(1);
  expect(offset.mock.calls).toEqual([
    [-.25, -.25], [.25, -.25], [-.25, .25], [.25, .25], [0, 0],
  ]);
  expect([...result.rgb]).toEqual([137, 137, 137, 255, 0, 0]);
  expect([...(await capture.read(false)).rgb]).toEqual([0, 0, 0, 255, 0, 0]);
  renderer.draw = () => '{"skipped":true}';
  await expect(capture.read()).rejects.toThrow("not ready");
  expect(offset).toHaveBeenLastCalledWith(0, 0);
  capture.dispose();
  expect(staging.destroy).toHaveBeenCalledOnce();
  expect(context.configure).toHaveBeenLastCalledWith(context.getConfiguration());
});
