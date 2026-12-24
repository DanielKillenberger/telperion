import type { Family } from "telperion/presets";
import type { Growth, Submitted } from "@telperion/render";
import type { Stage as RenderStage } from "@telperion/render/rust-stage";
import { PARAMETERS } from "telperion/internal/parameters";
import { wire } from "telperion/internal/wire";
import { isOpen, type CutEvent, type CutOutcome, type Environment } from "@telperion/render/environment";
import { drawWithWorker, type WorkerRunner } from "./grow-worker-run";

/* ------------------------------------------------------------------ *
 * THE TREE GROWS IN (fn-270 R6; host rulings, 2026-10-14)
 *
 * Every change of the params builds the grown tree at once (owner,
 * 2026-10-14: growing from year 1 "shouldn't be the default mode when you
 * open the harness a new species"); "grow in" grows it from year 1,
 * a whole year a draw; "play the year" steps the grown tree
 * through its last year, budburst to full leaf, autumn, fall and winter,
 * ending at the whole age. Each year grows and is drawn on the CPU, on
 * the page's thread (fn-353): a drawn year stays up for the floor, which
 * lets the canvas paint it, before the next one grows, and a newer request
 * abandons a run between its draws.
 * ------------------------------------------------------------------ */

/** The least time a drawn year stays up during "play the year", so each
 *  month stays legible (host, 2026-10-14), and the canvas paints it before
 *  the next step holds the thread (fn-353). */
export const FLOOR_MS = 150;

/** The engine validates the session horizon once. Only the requested years grow. */
export const LAST_YEAR = PARAMETERS.find(row => row.path === "/age")!.high;

/** Sub-year frame floor during smooth "grow in" playback (`fn-388`): keeps
 *  multi-year shoot extension fluid without dragging. */
export const GROW_STEP_MS = 50;

/** Sub-year unfolding offsets within each simulated year during "grow in":
 *  continuous shoot extension across `(0, 1]` using `drawUnfolding` so
 *  existing foliage stays lush without seasonal bare-winter blinking. */
export const GROW_SUBSTEPS = [0.35, 0.7, 1.0] as const;

/** How many draws "play the year" takes through the last year: a month
 *  each, the host's "4 or more". */
export const DRAWS_A_YEAR = 12;

/** What a request asks of the stage: a tree built at once, grown in from
 *  year 1, or its last year played. */
export type Kind = "build" | "grow" | "year";

/** The ages a grow-in draws: `GROW_SUBSTEPS` unfolding frames per year from
 *  year 1 to the horizon, ending on the exact integer horizon. */
export function growInAges(horizon: number): number[] {
  const ages: number[] = [];
  for (let y = 1; y <= horizon; y += 1) {
    for (const frac of GROW_SUBSTEPS) {
      ages.push(frac === 1.0 ? y : Number((y - 1 + frac).toFixed(2)));
    }
  }
  return ages;
}

/** The ages "play the year" draws: `DRAWS_A_YEAR` steps through the last
 *  year, the last at the whole age. */
export function yearAges(horizon: number): number[] {
  // A seedling has no wood before its first budburst: its year is its whole age.
  if (horizon === 1) return [1];
  return Array.from({ length: DRAWS_A_YEAR }, (_, k) => horizon - 1 + (k + 1) / DRAWS_A_YEAR);
}

export interface Pace {
  /** Whether the run is still the one the panel asked for. */
  current(): boolean;
  /** Told each tree as it goes up, with the age it was drawn at; `wound`
   *  marks the uncut tree shown at a cut's year before the cut is made. */
  drawn(at: number, submitted: Submitted, wound?: boolean): void;
  wait(ms: number): Promise<void>;
  /** Told what a long replay is doing before it holds the thread. */
  note?(text: string): void;
  /** Told each cut as it is made, with what it took. */
  cut?(event: CutEvent, outcome: CutOutcome): void;
}

/** Grows `growth` on to each age and draws it there in turn: each tree
 *  stays up for `stepMs` from its draw before the next step runs.
 *  Stops between draws once the run is not current, and resolves to the
 *  last tree put up, or null when it stopped first. */
export async function drawEach(
  growth: Growth,
  ages: number[],
  pace: Pace,
  stepMs = FLOOR_MS,
  unfolding = false,
): Promise<Submitted | null> {
  let last: Submitted | null = null;
  for (const at of ages) {
    if (last !== null) await pace.wait(stepMs);
    if (!pace.current()) return null;
    growth.growTo(at);
    last = unfolding && growth.drawUnfolding ? growth.drawUnfolding(at) : growth.draw(at);
    pace.drawn(at, last);
  }
  return last;
}

/** The age a label shows: whole years whole, within the year to the
 *  month. */
export function ageLabel(at: number, horizon: number): string {
  const shown = Number.isInteger(at) ? String(at) : at.toFixed(2);
  return `year ${shown} of ${horizon}`;
}

/** The growing tree the stage holds between requests, for "play the
 *  year" to go on from, and the parameters it grows, as their wire text:
 *  two families are the same tree when their text is. */
