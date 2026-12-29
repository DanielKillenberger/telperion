import { afterEach, expect, it, vi } from "vitest";
import type { SceneRow } from "@telperion/render";
import { AHEAD, WindTrack, draw, sample } from "./wind-track";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

function setup() {
  let time = 0;
  vi.spyOn(performance, "now").mockImplementation(() => time);
  const frames = new Map<number, FrameRequestCallback>();
  let id = 0;
  vi.stubGlobal("requestAnimationFrame", (f: FrameRequestCallback) => {
    frames.set(++id, f);
    return id;
  });
  vi.stubGlobal("cancelAnimationFrame", (i: number) => frames.delete(i));
  const advance = (ms: number) => {
    time += ms;
    const pending = [...frames.values()];
    frames.clear();
    for (const frame of pending) frame(time);
  };
  let row: SceneRow = { windStrength: 0, windDirection: 90 };
  const stage = { scene: () => row, setScene: (value: SceneRow) => { row = value; } };
  return { advance, stage, track: new WindTrack() };
}

it("glides from the displayed strength even when a slider move interrupts another", () => {
  const { advance, stage, track } = setup();
  track.play(stage, { ...stage.scene(), windStrength: 1 });
  expect(stage.scene().windStrength).toBe(0);
  advance(100);
  expect(stage.scene().windStrength).toBe(0.5);
  track.play(stage, { ...stage.scene(), windStrength: 0 });
  advance(100);
  expect(stage.scene().windStrength).toBe(0.25);
  expect(track.strength(100, 0)).toBe(0.5);
  advance(100);
  expect(stage.scene()).toEqual({ windStrength: 0, windDirection: 90 });
});

it("replays the drawn inputs on elapsed time and keeps the shared scene steady", () => {
  const { advance, stage, track } = setup();
  const still = stage.scene();
  track.play(stage, still, [{ time: 2000, strength: 1 }]);
  for (let take = 0; take < 2; take++) {
    advance(1000);
    expect(stage.scene().windStrength).toBe(0.5);
    expect(track.scene(stage)).toBe(still);
    advance(1000);
    expect(stage.scene().windStrength).toBe(1);
    advance(2000);
    expect(stage.scene().windStrength).toBe(0.5);
    advance(AHEAD - 4000);
    expect(stage.scene()).toBe(still);
    if (!take) track.play(stage, still, "replay");
  }
});

it("keeps the full curve on replay at its peak and after moving the slider", () => {
  const { advance, stage, track } = setup();
  track.play(stage, stage.scene(), [{ time: 2000, strength: 1 }]);
  advance(2000);
  track.play(stage, track.scene(stage), "replay");
  advance(200); // Glide from the peak back to the original starting strength.
  expect(stage.scene().windStrength).toBe(0);
  advance(1000);
  expect(stage.scene().windStrength).toBe(0.5);
  const next = { windStrength: 0.75 };
  track.play(stage, next);
  advance(200);
  track.play(stage, next, "replay");
  advance(200 + 4000);
  expect(stage.scene().windStrength).toBe(0.5);
  expect(track.scene(stage)).toBe(next);
  advance(2000);
  expect(stage.scene().windStrength).toBe(0);
  advance(200);
  expect(stage.scene()).toBe(next);
});

it("keeps the wind running through a lighting change and retains the new light", () => {
  const { advance, stage, track } = setup();
  track.play(stage, stage.scene(), [{ time: 2000, strength: 1 }]);
  advance(2000);
  track.apply(stage, { sunElevation: 35 });
  expect(stage.scene()).toMatchObject({ windStrength: 1, sunElevation: 35 });
  advance(2000);
  expect(stage.scene()).toMatchObject({ windStrength: 0.5, sunElevation: 35 });
  advance(2000);
  expect(stage.scene()).toMatchObject({ windStrength: 0, sunElevation: 35 });
});

it("cancels the scheduled draw and restores the scene before leaving a stage", () => {
  const { advance, stage, track } = setup();
  track.play(stage, stage.scene(), [{ time: 500, strength: 1 }]);
  advance(500);
  track.stop();
  expect(stage.scene().windStrength).toBe(0);
  stage.setScene({ windStrength: 0.75 });
  advance(500);
  expect(stage.scene().windStrength).toBe(0.75);
});

it("overwrites just the interval traced backwards, including repeated touches", () => {
  const line = [200, 400, 600, 800].map(time => ({ time, strength: 1 }));
  const edit = draw(line, 800, { time: 400, strength: 0 });
  expect(edit.map(p => p.time)).toEqual([200, 400, 800]);
  expect(sample(edit, 600)).toBe(0.5);
  expect(draw(edit, 400, { time: 400, strength: 1 })).toEqual([line[0], line[1], line[3]]);
});
