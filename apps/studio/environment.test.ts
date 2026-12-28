import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";
import { PRESETS } from "telperion";
import { OPENING_PARAMS } from "@telperion/render/params";
import {
  cutNothing, groundPoint, isOpen, ndcOf, OPEN_SKY, planePoint,
  type EnvironmentPick, type Obstacle, type Ray, type WoodHit,
} from "@telperion/render/environment";
import {
  START, SCENARIOS, SHAPES, branchCut, cutId, edit, fields, label, place, previewOf, reachOf, redo, replaced,
  summary, topping, toppingOf, undo, withCut, withField,
} from "./environment";
import { begun, chosen, regrown, restated } from "./environment-draft";
import { Environment } from "./EnvironmentPanel";
import type { EnvironmentSession } from "./environment-session";
import { carried, cutting, moving, placing, type Canvas } from "./environment-tools";

/* studio-environment-and-pruning: the editor's own arithmetic, with no
   page and no renderer. What grows is tested where it grows
   (`grow-in.test.ts`, the renderer's `environment` tests). */

const WALL = place("wall", [3, 0, 1], []);
const down = (x: number, z: number): Ray => ({ origin: [x, 10, z], direction: [0, -1, 0] });
const at = { clientX: 0, clientY: 0, pointerType: "mouse" };

it("undo and redo step whole edits, and put back the specimen a scene card swapped", () => {
  const mine = OPENING_PARAMS;
  const demo = { ...OPENING_PARAMS, seed: 1001 };
  const walled = edit(START, { obstacles: [WALL], cuts: [] });
  const loaded = edit(walled, SCENARIOS[0].environment, { from: mine, to: demo });
  expect(loaded.past).toHaveLength(2);
  const back = undo(loaded);
  expect(back.params).toBe(mine);
  expect(back.history.present.environment.obstacles).toEqual([WALL]);
  const forward = redo(back.history);
  expect(forward.params).toBe(demo);
  expect(forward.history).toEqual(loaded);
  // Clear is one edit, and undoing it is the same scene again.
  const cleared = edit(loaded, OPEN_SKY);
  expect(isOpen(cleared.present.environment)).toBe(true);
  expect(undo(cleared).history.present).toBe(loaded.present);
  // A new edit ends what could be redone; the ends of history stay put.
  expect(edit(back.history, OPEN_SKY).future).toEqual([]);
  expect(undo(START).history).toBe(START);
  expect(redo(loaded).history).toBe(loaded);
});

it("places each of the five shapes on the ground with its own name", () => {
  const taken: Obstacle[] = [];
  for (const shape of SHAPES) {
    const o = place(shape, [1.234, 5, -2.5], taken);
    taken.push(o);
    expect(o.id).toBe(`${shape}-1`);
    const bottom = o.kind === "box" ? o.center[1] - o.size[1] / 2 : o.kind === "sphere" ? o.center[1] - o.radius : o.center[1] - o.height / 2;
    // A roof hangs; everything else stands on the ground.
    if (shape === "roof") expect(bottom).toBeGreaterThan(2);
    else expect(bottom).toBeCloseTo(0);
    expect([o.center[0], o.center[2]]).toEqual([1.23, -2.5]);
  }
  expect(taken.map((o) => o.kind)).toEqual(["box", "box", "box", "sphere", "cylinder"]);
  expect(place("wall", [0, 0, 0], taken).id).toBe("wall-2");
  expect(label("wall-2")).toBe("Wall 2");
  expect(label("back-wall")).toBe("Back wall");
});

