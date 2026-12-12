import { expect, it } from "vitest";
import {
  cameraFromPose, eyeOfCamera,
  type GroveCamera, type Vec3,
} from "@telperion/render/camera";

import { RESUME_BLEND_S, stepBlendPose } from "./landscape-tour";

const pose = { position: [12, 20, 30], target: [12, 20, -70] } as const;

function close(actual: Vec3, expected: Vec3) {
  actual.forEach((value, i) => expect(value).toBeCloseTo(expected[i], 10));
}

function ray(cam: GroveCamera): Vec3 {
  const eye = eyeOfCamera(cam);
  return [cam.target[0] - eye[0], cam.target[1] - eye[1], cam.target[2] - eye[2]];
}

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
