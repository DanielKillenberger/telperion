import { expect, it } from "vitest";
import { NORWAY_SPRUCE, OREGON_WHITE_OAK } from "../src/browser/presets";
import type { Family } from "../src/browser/presets";
import type { Growth, Submitted } from "../src/browser/render";
import { wire } from "../src/browser/wire";
import {
  DRAWS_A_YEAR,
  draw,
  FLOOR_MS,
  GROW_STEP_MS,
  GROW_SUBSTEPS,
  growInAges,
  type Held,
  type Pace,
  yearAges,
} from "./grow-in";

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
    growTo: (age) => { log.push(`grow ${age}`); committed = Math.max(committed, Math.ceil(age)); return committed; },
    draw: (at) => { log.push(`draw ${at}`); return { foliageInstances: at } as unknown as Submitted; },
    drawUnfolding: (at) => { log.push(`unfold ${at}`); return { foliageInstances: at } as unknown as Submitted; },
    dispose: () => { log.push("dispose"); },
  };
}

/** A family's name in the log: the same parameters are the same tree,
 *  whichever object carries them. */
const named = (family: Family) => (wire(family) === wire(OREGON_WHITE_OAK) ? "oak" : wire(family) === wire(NORWAY_SPRUCE) ? "spruce" : "?");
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
  const held: Held = { growth: null, family: null };
  return { log, grower, pace, held, waits };
}

it("grows in across sub-year unfolding frames per year and plays the year on the same tree", async () => {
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
  expect(log).not.toContain("begin oak");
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
