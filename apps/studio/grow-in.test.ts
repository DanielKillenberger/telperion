import { expect, it } from "vitest";
import { NORWAY_SPRUCE, OREGON_WHITE_OAK } from "telperion/presets";
import type { Family } from "telperion/presets";
import type { Growth, Submitted } from "@telperion/render";
import { wire } from "telperion/internal/wire";
import {
  DRAWS_A_YEAR,
  draw,
  FLOOR_MS,
  GROW_STEP_MS,
  GROW_SUBSTEPS,
  growInAges,
  type Held,
  type Pace,
  reusable,
  type Scene,
  WOUND_MS,
  yearAges,
} from "./grow-in";
import type { CutEvent, Obstacle } from "@telperion/render/environment";

/* fn-270 R6 (host rulings, 2026-10-14), on the CPU (fn-353): a grow-in
   draws every whole year from 1, each up for FLOOR_MS before the next year
   grows; "play the year" draws the last year on the tree already grown; a
   trait build lets the growth go; a newer request stops a run between its
   draws. */

function fakeGrowth(horizon: number, log: string[]): Growth {
  let committed = 0;
  return {
    committed: () => committed,
    horizon: () => horizon,
    // The year is grown when its buds open, in the last quarter of it.
    growTo: (age) => { log.push(`grow ${age}`); committed = Math.max(committed, Math.floor(age + 0.25)); return committed; },
    draw: (at) => { expect(Math.floor(at + 0.25)).toBe(committed); log.push(`draw ${at}`); return { foliageInstances: at } as unknown as Submitted; },
    drawUnfolding: (at) => { committed = Math.max(committed, Math.ceil(at)); log.push(`unfold ${at}`); return { foliageInstances: at } as unknown as Submitted; },
    setObstacles: (obstacles) => { log.push(`obstacles ${obstacles.map((o) => o.id).join(",")}`); },
    cut: (region) => {
      if (region.kind === "plane" && region.point[1] < 0) throw new Error("the cut leaves no tree");
      log.push(`cut at ${committed}`);
      return { severed: 1, removedSegments: committed, removedCarbon: 0, removedReserve: 0 };
    },
    pickWood: () => null,
    dispose: () => { log.push("dispose"); },
  };
}

/** A family's name in the log: the same parameters are the same tree,
 *  whichever object carries them. */
const same = (a: Family, b: Family) => wire({ ...a, age: b.age }) === wire(b);
const named = (family: Family) => (same(family, OREGON_WHITE_OAK) ? "oak" : same(family, NORWAY_SPRUCE) ? "spruce" : "?");
/** The oak asked for at another age, as the age dial asks. */
const aged = (age: number): Family => ({ ...OREGON_WHITE_OAK, age });
const OAK = OREGON_WHITE_OAK;

function setup(horizon = 3) {
  const log: string[] = [];
  const grower = {
    setTree: (family: Family) => { log.push(`build ${named(family)}`); return {} as Submitted; },
    beginGrowth: (family: Family) => { log.push(`begin ${named(family)}`); return fakeGrowth(horizon, log); },
  };
  const waits: number[] = [];
  const pace = (current = () => true): Pace => ({
    current,
    drawn: () => undefined,
    wait: async (ms) => { waits.push(ms); log.push(`wait ${ms}`); },
  });
  const held: Held = { growth: null, family: null, scene: null };
  return { log, grower, pace, held, waits };
}

it("grows in across sub-year unfolding frames per year and plays the year from the tree of the summer before", async () => {
  const { log, grower, pace, held, waits } = setup(2);
  await draw(grower, held, "grow", OAK, pace());
  expect(growInAges(2)).toEqual([0.35, 0.7, 1, 1.35, 1.7, 2]);
  expect(log.filter((l) => l.startsWith("unfold"))).toEqual([
    "unfold 0.35",
    "unfold 0.7",
    "unfold 1",
    "unfold 1.35",
    "unfold 1.7",
    "unfold 2",
  ]);
  expect(waits).toEqual(Array(2 * GROW_SUBSTEPS.length - 1).fill(GROW_STEP_MS));
  log.length = 0;
  waits.length = 0;
  // A fresh copy of the same parameters, as the panel makes one each request.
  const last = await draw(grower, held, "year", structuredClone(OAK), pace());
  expect(log.filter((l) => l.startsWith("draw"))).toHaveLength(DRAWS_A_YEAR);
  expect(waits).toEqual(Array(DRAWS_A_YEAR - 1).fill(FLOOR_MS));
  expect(log.slice(0, 2)).toEqual(["dispose", "begin oak"]);
  expect(last).toEqual({ foliageInstances: 2 });
  log.length = 0;
  await draw(grower, held, "build", OAK, pace());
  expect(log).toEqual(["dispose", "build oak"]);
  expect(held.growth).toBeNull();
});

