import { expect, it, vi } from "vitest";
import { captureForestTurn, turnPose } from "./forest-motion.mjs";

const read = vi.hoisted(() => vi.fn(async () => ({ rgb: new Uint8Array(3) })));
vi.mock("./forest-capture.mjs", () => ({ forestCapture: () => ({ read, dispose() {} }) }));

it("follows the creek keys, eases into the bend and takes 31 single draws", async () => {
  const path = [[1, 2, 0, 1], [5, 4, 10, 0], [8, 6, 30, -1]];
  const ground = () => 2;
  const eye = (frame: number) => turnPose(path, ground, frame)[0];
  expect(eye(0)).toEqual([1, 3.6, 2]);
  expect(eye(90)).toEqual([5, 3.6, 4]);
  expect(eye(180)).toEqual([8, 3.6, 6]);
  expect(eye(180)[0] - eye(179)[0]).toBeLessThan(eye(179)[0] - eye(178)[0]);
  const device = { queue: { onSubmittedWorkDone() {} } };
  const canvas = { width: 2560, height: 1440, getContext: () => ({ getConfiguration: () => ({ device }) }) };
  const renderer = {
    setLodFrozen: vi.fn(), hasPendingHeroes: () => false,
    setScene: vi.fn(), setWindField: vi.fn(), setWindTime: vi.fn(), setPixelOffset: vi.fn(),
    setCamera: vi.fn(), draw: vi.fn(() => '{"skipped":false}'),
  };
  const write = vi.fn();
  await captureForestTurn({
    canvas, renderer, creek: { path, light: { windStrength: 1 } },
    groundAt: ground, nearWind: { settle() {} }, write,
  });
  expect(renderer.setScene).toHaveBeenCalledWith('{"windStrength":0}');
  expect(renderer.draw).toHaveBeenCalledTimes(42 + 54);
  expect(renderer.setCamera.mock.calls.at(-31)?.slice(0, 3)).toEqual(eye(150));
  expect(read.mock.calls).toEqual(Array(31).fill([false]));
  expect(write).toHaveBeenCalledTimes(31);
  expect(renderer.setLodFrozen.mock.calls).toEqual([[false], [true], [false]]);
  renderer.setLodFrozen.mockClear();
  await captureForestTurn({
    canvas, renderer, creek: { path, light: {} }, groundAt: ground, nearWind: { settle() {} },
    write, draw: renderer.draw,
  });
  expect(renderer.setLodFrozen.mock.calls).toEqual([[false]]);
});