it("restates one field of an obstacle and refuses a number it cannot take", () => {
  expect(fields(WALL).map((f) => f.key)).toEqual(["x", "z", "y", "width", "height", "depth", "yaw"]);
  const turned = withField(WALL, "yaw", 90)!;
  expect(turned.kind === "box" && turned.yaw).toBeCloseTo(Math.PI / 2);
  expect(fields(turned).at(-1)).toMatchObject({ value: 90, unit: "°" });
  const tall = withField(WALL, "height", 6)!;
  expect(tall.kind === "box" && tall.size).toEqual([0.4, 6, 6]);
  expect(withField(WALL, "x", -4)!.center).toEqual([-4, 2, 1]);
  const ball = place("sphere", [0, 0, 0], []);
  expect(fields(ball).map((f) => f.key)).toEqual(["x", "z", "y", "radius"]);
  expect(withField(ball, "radius", 2)).toMatchObject({ radius: 2 });
  const post = place("cylinder", [0, 0, 0], []);
  expect(withField(post, "height", 5)).toMatchObject({ height: 5, radius: 0.5 });
  for (const bad of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
    expect(withField(WALL, "width", bad)).toBeNull();
    expect(withField(ball, "radius", bad)).toBeNull();
  }
  expect(withField(WALL, "x", Number.NaN)).toBeNull();
  expect(withField(ball, "depth", 1)).toBeNull();
  expect(replaced({ obstacles: [WALL, ball], cuts: [] }, tall).obstacles).toEqual([tall, ball]);
});

it("makes a topping plane that removes what is above it, and reads it back", () => {
  const cut = topping("cut-1", 25, 2.51);
  expect(cut).toEqual({ id: "cut-1", year: 25, region: { kind: "plane", point: [0, 2.51, 0], outward: [0, -1, 0] } });
  expect(toppingOf(cut.region)).toEqual({ height: 2.51, tilt: 0 });
  const tilted = topping("cut-2", 25, 3, 20);
  expect(toppingOf(tilted.region)).toEqual({ height: 3, tilt: 20 });
  expect(tilted.region.kind === "plane" && Math.hypot(...tilted.region.outward)).toBeCloseTo(1);
  // The shipped scene's cut is the same plane.
  expect(SCENARIOS.find((s) => s.id === "topped")!.environment.cuts).toEqual([topping("topping", 25, 2.51)]);
});

it("puts a branch cut on the wood where it is drawn", () => {
  const hit: WoodHit = { segment: 7, fraction: 0.5, drawn: [2, 6, 0], axis: [1, 0, 0], radius: 0.25, distance: 9 };
  const cut = branchCut("cut-1", 12, hit);
  expect(cut.region).toEqual({ kind: "box", center: [2, 6, 0], size: [0.75, 0.75, 0.75], yaw: 0 });
  expect(toppingOf(cut.region)).toBeNull();
  // A twig's cut is never thinner than a hand can see.
  expect(branchCut("c", 1, { ...hit, radius: 0.001 }).region).toMatchObject({ size: [0.08, 0.08, 0.08] });
  const cuts = [cut];
  expect(cutId(cuts)).toBe("cut-2");
  expect(withCut(cuts, topping("cut-1", 12, 2))).toEqual([topping("cut-1", 12, 2)]);
  expect(withCut(cuts, topping("cut-2", 3, 2)).map((c) => c.id)).toEqual(["cut-1", "cut-2"]);
});

it("summarises the scene and composes what the canvas previews", () => {
  expect(summary(OPEN_SKY)).toBeNull();
  const scene = { obstacles: [WALL, place("roof", [0, 0, 0], [])], cuts: [topping("cut-1", 25, 2)] };
  expect(summary(scene)).toBe("2 obstacles · 1 cut");
  expect(summary({ obstacles: [WALL], cuts: [] })).toBe("1 obstacle");
  expect(previewOf(OPEN_SKY, {})).toBeNull();
  const moved = { ...WALL, center: [5, 2, 1] } as Obstacle;
  const preview = previewOf(scene, { selected: "wall-1", moving: moved, ghost: place("box", [1, 0, 1], []), refused: WALL,
    cuts: [scene.cuts[0].region], reach: 4 })!;
  expect(preview.obstacles.map((o) => [o.id, o.state])).toEqual(
    [["wall-1", "selected"], ["roof-1", "idle"], ["box-1", "ghost"], ["refused", "invalid"]]);
  expect(preview.obstacles[0].center).toEqual([5, 2, 1]);
  expect(preview.cuts).toEqual([{ region: scene.cuts[0].region, reach: 4 }]);
  expect(reachOf("touch", 844)).toBeGreaterThan(3 * reachOf("mouse", 844));
  expect(cutNothing({ severed: 0, removedSegments: 0, removedCarbon: 0, removedReserve: 0 })).toBe(true);
  expect(cutNothing({ severed: 0, removedSegments: 0, removedCarbon: 0.02, removedReserve: 0 })).toBe(false);
});