it("a run a newer request replaced stops between its draws, and a new grow-in lets the old state go", async () => {
  const { log, grower, pace, held } = setup();
  let draws = 0;
  const stopped = await draw(grower, held, "grow", OAK, { ...pace(() => draws < 2), drawn: () => { draws += 1; } });
  expect(stopped).toBeNull();
  expect(log.filter((l) => !l.startsWith("wait"))).toEqual([
    "begin oak",
    "grow 0.35",
    "unfold 0.35",
    "grow 0.7",
    "unfold 0.7",
  ]);
  log.length = 0;
  await draw(grower, held, "year", NORWAY_SPRUCE, pace());
  expect(log.slice(0, 2)).toEqual(["dispose", "begin spruce"]);
});


it("a one-year tree plays its year as its whole age, before which there is no wood", () => {
  expect(yearAges(1)).toEqual([1]);
  expect(yearAges(2)).toHaveLength(DRAWS_A_YEAR);
});

/* studio-environment-and-pruning R7: obstacles stand from germination, a
   cut at year Y is made once, after the growth of year Y and before any
   later year, and whatever cannot be reached by growing on is grown again
   from the seed. */

const WALL: Obstacle = { id: "wall", kind: "box", center: [3, 2, 0], size: [0.5, 4, 6], yaw: 0 };
const topped = (id: string, year: number, height = 2): CutEvent =>
  ({ id, year, region: { kind: "plane", point: [0, height, 0], outward: [0, -1, 0] } });
const quiet = (log: string[]) => log.filter((l) => !l.startsWith("wait"));
const under = (cuts: CutEvent[], rest: Omit<Scene, "environment"> = {}, obstacles: Obstacle[] = []): Scene =>
  ({ environment: { obstacles, cuts }, ...rest });

it("the open sky takes the path it always took, and a scene's growth is never played as an open one", async () => {
  const { log, grower, pace, held } = setup(5);
  await draw(grower, held, "build", aged(5), pace(), under([]));
  expect(log).toEqual(["build oak"]);
  log.length = 0;
  await draw(grower, held, "build", aged(5), pace(), under([], {}, [WALL]));
  expect(log).toEqual(["begin oak", "obstacles wall", "grow 5", "draw 5"]);
  log.length = 0;
  // The scene cleared: the walled growth is let go for the tree `setTree` always built.
  await draw(grower, held, "build", aged(5), pace(), under([]));
  expect(log).toEqual(["dispose", "build oak"]);
  expect(held.growth).toBeNull();
  await draw(grower, held, "build", aged(5), pace(), under([], {}, [WALL]));
  log.length = 0;
  // The same tree asked for with no scene: the walled growth is let go.
  await draw(grower, held, "year", aged(5), pace());
  expect(log.slice(0, 2)).toEqual(["dispose", "begin oak"]);
  expect(log).not.toContain("obstacles wall");
  expect(held.scene).toBeNull();
});

it("a direct jump makes each cut in its year and never grows past one waiting", async () => {
  const { log, grower, pace, held } = setup(6);
  const cuts = [topped("late", 4), topped("first", 2), topped("second", 2, 1)];
  const made: string[] = [];
  await draw(grower, held, "build", aged(6), { ...pace(), cut: (event) => made.push(event.id) }, under(cuts));
  // Year order, and within year 2 the order they were added.
  expect(made).toEqual(["first", "second", "late"]);
  expect(quiet(log)).toEqual(["begin oak", "grow 2", "cut at 2", "cut at 2", "grow 4", "cut at 4", "grow 6", "draw 6"]);
});

it("shows a cut's year before or after it, and goes on from Before to After on the same growth", async () => {
  const { log, grower, pace, held } = setup(6);
  const cuts = [topped("top", 3)];
  await draw(grower, held, "build", aged(6), pace(), under(cuts, { seek: { at: 3, before: true } }));
  expect(quiet(log)).toEqual(["begin oak", "grow 3", "draw 3"]);
  log.length = 0;
  await draw(grower, held, "build", aged(6), pace(), under(cuts, { seek: { at: 3 } }));
  expect(log).toEqual(["cut at 3", "grow 3", "draw 3"]);
  log.length = 0;
  await draw(grower, held, "build", aged(6), pace(), under(cuts));
  expect(log).toEqual(["grow 6", "draw 6"]);
  log.length = 0;
  // Back before the cut: the survivor cannot be uncut, so the seed is grown again.
  await draw(grower, held, "build", aged(6), pace(), under(cuts, { seek: { at: 3, before: true } }));
  expect(quiet(log)).toEqual(["dispose", "begin oak", "grow 3", "draw 3"]);
});

