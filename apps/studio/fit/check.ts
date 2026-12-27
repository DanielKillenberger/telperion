/* What the tab does for the tree check: grows a tree's neighbours off the
 * page, measures them, and draws three specimens for the judge. The work
 * runs longer than one MCP call may, so each part is started once, kept, and
 * read by calling again. */

import { wire as wired } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import { SEED_MAX, type GrowerParams } from "@telperion/render/params";
import { readRow, writeRow } from "@telperion/render/rows";
import { PATHS, row } from "../../../workers/mcp/src/catalogue";
import { ROWS_MAX, type Proof } from "../../../workers/mcp/src/gap";
import type { Case } from "../../../workers/mcp/src/judge";
import { SCREENSHOT_MAX, type Image } from "../../../workers/mcp/src/protocol";
import { points, type Specimen, type Tried } from "../../../workers/mcp/src/rules";
import type { Orbit } from "@telperion/render/orbit";
import { retiredRow } from "../../../library/schema";
import { glance, looksOf } from "../explore/looks";
import { stands, type Metrics } from "../explore/stands";
import { GrowthRefused } from "../growth-client";
import { entryUrl } from "../trees";
import type { Host } from "./mcp-tools";
import { changes } from "./tools";

/** What a host needs beside the tools for the tree check; one without it, as the gift page, does not offer it. */
export interface Bench {
  checks: ReturnType<typeof createChecks>;
  /** The preset the tree started from. */
  base(): string | null;
  /** The path and query that open this very tree, or nothing where the page is private. */
  page(): string | null;
  /** Shows each tree in turn for `look`, then the tree being fitted again, and lets `restore` put view and camera back. */
  aside: NonNullable<Host["tools"]["aside"]>;
  /** An empty sheet for two by two pictures of the canvas, each `tile` wide. */
  sheet(tile?: number): ReturnType<typeof contactSheet>;
  /** Asks the server for what only it may do: judge a tree, or file a gap. */
  ask(what: "judge" | "gap", body: object): Promise<object>;
}

/** Builds a family without drawing it and measures it. `rest` lets the builder's memory go. */
export interface Meter { measure(wire: string): Promise<Record<string, unknown>>; rest(): void }

type Measured = { shape: string; numbers: Specimen; metrics: Metrics };
/** `failed` where the worker broke down, which says nothing of the tree. */
type Grown = Measured | { refused: string; failed?: boolean };
/** Work that outlives a call: started once for its key, then read by calling again. */
interface Job<T> { key: string; stage: string; work: Promise<void>; done: boolean; result?: T; error?: Error }
type Judged = { answer?: string; findings?: { severity: string; text: string }[] };
/** How long a call waits before it says "running". */
const PATIENCE_MS = 18_000;
const KEYS = { height_m: "height_m", crown_width_m: "crown_width_m", crown_base_m: "crown_base_m", dbh_m: "dbh_m", leaf_area_m2: "leaf_area_m2",
  leaves: "retained_instances" } as const;

function read(metrics: Metrics): Measured {
  const at = (key: string, part = "value") => {
    const v = (metrics[key] as Record<string, unknown> | undefined)?.[part];
    return typeof v === "number" ? v : null;
  };
  const numbers = Object.fromEntries(Object.entries(KEYS).map(([name, key]) => [name, at(key)]));
  return { metrics, shape: String(metrics.geometry), numbers: { ...numbers, stems: at("dbh_m", "stems"), leaf_length_m: at("foliage_length_m", "median") } as Specimen };
}

/** What the explorer's two rules say of a tree: whether it is one, and which looks it would lead a sheet with. */
function said(params: GrowerParams, { metrics }: Measured) {
  const { stands: tree, why } = stands(metrics);
  return { is_a_tree: tree, ...(why && { why }), looks: looksOf(glance(toFamily(params), metrics)) };
}

const SEED = "/skeleton/seed";
/** The tree being fitted, also while the page shows another in its place. */
const own = (host: Host) => {
  const { steps, head } = host.live();
  return steps[head].params;
};
const wire = (params: GrowerParams, seed = params.seed) => wired(toFamily({ ...params, seed }));