it("ships four scenes on shipped trees, each one specimen and one editable scene", () => {
  expect(SCENARIOS.map((s) => s.id)).toEqual(["alcove", "wall", "overhang", "topped"]);
  for (const scenario of SCENARIOS) {
    expect(PRESETS.some((preset) => preset.id === scenario.preset)).toBe(true);
    expect(scenario.seed).toBe(1001);
    expect(isOpen(scenario.environment)).toBe(false);
    for (const cut of scenario.environment.cuts) expect(cut.year).toBeLessThanOrEqual(scenario.age);
    if (scenario.from !== undefined) expect(scenario.from).toBeLessThan(scenario.environment.cuts[0].year);
  }
});

it("turns a pointer into the canvas's own coordinates and a place on the ground", () => {
  const rect = { left: 10, top: 20, width: 390, height: 844 };
  expect(ndcOf({ clientX: 10, clientY: 20 }, rect)).toEqual([-1, 1]);
  expect(ndcOf({ clientX: 205, clientY: 442 }, rect)).toEqual([0, 0]);
  expect(ndcOf({ clientX: 400, clientY: 864 }, rect)).toEqual([1, -1]);
  expect(groundPoint({ origin: [0, 5, 5], direction: [0, -1, -1] })).toEqual([0, 0, 0]);
  // Beside the ground, or with the ground behind the eye, there is no place.
  expect(groundPoint({ origin: [0, 5, 0], direction: [1, 0, 0] })).toBeNull();
  expect(groundPoint({ origin: [0, 5, 0], direction: [0, 1, 0] })).toBeNull();
  expect(planePoint({ origin: [0, 1, 5], direction: [0, 0, -1] }, [0, 0, 2], [0, 0, 1])).toEqual([0, 1, 2]);
});

function canvas(pick: EnvironmentPick | null = null) {
  let ray = down(0, 0);
  const stage: Canvas = { ray: () => ray, pickEnvironment: () => pick };
  return { stage, aim: (next: Ray) => { ray = next; } };
}

it("a placement shows a ghost under the pointer and makes one obstacle where the press lifts", () => {
  const { stage, aim } = canvas();
  const [show, done] = [vi.fn(), vi.fn()];
  const tool = placing(stage, "cylinder", () => [], show, done);
  aim(down(2, 3));
  tool.move(at, false);
  expect(show).toHaveBeenLastCalledWith(expect.objectContaining({ id: "cylinder-1", center: [2, 1.5, 3] }));
  expect(tool.down(at)).toBe(true);
  aim(down(4, -1));
  tool.move(at, true);
  expect(done).not.toHaveBeenCalled();
  tool.up(at);
  expect(done).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ center: [4, 1.5, -1] }));
  expect(show).toHaveBeenLastCalledWith(null);
  // A second finger, or a press that never meets the ground, places nothing.
  tool.down(at);
  tool.cancel();
  aim({ origin: [0, 5, 0], direction: [0, 1, 0] });
  tool.up(at);
  expect(done).toHaveBeenCalledTimes(1);
});