export interface Held {
  growth: Growth | null;
  family: string | null;
  /** What the held growth grew under, where it is a scene's: its
   *  obstacles and each cut made so far, in the order made, as text.
   *  Null for a tree under the open sky. */
  scene: { obstacles: string; applied: string[] } | null;
}

/** Lets the held growth go. */
export function release(held: Held): void {
  held.growth?.dispose();
  held.growth = null;
  held.family = null;
  held.scene = null;
}

/** What a request asks beside the family: the obstacles and cuts the tree
 *  grows through, and where on its timeline to stand. */
export interface Scene {
  environment: Environment;
  /** A build drawn at this whole age rather than the family's, further
   *  cuts kept for later; `before` leaves that year's own cuts unmade. */
  seek?: { at: number; before?: boolean };
  /** A grow-in begun after this year rather than from year 1. */
  from?: number;
}

/** How long the uncut tree stays up at a cut's year before the cut is
 *  made, during a grow-in: long enough to see what is about to go. */
export const WOUND_MS = 900;

/** How long a note stays up before a long replay holds the thread. */
const NOTE_MS = 32;

/** Cuts in the order they are made: by year, and within a year in the
 *  order they were added. */
export const ordered = (cuts: readonly CutEvent[]): CutEvent[] => [...cuts].sort((a, b) => a.year - b.year);

/** Whether the held growth can go on to be drawn at `at` under these
 *  obstacles and cuts, rather than being grown again from its seed. It
 *  cannot once `at` lies a year or more back, the obstacles differ, a cut
 *  it made was changed, removed or lies ahead of `at`, or a cut still to
 *  make belongs to a year it has already grown past. */
export function reusable(held: Held, key: string, obstacles: string, cuts: readonly CutEvent[], at: number, before: boolean): boolean {
  const { growth, scene } = held;
  if (!growth || !scene || held.family !== key || scene.obstacles !== obstacles) return false;
  const committed = growth.committed();
  if (committed > 0 && at <= committed - 1) return false;
  const made = scene.applied;
  if (made.length > cuts.length || made.some((text, i) => text !== JSON.stringify(cuts[i]))) return false;
  const last = cuts[made.length - 1];
  if (last && (last.year > at || (before && last.year === at))) return false;
  return cuts.slice(made.length).every((cut) => cut.year >= committed);
}

/** Makes each cut due before the tree is drawn at `at`, after its own
 *  year's growth and never grown past, then grows on to `at`. */
function advance(growth: Growth, made: string[], cuts: readonly CutEvent[], at: number, before: boolean, pace: Pace): void {
  for (const cut of cuts.slice(made.length)) {
    if (cut.year > at || (before && cut.year === at)) break;
    if (growth.committed() < cut.year) growth.growTo(cut.year);
    const outcome = growth.cut(cut.region);
    made.push(JSON.stringify(cut));
    pace.cut?.(cut, outcome);
  }
  growth.growTo(at);
}

/** One request under a scene. Every tree it draws is grown through the
 *  one cycle, under the obstacles from germination and through each cut in
 *  its year: a build jumps to its age, a grow-in shows a cut's year before
 *  and after the cut, and a year played ends on the cuts of the last year.
 *  A failure lets the growth go, since a cut may have been half made. */
async function drawScene(grower: Grower, held: Held, kind: Kind, family: Family, pace: Pace, scene: Scene): Promise<Submitted | null> {
  const { obstacles } = scene.environment;
  const cuts = ordered(scene.environment.cuts);
  for (const cut of cuts) {
    if (!Number.isInteger(cut.year) || cut.year < 1) throw new Error(`cut "${cut.id}": year ${cut.year} must be a whole year from 1`);
  }
  const horizon = family.age;
  const before = kind === "build" && scene.seek?.before === true;
  const ages = kind === "build" ? [scene.seek?.at ?? horizon]
    : kind === "grow" ? growInAges(horizon).filter((at) => at > (scene.from ?? 0)) : yearAges(horizon);
  const [key, standing] = [wire(family), JSON.stringify(obstacles)];
  try {
    if ((kind === "grow" && scene.from === undefined) || !reusable(held, key, standing, cuts, ages[0], before)) {
      release(held);
      const growth = grower.beginGrowth(family);
      Object.assign(held, { growth, family: key, scene: { obstacles: standing, applied: [] } });
      if (obstacles.length > 0) growth.setObstacles(obstacles);
      if (ages[0] > 1 && pace.note) {
        pace.note(`growing to year ${Math.ceil(ages[0])}`);
        await pace.wait(NOTE_MS);
        if (!pace.current()) return null;
      }
    }
    const growth = held.growth!;
    const made = held.scene!.applied;
    const put = (at: number) => (kind === "grow" && growth.drawUnfolding ? growth.drawUnfolding(at) : growth.draw(at));
    let last: Submitted | null = null;
    for (const at of ages) {
      if (last !== null) await pace.wait(kind === "grow" ? GROW_STEP_MS : FLOOR_MS);
      if (!pace.current()) return null;
      if (kind === "grow" && cuts.slice(made.length).some((cut) => cut.year === at)) {
        advance(growth, made, cuts, at, true, pace);
        last = put(at);
        pace.drawn(at, last, true);
        await pace.wait(WOUND_MS);
        if (!pace.current()) return null;
      }
      advance(growth, made, cuts, at, before, pace);
      last = put(at);
      pace.drawn(at, last);
    }
    return last;
  } catch (error) {
    release(held);
    throw error;
  }
}