it("a grow-in leaves a cut out at 2.7, shows year 3 uncut and then cut, and cuts once", async () => {
  const { log, grower, pace, held, waits } = setup(4);
  const wounds: number[] = [];
  await draw(grower, held, "grow", aged(4), { ...pace(), drawn: (at, _, wound) => { if (wound) wounds.push(at); } }, under([topped("top", 3)]));
  const steps = quiet(log);
  expect(steps.slice(steps.indexOf("unfold 2.7") - 1)).toEqual([
    "grow 2.7", "unfold 2.7",
    "grow 3", "unfold 3",
    "cut at 3", "grow 3", "unfold 3",
    "grow 3.35", "unfold 3.35", "grow 3.7", "unfold 3.7", "grow 4", "unfold 4",
  ]);
  expect(steps.filter((l) => l.startsWith("cut"))).toEqual(["cut at 3"]);
  expect(wounds).toEqual([3]);
  expect(waits.filter((ms) => ms === WOUND_MS)).toHaveLength(1);
});

it("a continuous run and a fresh replay to the same year make the same cuts with the same outcomes", async () => {
  const cuts = [topped("a", 2), topped("b", 4)];
  const run = async (kind: "grow" | "build") => {
    const { grower, pace, held } = setup(5);
    const outcomes: string[] = [];
    await draw(grower, held, kind, aged(5), { ...pace(), cut: (event, outcome) => outcomes.push(`${event.id} ${JSON.stringify(outcome)}`) }, under(cuts));
    return { outcomes, applied: held.scene!.applied };
  };
  expect(await run("grow")).toEqual(await run("build"));
});

it("plays on from a year, growing there first and saying so", async () => {
  const { log, grower, pace, held } = setup(4);
  const notes: string[] = [];
  await draw(grower, held, "grow", aged(4), { ...pace(), note: (text) => notes.push(text) }, under([topped("top", 3)], { from: 2 }));
  expect(notes).toEqual(["growing to year 3"]);
  expect(quiet(log).slice(0, 4)).toEqual(["begin oak", "grow 2.35", "unfold 2.35", "grow 2.7"]);
  expect(quiet(log).at(-1)).toBe("unfold 4");
});

it("grows again from the seed when a cut made is deleted or changed, or an obstacle moves after pruning", async () => {
  const { log, grower, pace, held } = setup(5);
  const cuts = [topped("a", 2), topped("b", 4)];
  await draw(grower, held, "build", aged(5), pace(), under(cuts, {}, [WALL]));
  const again = async (scene: Scene) => {
    log.length = 0;
    await draw(grower, held, "build", aged(5), pace(), scene);
    return quiet(log);
  };
  // Nothing changed: the growth held is the tree asked for.
  expect(await again(under(cuts, {}, [WALL]))).toEqual(["grow 5", "draw 5"]);
  expect((await again(under([cuts[0]], {}, [WALL]))).slice(0, 3)).toEqual(["dispose", "begin oak", "obstacles wall"]);
  expect((await again(under([topped("a", 2, 1)], {}, [WALL]))).slice(0, 2)).toEqual(["dispose", "begin oak"]);
  const moved = { ...WALL, center: [4, 2, 0] } as Obstacle;
  expect(await again(under([topped("a", 2, 1)], {}, [moved]))).toEqual(
    ["dispose", "begin oak", "obstacles wall", "grow 2", "cut at 2", "grow 5", "draw 5"]);
  // A cut added in a year already grown past cannot be made on this growth.
  expect(reusable(held, wire(aged(5)), JSON.stringify([moved]), [topped("a", 2, 1), topped("c", 3)], 5, false)).toBe(false);
  expect(reusable(held, wire(aged(5)), JSON.stringify([moved]), [topped("a", 2, 1), topped("c", 5)], 5, false)).toBe(true);
});

it("a refused cut or year lets the growth go, so nothing half cut is played on", async () => {
  const { log, grower, pace, held } = setup(5);
  await expect(draw(grower, held, "build", aged(5), pace(), under([topped("gone", 2, -1)]))).rejects.toThrow("leaves no tree");
  expect(held).toEqual({ growth: null, family: null, scene: null });
  expect(log.at(-1)).toBe("dispose");
  await expect(draw(grower, held, "build", aged(5), pace(), under([topped("half", 2.5)]))).rejects.toThrow('cut "half": year 2.5');
});

it("a run a newer request replaced stops before its next cut", async () => {
  const { log, grower, pace, held } = setup(5);
  let draws = 0;
  const stopped = await draw(grower, held, "grow", aged(5), { ...pace(() => draws < 3), drawn: () => { draws += 1; } }, under([topped("top", 2)]));
  expect(stopped).toBeNull();
  expect(log).not.toContain("cut at 2");
  expect(held.scene!.applied).toEqual([]);
});