it("a drag carries an obstacle in the preview alone and reports one edit when it lifts", () => {
  const pick: EnvironmentPick = { id: WALL.id, part: "body", point: [3, 4, 1] };
  const { stage, aim } = canvas(pick);
  const [select, show, done] = [vi.fn(), vi.fn(), vi.fn()];
  const tool = moving(stage, (id) => (id === WALL.id ? WALL : undefined), select, show, done);
  expect(tool.down(at)).toBe(true);
  expect(select).toHaveBeenCalledWith(WALL.id);
  for (let step = 1; step <= 20; step += 1) {
    aim(down(3 + step / 10, 1));
    tool.move(at, true);
  }
  // Twenty previews, and nothing for the grower until the pointer lifts.
  expect(show).toHaveBeenCalledTimes(20);
  expect(done).not.toHaveBeenCalled();
  tool.up(at);
  expect(done).toHaveBeenCalledExactlyOnceWith({ ...WALL, center: [5, 2, 1] });
  // A tap selects and edits nothing; a cancelled drag edits nothing.
  tool.down(at);
  tool.up(at);
  tool.down(at);
  aim(down(9, 9));
  tool.move(at, true);
  tool.cancel();
  expect(done).toHaveBeenCalledTimes(1);
  expect(show).toHaveBeenLastCalledWith(null);
  // A press on no obstacle is the camera's.
  expect(moving(canvas(null).stage, () => WALL, select, show, done).down(at)).toBe(false);
});

it("the height handle carries an obstacle up and down, wherever the eye stands", () => {
  const pick: EnvironmentPick = { id: WALL.id, part: "height", point: [3, 4.5, 1] };
  const level: Ray = { origin: [3, 6, 11], direction: [0, 0, -1] };
  expect(carried(WALL, pick, level)!.center).toEqual([3, 3.5, 1]);
  expect(carried(WALL, pick, { origin: [13, 3, 1], direction: [-1, 0, 0] })!.center).toEqual([3, 0.5, 1]);
  // Looking straight down gives no height to read.
  expect(carried(WALL, pick, down(3, 1))).toBeNull();
});

it("a press on living wood chooses a cut, and a plane's drag carries its height", () => {
  const hit: WoodHit = { segment: 1, fraction: 0, drawn: [0, 4, 0], axis: [0, 1, 0], radius: 0.2, distance: 8 };
  const { stage, aim } = canvas();
  const level = (y: number): Ray => ({ origin: [0, y, 10], direction: [0, 0, -1] });
  const choose = vi.fn();
  let wood: WoodHit | null = hit;
  const reaches: number[] = [];
  const pick = (_: Ray, reach: number) => { reaches.push(reach); return wood; };
  const branch = cutting(stage, false, pick, () => 900, choose);
  aim(level(4));
  expect(branch.down(at)).toBe(true);
  expect(choose).toHaveBeenLastCalledWith({ hit });
  expect(branch.down({ ...at, pointerType: "touch" })).toBe(true);
  expect(reaches[1]).toBeGreaterThan(reaches[0]);
  const plane = cutting(stage, true, pick, () => 900, choose);
  plane.down(at);
  expect(choose).toHaveBeenLastCalledWith({ hit, height: 4 });
  aim(level(6));
  plane.move(at, true);
  expect(choose).toHaveBeenLastCalledWith({ hit, height: 6 });
  plane.up(at);
  const calls = choose.mock.calls.length;
  plane.move(at, false);
  expect(choose).toHaveBeenCalledTimes(calls);
  // Beside the tree the press is the camera's.
  // A press cut short takes its choice back; one that lifted has nothing to take.
  choose.mockClear();
  plane.cancel();
  expect(choose).not.toHaveBeenCalled();
  plane.down(at);
  plane.cancel();
  expect(choose.mock.calls.map(([to]) => to?.hit ?? null)).toEqual([hit, null]);
  wood = null;
  expect(plane.down(at)).toBe(false);
  expect(branch.down(at)).toBe(false);
});