/** What a request draws, on whatever builds and grows trees. */
export interface Grower {
  setTree(family: Family): Submitted;
  beginGrowth(family: Family): Growth;
}

/** One request: the tree built at once, letting any growth go; or grown
 *  in from year 1; or its last year played, on the held growth when it
 *  is this tree's and grown whole, else on a new one. Any new growth
 *  abandons the one held. Under the open sky and at the tree's own age
 *  this is the path it always was; a scene's obstacles, cuts or place on
 *  the timeline take `drawScene`. */
export async function draw(grower: Grower, held: Held, kind: Kind, family: Family, pace: Pace, scene?: Scene): Promise<Submitted | null> {
  if (scene && (!isOpen(scene.environment) || scene.seek || scene.from !== undefined)) {
    return drawScene(grower, held, kind, family, pace, scene);
  }
  if (kind === "build") {
    release(held);
    return grower.setTree(family);
  }
  const whole = held.growth !== null && held.growth.committed() === held.growth.horizon();
  const key = wire(family);
  if (kind === "grow" || held.family !== key || held.scene !== null || !whole) {
    release(held);
    held.growth = grower.beginGrowth(family);
    held.family = key;
  }
  const growth = held.growth!;
  const horizon = growth.horizon();
  return drawEach(
    growth,
    kind === "grow" ? growInAges(horizon) : yearAges(horizon),
    pace,
    kind === "grow" ? GROW_STEP_MS : FLOOR_MS,
    kind === "grow",
  );
}

/** A request to the stage: these params, built, grown in or their year
 *  played. */
export interface Job<P> {
  params: P & { family: { age: number } };
  kind: Kind;
  /** The obstacles, cuts and place on the timeline; none is the open sky. */
  scene?: Scene;
}

/** What the panel hears of a run: the year drawn (null once it ends),
 *  a build's cost, and what each cut took as it is made. */
export interface Hooks {
  growing(label: string | null): void;
  built(ms: number): void;
  cut?(event: CutEvent, outcome: CutOutcome): void;
}

/** The stage, as a run asks it. */
export interface Stage extends Grower, Pick<RenderStage, "waiting" | "frame" | "orbit"> {
  expect(family: Family): void;
  submitStudio(family: Family, packet: Uint8Array): Submitted;
}

/** The stage's run of one request (`latestBuild`'s): `encode` makes the
 *  params the family the renderer takes. A run a newer request abandoned rejects,
 *  and `latestBuild` reports nothing of it. When `runner` is supplied, all CPU
 *  botanical growth runs off-thread in the Studio growth Web Worker, and a
 *  build there starts before the stage it goes up on is ready. */
export function stageRun<P>(
  staged: Stage | Promise<Stage>,
  held: Held,
  encode: (params: Job<P>["params"]) => Family,
  hooks: Hooks,
  runner?: WorkerRunner,
) {
  return async ({ params, kind, scene }: Job<P>, current: () => boolean): Promise<Submitted & { buildMs: number }> => {
    const family = encode(params);
    try {
      const started = performance.now();
      if (kind !== "build" && current()) {
        hooks.growing(kind === "year" ? "Playing year…" : "Growing…");
      }
      // A scene card opens a new specimen with its own viewing side. Follow
      // only its opening replay, and yield as soon as the user moves the camera.
      const followed = kind === "grow" ? await staged : null;
      let opening = followed?.waiting() ?? false;
      let pose = followed?.orbit();
      const pace: Pace = {
        current,
        wait: (ms) => new Promise((resolve) => { setTimeout(resolve, ms); }),
        drawn: (at, _, wound) => {
          if (!current()) return;
          if (opening && followed?.orbit() !== pose) opening = false;
          if (opening) {
            followed?.frame();
            pose = followed?.orbit();
          }
          hooks.growing(ageLabel(at, params.family.age) + (wound ? ", before the cut" : ""));
        },
        note: (text) => { if (current()) hooks.growing(text); },
        cut: (event, outcome) => { if (current()) hooks.cut?.(event, outcome); },
      };
      const submitted = runner
        ? await drawWithWorker(staged, held, kind, family, pace, runner, scene)
        : await draw(await staged, held, kind, family, pace, scene);
      if (submitted === null) throw new Error("abandoned for a newer request");
      const buildMs = performance.now() - started;
      if (kind === "build") hooks.built(buildMs);
      return { ...submitted, buildMs };
    } finally {
      if (current()) hooks.growing(null);
    }
  };
}
