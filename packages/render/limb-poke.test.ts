import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { brush, extent, lens, VERTICAL_FOV } from "./limb-poke";
import { orbitOf, pan, push, turn } from "./orbit";

const rect = { left: 24, top: 123, width: 723, height: 389 };
const tree = { min: [-3, 0, -4], max: [3, 12, 4] } as const;
const orbit = orbitOf([0, 7, 12], [0, 6, 0]);
const mid = { clientX: 385.5, clientY: 317.5 };

it("uses the Rust vertical field of view and largest extent", () => {
  const rust = readFileSync("crates/telperion-render/src/camera.rs", "utf8");
  expect(rust).toContain(`FIELD_OF_VIEW: f64 = ${VERTICAL_FOV}.0;`);
  expect(extent(tree)).toBe(12);
});

it.each([1, 2, 1.25])("round trips through the bounds plane at DPR %s", ratio => {
  const aspect = Math.round(rect.width * ratio) / Math.round(rect.height * ratio);
  for (const view of [orbit, turn(orbit, 278, 65), pan(push(turn(orbit, 51, 100), -3), 40, 89)]) {
    const camera = lens(view, rect, aspect)!;
    for (const pixel of [mid, { clientX: 29, clientY: 480 }]) {
      const stroke = camera.stroke(pixel, tree)!;
      const p = camera.project(stroke, 1, "preview")!;
      expect(p.x).toBeCloseTo(pixel.clientX);
      expect(p.y).toBeCloseTo(pixel.clientY);
      expect(p.radius).toBeCloseTo(rect.height / (2 * view.distance * Math.tan(19*Math.PI/180)));
    }
  }
});

it("pushes forward then brushes in screen directions, ignoring jitter", () => {
  const camera = lens(orbit, rect, 723/389)!;
  const start = camera.stroke(mid, tree)!;
  expect(start.centre[1]).toBeCloseTo(6);
  expect(start.direction[2]).toBeLessThan(-.9);
  expect(camera.stroke({ ...mid, clientX:386 }, tree, start)).toBe(start);
  const half = camera.stroke({ ...mid, clientX:389.5 }, tree, start)!;
  expect(half.direction[0]).toBeCloseTo(Math.SQRT1_2);
  const right = camera.stroke({ ...mid, clientX:400 }, tree, half)!;
  expect(right.direction[0]).toBeCloseTo(1);
  const up = camera.stroke({ clientX:400, clientY:290 }, tree, right)!;
  expect(up.direction[1]).toBeGreaterThan(.9);
  expect(up.centre[1]).toBeGreaterThan(6);
});

it("rejects invalid projections and hides offscreen guides", () => {
  expect(lens(orbit, rect, NaN)).toBeNull();
  expect(lens(orbit, { ...rect, height:0 }, 1)).toBeNull();
  const camera = lens(orbit, rect, 1)!;
  expect(camera.stroke({ ...mid, clientY:Infinity }, tree)).toBeNull();
  expect(camera.stroke(mid, { min:[0,0,20], max:[1,1,30] })).toBeNull();
  expect(camera.project(camera.stroke({ ...mid, clientX: -400 }, tree)!, 1, "pressing")).toBeNull();
});

it("reaches both faces of the crown and leaves no weak gaps between samples", () => {
  const view = orbitOf([0,7,12], [0,6,0]);
  const camera = lens(view, rect, 723/389)!;
  const start = camera.stroke(mid, tree)!;
  const contacts = brush(start, tree);
  expect(contacts[0].centre[2]).toBeGreaterThanOrEqual(4);
  expect(contacts.at(-1)!.centre[2]).toBeLessThanOrEqual(-4);
  for (let z = -4; z <= 4; z += .05) {
    const y = 6 + z/12;
    const distance = Math.min(...contacts.map(({ centre: [cx, cy, cz] }) => Math.hypot(cx, cy-y, cz-z)));
    expect(distance).toBeLessThan(.4 * contacts[0].radius);
  }
});

it("places every depth sample along the same off-axis cursor ray after orbit and pan", () => {
  const view = pan(turn(orbit, 140, -40), 12, 22);
  const camera = lens(view, rect, 723/389)!;
  const point = { clientX: 331, clientY: 299 };
  const start = camera.stroke(mid, tree)!;
  const move = camera.stroke(point, tree, start)!;
  for (const contact of brush(move, tree)) {
    const p = camera.project({ ...move, centre:contact.centre }, contact.radius, "pressing")!;
    expect(p.x).toBeCloseTo(point.clientX);
    expect(p.y).toBeCloseTo(point.clientY);
    expect(Math.hypot(...contact.push)).toBeCloseTo(8);
  }
});

it("keeps the halo steady at the same point while reversing the physical push", () => {
  const camera = lens(orbit, rect, 723/389)!;
  const from = (clientX: number) => camera.stroke(mid, tree, camera.stroke({ ...mid, clientX }, tree)!)!;
  const right = from(360);
  const left = from(410);
  expect(brush(right, tree)[0].push[0]).toBeCloseTo(8);
  expect(brush(left, tree)[0].push[0]).toBeCloseTo(-8);
  const halo = camera.project(right, 1, "pressing");
  expect(halo).not.toBeNull();
  expect(camera.project(left, 1, "pressing")).toEqual(halo);
});