/** The measures a value moved by over 2 percent, in the order a reader looks for them. */
function moved(start: Specimen, grown: readonly Specimen[]) {
  const names = { height_m: "height", crown_width_m: "spread", dbh_m: "trunk", leaf_area_m2: "leaf area", leaves: "leaves", leaf_length_m: "leaf length" } as const;
  const short = (v: number) => Number(v.toPrecision(3));
  return Object.entries(names).flatMap(([key, name]) => {
    const was = start[key as keyof Specimen], got = grown.flatMap(g => g[key as keyof Specimen] ?? []);
    if (!was || !got.length || !got.some(v => Math.abs(v - was) > 0.02 * was)) return [];
    return [`${name} ${short(Math.min(...got))} to ${short(Math.max(...got))} (was ${short(was)})`];
  });
}

export function createChecks(meter: Meter, patience = PATIENCE_MS) {
  const grown = new Map<string, Promise<Grown>>();
  const settled = new Map<string, Grown>();
  let queue: Promise<unknown> = Promise.resolve();
  let waiting = 0;
  let life = new AbortController();
  let judging: Job<Judged> | null = null;
  let drawing: Job<Image> | null = null;
  let filing: Job<object> | null = null;
  /** The rows whose ends were drawn, by the tree they were drawn on. */
  const drawn = new Set<string>();
  /** The fatal and major faults the judge found, by the tree it saw. */
  const faults = new Map<string, string[]>();
  const published = new WeakMap<GrowerParams, string>();

  /** One build of a family, made once however often it is asked for. */
  function build(family: string): Promise<Grown> {
    const known = grown.get(family);
    if (known) return known;
    waiting++;
    const { signal } = life;
    const work = queue.then(async (): Promise<Grown> => {
      try {
        signal.throwIfAborted();
         return read(await meter.measure(family)); }
      catch (error) { return { refused: (error as Error).message.slice(0, 200), failed: !(error instanceof GrowthRefused) }; }
      finally { if (--waiting === 0) meter.rest(); }
    });
    queue = work;
    grown.set(family, work);
    void work.then(result => { if (!signal.aborted) settled.set(family, result); });
    return work;
  }
  const soon = (work: Promise<unknown>, most = patience) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    return Promise.race([work, new Promise(resolve => { timer = setTimeout(resolve, most); })]).finally(() => clearTimeout(timer));
  };

  function launch<T>(key: string, stage: string, work: (job: Job<T>, signal: AbortSignal) => Promise<T>): Job<T> {
    const job: Job<T> = { key, stage, work: Promise.resolve(), done: false };
    job.work = work(job, life.signal).then(result => { job.result = result; }, error => { job.error = error as Error; }).finally(() => { job.done = true; });
    return job;
  }
  /** The job for `key`, started if it is not the one at hand. */
  function resume<T, J extends Job<T>>(at: J | null, key: string, begin: () => J): J {
    if (at?.key === key) return at;
    if (at && !at.done) throw Error(`pending · Studio is still ${at.stage}`);
    return begin();
  }

  const values = (params: GrowerParams, path: string) => {
    const known = row(path);
    return known ? points(known).map(value => [value, wire({ ...params, family: writeRow(params.family, path, value) })] as const) : [];
  };

  /** The tries of one row as they stand, for the reply and for the proof. */
  function tries(params: GrowerParams, path: string) {
    const start = settled.get(wire(params));
    const found = values(params, path).flatMap(([value, family]) => {
      const got = settled.get(family);
      return got ? [{ value, got }] : [];
    });
    const alive = found.flatMap(({ got }) => "shape" in got ? [got] : []);
    const change = start && "shape" in start ? moved(start.numbers, alive.map(g => g.numbers)) : [];
    const same = !!start && "shape" in start && alive.length > 0 && alive.every(g => g.shape === start.shape);
    return { start, found, moved: change.join("; ") || (same ? "nothing" : "the shape, no measure") };
  }

  async function tryParameters(host: Host, bench: Bench, { paths, draw: nearest }: Record<string, unknown>): Promise<{ result: object; picture?: Image }> {
    if (!Array.isArray(paths) || !paths.length || paths.length > ROWS_MAX || !paths.every(p => typeof p === "string")) throw Error(`bad-argument · paths is 1 to ${ROWS_MAX} row paths`);
    const params = own(host);
    for (const path of paths) {
      if (!row(path)) {
        const why = retiredRow(path);
        throw Error(why ? "retired-row · " + why : "unknown-row · " + path);
      }
      if (path === SEED) throw Error("brief-row · " + path + " picks a specimen and shapes none");
    }
    if (nearest !== undefined && !paths.includes(nearest as string)) throw Error("bad-argument · draw is one of paths");
    const until = Date.now() + patience;
    const work = [build(wire(params)), ...paths.flatMap(path => values(params, path).map(([, family]) => build(family)))];
    await soon(Promise.all(work));
    const families = [wire(params), ...paths.flatMap(path => values(params, path).map(([, family]) => family))];
    const done = families.filter(f => settled.has(f)).length;
    const again = "Call try_parameters again with the same input.";
    if (done < families.length) return { result: { status: "running", done, of: families.length, next: again } };
    const start = settled.get(wire(params))!;
    if ("refused" in start) throw Error("build-refused · " + start.refused);
    let picture: Image | undefined;
    if (typeof nearest === "string") {
      const key = wire(params) + nearest, ends = values(params, nearest).flatMap(([value, family], n, all) =>
        (n === 0 || n === all.length - 1) && "shape" in settled.get(family)! ? [value] : []);
      if (!ends.length) throw Error("build-refused · neither end of " + nearest + " grows");
      const job = drawing = resume<Image, Job<Image>>(drawing, key, () => launch(key, "drawing the ends of " + nearest, (_, signal) =>
        drawEnds(host, bench, [params, ...ends.map(value => ({ ...params, family: writeRow(params.family, nearest, value) }))], signal)));
      await soon(job.work, Math.max(0, until - Date.now()));
      if (!job.done) return { result: { status: "running", stage: job.stage, next: again } };
      drawing = null;
      if (job.error) throw job.error;
      drawn.add(key);
      picture = job.result;
    }
    const result = { status: "done", start: { ...start.numbers, ...said(params, start) },
      ...(picture && { picture: `Top left the tree as it is, then ${nearest} at each of its ends that grows, lowest first.` }), rows: paths.map(path => {
      const known = row(path)!, { found, moved } = tries(params, path);
      return { path, now: readRow(params.family, path), bounds: known.bounds, ...(known.dormant && { asleep_when: known.dormant }), moved,
        ...(!found.length && { note: "It has no upper bound, so its ends cannot be tried." }),
        ...(known.drawn && moved === "nothing" && { note: "The drawing reads it: name it in draw to see both ends." }),
        tries: found.map(({ value, got }) => "refused" in got ? { value, refused: got.refused }
          : { value, same_as_start: got.shape === start.shape, height_m: got.numbers.height_m, crown_width_m: got.numbers.crown_width_m, leaves: got.numbers.leaves,
            ...(!stands(got.metrics).stands && { no_tree: stands(got.metrics).why }) }) };
    }) };
    return { result, picture };
  }

  /** The tries that belong to the tree as it stands; a changed tree has none. */
  function proof(host: Host, bench: Bench, paths: readonly unknown[]): Proof {
    const params = own(host), draft = host.draft(), start = settled.get(wire(params));
    const from = entryUrl(params) || null, page = bench.page();
    const known = start && "shape" in start ? start : null;
    const list = paths.filter((p): p is string => typeof p === "string" && !!row(p)).slice(0, ROWS_MAX);
    return {
      subject: {
        name: draft.common_name.trim() || params.library?.name || "Unnamed tree", scientific: draft.scientific_name.trim(),
        base: params.library?.name ?? bench.base(), age: params.family.age, seed: params.seed,
        published: published.get(params) ?? null, from, page, changed: changes({ ...params, family: params.preset }, params),
        sources: draft.sources, height_m: known?.numbers.height_m ? Math.round(known.numbers.height_m * 10) / 10 : null, shape: known?.shape ?? null,
      },
      tries: Object.fromEntries(list.map(path => {
        const { found, moved } = tries(params, path);
        return [path, { tried: found.map(({ value, got }): Tried => [value, "shape" in got ? got.shape : null]), moved, drawn: drawn.has(wire(params) + path) }];
      })),
      judged: faults.get(wire(params)) ?? null,
    };
  }

  async function checkTree(host: Host, bench: Bench, args: Record<string, unknown>) {
    const params = own(host), draft = host.draft(), family = wire(params);
    const key = JSON.stringify([family, args, draft.common_name, draft.scientific_name, draft.notes]);
    const job = judging = resume<Judged, Job<Judged>>(judging, key, () => launch<Judged>(key, "growing three specimens", async (job, signal) => {
      const seeds = [0, 1, 2].map(n => (params.seed + n) % (SEED_MAX + 1));
      const three = await Promise.all(seeds.map(seed => build(wire(params, seed))));
      signal.throwIfAborted();
      const refused = three.find(g => "refused" in g);
      if (refused && "refused" in refused) throw Error("build-refused · " + refused.refused);
      const measured = (three as Measured[]).map(g => g.numbers);
      job.stage = PORTRAITS;
      const { pictures, florets } = await draw(host, bench, seeds.map(seed => ({ ...params, seed })), measured, signal);
      signal.throwIfAborted();
      job.stage = "asking the judge";
      const given = args as Pick<Case, "kind" | "description" | "sizes" | "photographs">;
      const said: Judged = await bench.ask("judge", { ...given, common: draft.common_name.trim() || "unnamed", scientific: draft.scientific_name.trim(),
        age: params.family.age, notes: draft.notes, display_phase: params.family.bloom.displayPhase, leaflets: params.family.canopy.leafletCount,
        florets, specimens: measured, pictures,
        values: Object.fromEntries(PATHS.map(path => [path, readRow(params.family, path)])) } satisfies Case);
      if (said.findings && !signal.aborted) faults.set(family, said.findings.filter(f => f.severity === "fatal" || f.severity === "major").map(f => f.text));
      return said;
    }));
    await soon(job.work);
    // Only a judgement is kept; without one the next call tries again.
    if (job.error || job.result?.answer === "not_judged") judging = null;
    if (job.error) throw job.error;
    return job.result ? { status: "done", ...job.result } : { status: "running", stage: job.stage, next: "Call check_tree again with the same input." };
  }

  async function fileGap(host: Host, bench: Bench, args: Record<string, unknown>) {
    const rows = Array.isArray(args.rows) ? args.rows as { path?: unknown }[] : [];
    const body = { gap: args, proof: proof(host, bench, rows.map(r => r?.path)) }, key = JSON.stringify(body);
    const job = filing = resume<object, Job<object>>(filing, key, () => launch(key, "asking about a gap", () => bench.ask("gap", body)));
    await soon(job.work);
    if (!job.done) return { status: "running", next: "Call file_engine_gap again with the same input." };
    filing = null;
    if (job.error) throw job.error;
    return job.result!;
  }

  return {
    /** A tree's measures, or the generator's words where it refuses. Asked for again, it is not grown again. */
    async grow(params: GrowerParams): Promise<Metrics | string> {
      const family = wire(params), got = await build(family);
      if (!("refused" in got)) return got.metrics;
      if (!got.failed) return got.refused;
      grown.delete(family);
      settled.delete(family);
      throw Error("not-grown · " + got.refused);
    },
    tryParameters, checkTree, fileGap,
    /** Notes where this very tree was published. */
    published(params: GrowerParams, url: string) { published.set(params, url); },
    /** Whether the page shows another tree than the one being fitted, and which tool is at it. */
    drawing: () => drawing && !drawing.done ? "try_parameters" : judging?.stage === PORTRAITS && !judging.done ? "check_tree" : null,
    /** Ends all work and forgets what was found: the session it was for is over. */
    stop() {
      life.abort(Error("The live session has ended"));
      life = new AbortController();
      grown.clear();
      settled.clear();
      drawn.clear();
      faults.clear();
      judging = drawing = filing = null;
      meter.rest();
    },
  };
}

