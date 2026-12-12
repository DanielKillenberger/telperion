import { describe, expect, it } from "vitest";
import {
  CAMERA_PRESETS, cameraFromPose, dollyWheel, eyeOfCamera, flyStep, lookDrag, orbitDrag, panDrag, zoomWheel,
  type GroveCamera, type Vec3,
} from "./grove-camera";

import { RESUME_BLEND_S, stepBlendPose } from "./landscape-tour";

const pose = { position: [12, 20, 30], target: [12, 20, -70] } as const;
const start = cameraFromPose(pose);

function close(actual: Vec3, expected: Vec3) {
  actual.forEach((value, i) => expect(value).toBeCloseTo(expected[i], 10));
}

function ray(cam: GroveCamera): Vec3 {
  const eye = eyeOfCamera(cam);
  return [cam.target[0] - eye[0], cam.target[1] - eye[1], cam.target[2] - eye[2]];
}

describe("landscape free-look", () => {
  it("turns right and up in place, retaining a distant look point", () => {
    const turned = lookDrag(start, 90, -38);
    close(eyeOfCamera(turned), pose.position);
    expect(turned.target[0]).toBeGreaterThan(pose.position[0]);
    expect(turned.target[1]).toBeGreaterThan(pose.position[1]);
    expect(Math.hypot(...ray(turned))).toBeCloseTo(100);
    close(lookDrag(turned, -90, 38).target, pose.target);
  });

  it.each([-1, 1])("clamps vertical drag without flipping, then round-trips (%i)", (sign) => {
    const turned = lookDrag(start, 44, sign * 2000);
    expect(turned.elevation).toBeCloseTo(sign * 82 * Math.PI / 180);
    const more = lookDrag(turned, 0, sign * 500);
    close(more.target, turned.target);
    close(eyeOfCamera(more), pose.position);
    const restored = cameraFromPose({ position: eyeOfCamera(more), target: more.target });
    close(ray(restored), ray(turned));
    expect(restored.yaw).toBeCloseTo(turned.yaw);
  });

  it("dollies in either direction through the old orbit stop", () => {
    const cam = lookDrag({ ...start, distance: 3 }, 90, -78);
    const before = eyeOfCamera(cam);
    const next = dollyWheel(cam, -100);
    const after = eyeOfCamera(next);
    expect(next.distance).toBe(cam.distance);
    close(ray(next), ray(cam));
    close(after, [before[0] + ray(cam)[0] / 3, before[1] + ray(cam)[1] / 3, before[2] + ray(cam)[2] / 3]);
    close(dollyWheel(next, 100).target, cam.target);
  });

  it("pans and flies on the camera axes even when aiming below ground", () => {
    const cam = lookDrag(start, 65, 180);
    expect(cam.target[1]).toBeLessThan(0);
    const fly = (code: string) => flyStep(cam, new Set([code]), 1 / 45, "look");
    close(fly("KeyW").target, dollyWheel(cam, -100).target);
    close(fly("KeyS").target, dollyWheel(cam, 100).target);
    close(fly("KeyD").target, panDrag(cam, -7.2, 0, "look").target);
    close(fly("KeyE").target, panDrag(cam, 0, 7.2, "look").target);
    close(ray(fly("KeyQ")), ray(cam));
  });

  it("keeps Grove orbit and zoom anchored on the original target", () => {
    const orbit = orbitDrag(start, 90, -38);
    expect(orbit.target).toEqual(start.target);
    expect(eyeOfCamera(orbit)).not.toEqual(pose.position);
    const zoom = zoomWheel(orbit, -100);
    expect(zoom.target).toEqual(start.target);
    expect(zoom.distance).toBeLessThan(start.distance);
  });
});

it("keeps Grove flight on the visible ray after panning to the eye floor", () => {
  const cam = panDrag(cameraFromPose(CAMERA_PRESETS.establishing.pose), 0, -100);
  expect(cam.target[1]).toBe(0.2);
  expect(eyeOfCamera(cam)[1]).toBe(0.45);
  const moved = flyStep(cam, new Set(["KeyW"]), 0.1);
  expect(moved.target[1]).toBe(cam.target[1]);
  expect(moved.target[2]).toBeLessThan(cam.target[2]);
});

it("resumes through a half-turn without crossing the eye or reversing as the tour moves", () => {
  const blend = { from: pose, elapsed: 0 };
  const aim = (x: number) => ({ position: pose.position, target: [x, 20, 130] as const });
  const mid = stepBlendPose(blend, aim(12.01), RESUME_BLEND_S / 2).pose;
  expect(mid.target[0]).toBeCloseTo(112, 4);
  expect(Math.hypot(...ray(cameraFromPose(mid)))).toBeCloseTo(100);
  const next = stepBlendPose(blend, aim(11.99), 0.01).pose;
  expect(next.target[0]).toBeGreaterThan(110);
  const end = stepBlendPose(blend, aim(11.98), RESUME_BLEND_S);
  expect(end.done).toBe(true);
  close(end.pose.target, aim(11.98).target);
});