it("a plane is put where the press meets the bark, from any height of the eye", () => {
  const { stage, aim } = canvas();
  const choose = vi.fn();
  // A trunk 0.6 m thick on the axis, pressed where its near side is 1.5 m up.
  for (const eye of [1.5, 4, 9]) {
    const long = Math.hypot(eye - 1.5, 7.7);
    const direction: Ray["direction"] = [0, (1.5 - eye) / long, -7.7 / long];
    const distance = 8 / (7.7 / long);
    const drawn: WoodHit["drawn"] = [0, eye + direction[1] * distance, 0];
    aim({ origin: [0, eye, 8], direction });
    cutting(stage, true, () => ({ segment: 0, fraction: 0, drawn, axis: [0, 1, 0], radius: 0.3, distance }), () => 900, choose).down(at);
    expect(choose.mock.lastCall![0].height).toBeCloseTo(1.5, 2);
  }
  // From right above it the look meets no bark: the plane is put at the wood's own place.
  aim({ origin: [0, 10, 0], direction: [0, -1, 0] });
  cutting(stage, true, () => ({ segment: 0, fraction: 0, drawn: [0, 4, 0], axis: [0, 1, 0], radius: 0.3, distance: 6 }), () => 900, choose).down(at);
  expect(choose.mock.lastCall![0].height).toBe(4);
});

it("a cut being placed is untried by any change to it or to the tree under it", () => {
  const hit: WoodHit = { segment: 1, fraction: 0, drawn: [0, 4, 0], axis: [0, 1, 0], radius: 0.2, distance: 8 };
  // A new plane starts a third of the way up; a branch cut waits for its wood.
  const plane = begun(true, 12, 40, 9, []);
  expect([plane.id, plane.year, toppingOf(plane.region!)!.height, plane.state]).toEqual(["cut-1", 12, 2.7, "editing"]);
  const branch = chosen(begun(false, 12, 40, 9, []), { hit });
  expect(branch.region).toEqual(branchCut("cut-1", 12, hit).region);
  // One of the scene's, taken up on a younger tree, comes back to its age.
  expect(begun(false, 3, 30, 9, [], topping("old", 35, 2))).toMatchObject({ plane: true, id: "old", year: 30 });

  const tried = { ...branch, state: "tried" as const, apply: true };
  for (const again of [chosen(tried, { hit }), restated(tried, { year: 11 }), regrown(tried, 40, false)]) {
    expect([again.state, again.apply]).toEqual(["editing", false]);
  }
  expect(restated({ ...plane, state: "tried" }, { height: 3, tilt: 10 })).toMatchObject({ state: "editing", region: topping("", 12, 3, 10).region });
  // Nothing to try again where nothing was tried and the year still stands.
  expect(regrown(branch, 40, false)).toBe(branch);
  // A younger tree brings the year back to its age and keeps the wood chosen.
  expect(regrown(tried, 8, false)).toMatchObject({ year: 8, state: "editing", region: branch.region });
  // Another specimen has other wood: a branch cut lets go of its choice, a plane holds.
  expect(regrown(tried, 40, true)).toMatchObject({ year: 12, region: null, state: "editing" });
  expect(regrown(plane, 40, true)).toBe(plane);
});

it("a cut that failed says so once, right below the button that was pressed", () => {
  const text = "invalid input: a cut";
  const shown = (draft: EnvironmentSession["draft"]) => renderToStaticMarkup(createElement(Environment, {
    age: 40, busy: false,
    env: { environment: OPEN_SKY, face: "pruning", outcomes: {}, open: true, draft, notice: { tone: "error", text } } as unknown as EnvironmentSession,
  }));
  const making = shown(begun(true, 12, 40, 9, []));
  expect(making.split(text)).toHaveLength(2);
  expect(making.indexOf(text)).toBeGreaterThan(making.indexOf("Apply cut"));
  const without = shown(null);
  expect(without.split(text)).toHaveLength(2);
  expect(without.indexOf(text)).toBeLessThan(without.indexOf("Try a scene"));
});