const PORTRAITS = "drawing the pictures";
const clamp = (v: number, orbit: Orbit) => Math.min(orbit.furthest, Math.max(orbit.closest, v));

/** Shows each tree in turn, and view and camera afterwards as they were. */
function visit(host: Host, bench: Bench, trees: readonly GrowerParams[], look: (index: number) => Promise<void>) {
  const view = host.view(), orbit = host.camera();
  return bench.aside(trees, look, async alone => {
    if (host.view() !== view) host.setView(view);
    await host.settle();
    if (alone && orbit) host.look(orbit);
  });
}

async function take(host: Host, sheet: ReturnType<Bench["sheet"]>, signal: AbortSignal, orbit?: Orbit | null) {
  signal.throwIfAborted();
  if (!host.visible()) throw Error("studio-hidden");
  if (orbit) host.look(orbit);
  await host.settle();
  await host.tools.capture(sheet.add);
}

/** The tree as it is and at the ends of one row, all from where the camera stands. */
async function drawEnds(host: Host, bench: Bench, trees: readonly GrowerParams[], signal: AbortSignal): Promise<Image> {
  const sheet = bench.sheet(480), orbit = host.camera();
  await visit(host, bench, trees, () => take(host, sheet, signal, orbit));
  return sheet.picture(SCREENSHOT_MAX);
}

