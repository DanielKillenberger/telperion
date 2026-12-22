import { expect, it } from "vitest";
import { frameFree, mix, reach, widest, type Insets } from "./free-frame";
import { lens } from "./limb-poke";
import { eyeOf, orbitOf, turn, type Orbit, type Point } from "./orbit";

const [width, height] = [390, 844];
const screen = { left: 0, top: 0, width, height };
const none: Insets = { top: 0, right: 0, bottom: 0, left: 0 };
const orbit = orbitOf([6, 5, 20], [0, 4, 0]);

/** Where a point in the room lands on the screen, in CSS pixels. */
function at(orbit: Orbit, centre: Point) {
  const seen = lens(orbit, screen, width / height)!
    .project({ centre, ray: [0, 0, 1], direction: [0, 0, 1], travel: 0, clientX: 0, clientY: 0 }, 1, "preview")!;
  return [seen.x, seen.y, seen.radius];
}

it("stands the subject in the middle of the free part, from any side a hand turns to", () => {
  const fitted = { ...orbit, fitted: { across: 1, up: 1.6, width, height } };
  for (const free of [
    { ...none, top: 60, bottom: 130 }, { ...none, top: 60, bottom: 500 }, { ...none, right: 180, top: 50 },
  ]) for (const [dx, dy] of [[0, 0], [250, 0], [-400, 60], [90, -200]]) {
    const hand = turn(fitted, dx, dy);
    const [x, y] = at(frameFree(hand, free, width, height), hand.target);
    expect(x).toBeCloseTo(free.left + (width - free.left - free.right) / 2, 6);
    expect(y).toBeCloseTo(free.top + (height - free.top - free.bottom) / 2, 6);
  }
});

it("keeps the eye where the hand put it but for stepping back, never under the ground", () => {
  const low = { ...orbit, elevation: 0.02, fitted: { across: 1, up: 2, width, height } };
  const framed = frameFree(low, { ...none, top: 60, bottom: 520 }, width, height);
  const back = framed.distance / low.distance;
  const eye = eyeOf(low);
  eyeOf(framed).forEach((value, i) =>
    expect(value).toBeCloseTo(low.target[i] + (eye[i] - low.target[i]) * back, 8));
  expect(eyeOf(framed)[1]).toBeGreaterThan(0);
});

it("steps back only as far as the crown needs", () => {
  const free = { ...none, top: 60, bottom: 140 };
  const scale = (across: number, up: number) =>
    frameFree({ ...orbit, fitted: { across, up, width, height } }, free, width, height).distance / orbit.distance;
  // A wide crown already bound by the screen's width loses nothing to bars above and below.
  expect(scale(1, 1)).toBeCloseTo(1, 10);
  // A tall one shrinks with the height it is given.
  expect(scale(0.2, 1)).toBeCloseTo(844 / 644, 10);
});

it("fits the same crown again when the phone is turned on its side", () => {
  const turned = frameFree({ ...orbit, fitted: { across: 1, up: 1, width, height } }, none, 844, 390);
  // Bound by the width before and by the height after: 390 px across, then 390 px up.
  expect(turned.distance / orbit.distance).toBeCloseTo(390 / 844, 10);
});

it("is the hand's own orbit when nothing covers the canvas it was fitted for", () => {
  const same = frameFree(orbit, none, width, height);
  for (const key of ["yaw", "elevation", "distance"] as const) expect(same[key]).toBeCloseTo(orbit[key], 12);
  same.target.forEach((value, i) => expect(value).toBeCloseTo(orbit.target[i], 10));
});

it("stops short of straight down, where the picture has no up", () => {
  const over = frameFree({ ...orbit, elevation: 1.55 }, { ...none, bottom: 500 }, width, height);
  expect(over.elevation).toBeLessThan(Math.PI / 2);
});

it("reads the crown's reach across and up the picture", () => {
  const bounds = { min: [-1, 0, -3], max: [1, 10, 3] } as const;
  expect(reach(bounds, { ...orbit, yaw: 0, elevation: 0 })).toEqual({ across: 1, up: 5 });
  expect(reach(bounds, { ...orbit, yaw: Math.PI / 2, elevation: 0 }).across).toBeCloseTo(3, 10);
});

it("reads a leaf's or a pair's reach off the pose that fitted it", () => {
  const { across, up } = widest(orbit, width, height);
  expect(across / up).toBeCloseTo(width / height, 10);
  expect(up * 1.15).toBeCloseTo(orbit.distance * Math.tan(19 * Math.PI / 180), 10);
});

it("mixes insets edge by edge", () => {
  expect(mix(none, { top: 10, right: 20, bottom: 30, left: 40 }, 0.5)).toEqual({ top: 5, right: 10, bottom: 15, left: 20 });
});
