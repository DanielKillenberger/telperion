import { expect, it } from "vitest";
import { deviceLost, plainError, webGpuIssue } from "./webgpu";

const raw = "Error: WebGPU is unavailable: No suitable graphics adapter found; noop support not compiled in, " +
  "vulkan support not compiled in, metal support not compiled in, dx12 support not compiled in, " +
  "gl support not compiled in, webgpu found no adapters";
const limit = "max_storage_buffers_per_shader_stage: 12 wanted, 8 available";

it("detects a missing API before mounting a renderer", () => {
  expect(webGpuIssue(null, {})).toEqual({ kind: "missing", raw: "WebGPU is unavailable: navigator.gpu is missing" });
  expect(webGpuIssue(null, { gpu: {} })).toBeNull();
});

it.each([
  [raw, "adapter"],
  ["webgpu found no adapters", "adapter"],
  ["No suitable graphics adapter found", "adapter"],
  ["No hardware adapter", "adapter"],
  ["no hardware GPU adapter", "adapter"],
  ['no hardware GPU adapter; the only one offered was the software fallback "SwiftShader"', "software"],
  ["Error: FallbackOnly", "software"],
  ["the GPU device was refused on the device request: denied", "device"],
] as const)("recognizes %s and preserves the diagnostic", (error, kind) => {
  expect(webGpuIssue(error, { gpu: {} })).toEqual({ kind, raw: error });
});

it.each(["Error: the GPU device was refused on limits: ", "DeviceRefused: "])(
  "keeps the limit visible for %s", prefix => {
    expect(webGpuIssue(prefix + limit, {})).toEqual({ kind: "device", raw: prefix + limit, limit });
  },
);

it.each(["the GPU device was refused on the wood's programs: Validation Error",
  "the GPU device was lost: reset", "the browser refused the GPU program", "bad tree: found no adapters"])(
  "keeps unrelated failures distinct even without the API: %s", error => {
    expect(webGpuIssue(error, {})).toBeNull();
  },
);

it("says in plain words that the graphics processor was taken away", () => {
  const lost = "Error: the GPU device was lost: Unknown: context lost";
  expect(deviceLost(lost)).toBe(true);
  expect(plainError(lost)).toMatch(/graphics processor stopped.*another one\.$/);
  expect(plainError(lost)).not.toMatch(/device|context|Error/);
  expect(deviceLost("Error: the surface was lost")).toBe(false);
  expect(plainError("bad tree")).toBe("bad tree");
});