/** Four whole trees at one scale, and specimen 1 close: crown, shoots, one leaf, foot. */
async function draw(host: Host, bench: Bench, trees: readonly GrowerParams[], measured: readonly Specimen[], signal: AbortSignal): Promise<{ pictures: Case["pictures"]; florets: number }> {
  const whole = bench.sheet(), close = bench.sheet();
  const tall = measured.map(m => m.height_m ?? 1), wide = measured.map(m => m.crown_width_m ?? 0);
  const largest = Math.max(...tall.map((h, n) => Math.max(h, wide[n])));
  let florets = 0;
  /** The framed pose, moved back until the largest specimen would fit it. */
  const framed = (n: number): Orbit => {
    host.frame();
    const orbit = host.camera()!, scale = largest / Math.max(tall[n], wide[n]);
    return { ...orbit, target: [orbit.target[0], orbit.target[1] * scale, orbit.target[2]], elevation: 0.09, distance: clamp(orbit.distance * scale, orbit) };
  };
  await visit(host, bench, trees, async n => {
    if (host.view() !== "whole") {
      host.setView("whole");
      await host.settle();
    }
    const orbit = framed(n);
    await take(host, whole, signal, orbit);
    if (n > 0) return;
    florets = host.live().stats?.floretInstances ?? 0;
    await take(host, whole, signal, { ...orbit, yaw: orbit.yaw + Math.PI });
    const near = (target: [number, number, number], distance: number): Orbit => ({ ...orbit, target, distance: clamp(distance, orbit) });
    const [h, edge] = [tall[0], wide[0] * 0.4];
    await take(host, close, signal, near([0, h * 0.7, 0], Math.max(h, wide[0]) * 0.55));
    await take(host, close, signal, near([Math.sin(orbit.yaw) * edge, h * 0.6, Math.cos(orbit.yaw) * edge], 1.2));
    host.setView("leaf");
    await host.settle();
    host.frame();
    await take(host, close, signal);
    host.setView("whole");
    await host.settle();
    await take(host, close, signal, near([0, Math.min(0.5, h * 0.12), 0], Math.max(1.6, Math.min(9, h * 0.3))));
  });
  return { pictures: { whole: whole.picture(), close: close.picture() }, florets };
}

/** The bytes one sheet may have: two of them and their words fit ASK_MAX as base64. */
const SHEET_MAX = 640 * 1024;

/** Two by two pictures of the canvas in one. */
export function contactSheet(tile = 800): { add(canvas: HTMLCanvasElement): string; picture(most?: number): Image } {
  const sheet = document.createElement("canvas");
  const ctx = sheet.getContext("2d")!;
  let count = 0;
  return {
    add(canvas) {
      const height = Math.round(tile * canvas.height / canvas.width);
      if (!count) { sheet.width = tile * 2; sheet.height = height * 2; }
      ctx.drawImage(canvas, (count % 2) * tile, (count >> 1) * height, tile, height);
      count++;
      return "";
    },
    picture(most = SHEET_MAX) {
      for (const quality of [0.88, 0.75, 0.6, 0.4]) {
        const url = sheet.toDataURL("image/jpeg", quality), data = url.slice(url.indexOf(",") + 1);
        if (data.length * 3 / 4 <= most) return { mimeType: "image/jpeg", data };
      }
      throw Error("capture-too-large");
    },
  };
}
