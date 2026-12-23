/* What the tab does for the tree check: grows a tree's neighbours off the
 * page, measures them, and draws three specimens for the judge. The work
 * runs longer than one MCP call may, so each part is started once, kept, and
 * read by calling again. */

import { wire as wired } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import { SEED_MAX, type GrowerParams } from "@telperion/render/params";
import { readRow, writeRow } from "@telperion/render/rows";
import { row } from "../../../workers/mcp/src/catalogue";
import { ROWS_MAX, type Proof } from "../../../workers/mcp/src/gap";
import type { Case } from "../../../workers/mcp/src/judge";
import type { Image } from "../../../workers/mcp/src/protocol";
import { points, type Specimen, type Tried } from "../../../workers/mcp/src/rules";
import type { Orbit } from "@telperion/render/orbit";
import type { Host } from "./mcp-tools";
import { changes } from "./tools";

/** What a host needs beside the tools for the tree check; one without it, as the gift page, does not offer it. */
export interface Bench {
  checks: ReturnType<typeof createChecks>;
  /** The preset the tree started from. */
  base(): string | null;
  /** The path and query that open this very tree, or nothing where the page is private. */
  page(): string | null;
  /** Shows each tree in turn for `look`, then the tree being fitted again. */
  aside(trees: readonly GrowerParams[], look: (index: number) => Promise<void>): Promise<void>;
  /** An empty sheet for two by two pictures of the canvas. */
  sheet(): ReturnType<typeof contactSheet>;
  /** Asks the server for what only it may do: judge a tree, or file a gap. */
  ask(what: "judge" | "gap", body: object): Promise<object>;
}

/** Builds a family without drawing it and measures it. `rest` lets the builder's memory go. */
export interface Meter { measure(wire: string): Promise<Record<string, unknown>>; rest(): void }

type Measured = { shape: string; numbers: Specimen };
type Grown = Measured | { refused: string };
/** How long a call waits before it says "running". */
const PATIENCE_MS = 18_000;
const KEYS = { height_m: "height_m", crown_width_m: "crown_width_m", crown_base_m: "crown_base_m", dbh_m: "dbh_m", leaf_area_m2: "leaf_area_m2",
  leaves: "retained_instances" } as const;

function read(metrics: Record<string, unknown>): Measured {
  const at = (key: string, part = "value") => {
    const v = (metrics[key] as Record<string, unknown> | undefined)?.[part];
    return typeof v === "number" ? v : null;
  };
  const numbers = Object.fromEntries(Object.entries(KEYS).map(([name, key]) => [name, at(key)]));
  return { shape: String(metrics.geometry), numbers: { ...numbers, stems: at("dbh_m", "stems"), leaf_length_m: at("foliage_length_m", "median") } as Specimen };
}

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
  let judged: { key: string; stage: string; result?: object; error?: Error; work: Promise<void> } | null = null;

  /** One build of a family, made once however often it is asked for. */
  function build(family: string): Promise<Grown> {
    const known = grown.get(family);
    if (known) return known;
    waiting++;
    const work = queue.then(async (): Promise<Grown> => {
      try { return read(await meter.measure(family)); }
      catch (error) { return { refused: (error as Error).message.slice(0, 200) }; }
      finally { if (--waiting === 0) meter.rest(); }
    });
    queue = work;
    grown.set(family, work);
    void work.then(result => settled.set(family, result));
    return work;
  }
  const soon = (work: Promise<unknown>) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    return Promise.race([work, new Promise(resolve => { timer = setTimeout(resolve, patience); })]).finally(() => clearTimeout(timer));
  };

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

  async function tryParameters(host: Host, paths: unknown) {
    if (!Array.isArray(paths) || !paths.length || paths.length > ROWS_MAX || !paths.every(p => typeof p === "string")) throw Error(`bad-argument · paths is 1 to ${ROWS_MAX} row paths`);
    const params = host.tools.params();
    for (const path of paths) if (!row(path)) throw Error("unknown-row · " + path);
    const work = [build(wire(params)), ...paths.flatMap(path => values(params, path).map(([, family]) => build(family)))];
    await soon(Promise.all(work));
    const families = [wire(params), ...paths.flatMap(path => values(params, path).map(([, family]) => family))];
    const done = families.filter(f => settled.has(f)).length;
    if (done < families.length) return { status: "running", done, of: families.length, next: "Call try_parameters again with the same paths." };
    const start = settled.get(wire(params))!;
    if ("refused" in start) throw Error("build-refused · " + start.refused);
    return { status: "done", start: start.numbers, rows: paths.map(path => {
      const known = row(path)!, { found, moved } = tries(params, path);
      return { path, now: readRow(params.family, path), bounds: known.bounds, ...(known.dormant && { asleep_when: known.dormant }), moved,
        ...(!found.length && { note: "It has no upper bound, so its ends cannot be tried." }),
        ...(known.drawn && moved === "nothing" && { note: "The drawing reads it: look at both ends with apply_patch and capture_view." }),
        tries: found.map(({ value, got }) => "refused" in got ? { value, refused: got.refused }
          : { value, same_as_start: got.shape === start.shape, height_m: got.numbers.height_m, crown_width_m: got.numbers.crown_width_m, leaves: got.numbers.leaves }) };
    }) };
  }

  /** The tries that belong to the tree as it stands; a changed tree has none. */
  function proof(host: Host, bench: Bench, paths: readonly unknown[]): Proof {
    const params = host.tools.params(), draft = host.draft(), start = settled.get(wire(params));
    const known = start && "shape" in start ? start : null;
    const list = paths.filter((p): p is string => typeof p === "string" && !!row(p)).slice(0, ROWS_MAX);
    return {
      subject: {
        name: draft.common_name.trim() || params.library?.name || "Unnamed tree", scientific: draft.scientific_name.trim(),
        base: params.library?.name ?? bench.base(), age: params.family.age, seed: params.seed,
        published: draft.published?.url ?? null, page: bench.page(), changed: changes({ ...params, family: params.preset }, params),
        sources: draft.sources, height_m: known?.numbers.height_m ? Math.round(known.numbers.height_m * 10) / 10 : null, shape: known?.shape ?? null,
      },
      tries: Object.fromEntries(list.map(path => {
        const { found, moved } = tries(params, path);
        return [path, { tried: found.map(({ value, got }): Tried => [value, "shape" in got ? got.shape : null]), moved }];
      })),
    };
  }

  async function checkTree(host: Host, bench: Bench, args: Record<string, unknown>) {
    const params = host.tools.params(), draft = host.draft();
    const key = JSON.stringify([wire(params), args, draft.common_name, draft.scientific_name, draft.notes]);
    if (judged?.key !== key) {
      if (judged && !judged.result && !judged.error) throw Error("pending · Another check is still running");
      const job = judged = { key, stage: "growing three specimens", work: Promise.resolve() } as NonNullable<typeof judged>;
      job.work = (async () => {
        const seeds = [0, 1, 2].map(n => (params.seed + n) % (SEED_MAX + 1));
        const three = await Promise.all(seeds.map(seed => build(wire(params, seed))));
        const refused = three.find(g => "refused" in g);
        if (refused && "refused" in refused) throw Error("build-refused · " + refused.refused);
        const measured = (three as Measured[]).map(g => g.numbers);
        job.stage = "drawing the pictures";
        const { pictures, florets } = await draw(host, bench, seeds.map(seed => ({ ...params, seed })), measured);
        job.stage = "asking the judge";
        const { form } = params.family.traits;
        const given = args as Pick<Case, "kind" | "description" | "sizes" | "photographs">;
        job.result = await bench.ask("judge", { ...given, common: draft.common_name.trim() || "unnamed", scientific: draft.scientific_name.trim(),
          age: params.family.age, notes: draft.notes, display_phase: params.family.bloom.displayPhase, leaflets: params.family.canopy.leafletCount,
          florets, basal_shoots: Math.max(form.basalBudRelease, form.basitony), specimens: measured, pictures } satisfies Case);
      })().catch(error => { job.error = error as Error; });
    }
    const job = judged!;
    await soon(job.work);
    if (job.error) { judged = null; throw job.error; }
    // Only a judgement is kept; without one the next call tries again.
    if (job.result && (job.result as { answer?: string }).answer === "not_judged") judged = null;
    return job.result ? { status: "done", ...job.result } : { status: "running", stage: job.stage, next: "Call check_tree again with the same input." };
  }

  return {
    tryParameters, proof, checkTree,
    /** Whether the page shows a specimen for the judge and not the tree being fitted. */
    drawing: () => judged?.stage === "drawing the pictures" && !judged.error,
  };
}

const clamp = (v: number, orbit: Orbit) => Math.min(orbit.furthest, Math.max(orbit.closest, v));

/** Four whole trees at one scale, and specimen 1 close: crown, shoots, one leaf, foot. */
async function draw(host: Host, bench: Bench, trees: readonly GrowerParams[], measured: readonly Specimen[]): Promise<{ pictures: Case["pictures"]; florets: number }> {
  const before = { view: host.view(), orbit: host.camera() };
  const whole = bench.sheet(), close = bench.sheet();
  const tall = measured.map(m => m.height_m ?? 1), wide = measured.map(m => m.crown_width_m ?? 0);
  const largest = Math.max(...tall.map((h, n) => Math.max(h, wide[n])));
  let florets = 0;
  const take = async (sheet: ReturnType<Bench["sheet"]>, orbit?: Orbit) => {
    if (!host.visible()) throw Error("studio-hidden");
    if (orbit) host.look(orbit);
    await host.settle();
    await host.tools.capture(sheet.add);
  };
  /** The framed pose, moved back until the largest specimen would fit it. */
  const framed = (n: number): Orbit => {
    host.frame();
    const orbit = host.camera()!, scale = largest / Math.max(tall[n], wide[n]);
    return { ...orbit, target: [orbit.target[0], orbit.target[1] * scale, orbit.target[2]], elevation: 0.09, distance: clamp(orbit.distance * scale, orbit) };
  };
  if (before.view !== "whole") host.setView("whole");
  try {
    await bench.aside(trees, async n => {
      const orbit = framed(n);
      await take(whole, orbit);
      if (n > 0) return;
      florets = host.live().stats?.floretInstances ?? 0;
      await take(whole, { ...orbit, yaw: orbit.yaw + Math.PI });
      const near = (target: [number, number, number], distance: number): Orbit => ({ ...orbit, target, distance: clamp(distance, orbit) });
      const [h, edge] = [tall[0], wide[0] * 0.4];
      await take(close, near([0, h * 0.7, 0], Math.max(h, wide[0]) * 0.55));
      await take(close, near([Math.sin(orbit.yaw) * edge, h * 0.6, Math.cos(orbit.yaw) * edge], 1.2));
      host.setView("leaf");
      await host.settle();
      host.frame();
      await take(close);
      host.setView("whole");
      await host.settle();
      await take(close, near([0, Math.min(0.5, h * 0.12), 0], Math.max(1.6, Math.min(9, h * 0.3))));
    });
  } finally {
    host.setView(before.view);
    await host.settle();
    if (before.orbit) host.look(before.orbit);
  }
  return { pictures: { whole: whole.picture(), close: close.picture() }, florets };
}

/** The bytes one sheet may have: two of them and their words fit ASK_MAX as base64. */
const SHEET_MAX = 640 * 1024;
const TILE = 800;

/** Two by two pictures of the canvas in one. */
export function contactSheet(): { add(canvas: HTMLCanvasElement): string; picture(): Image } {
  const sheet = document.createElement("canvas");
  const ctx = sheet.getContext("2d")!;
  let count = 0;
  return {
    add(canvas) {
      const height = Math.round(TILE * canvas.height / canvas.width);
      if (!count) { sheet.width = TILE * 2; sheet.height = height * 2; }
      ctx.drawImage(canvas, (count % 2) * TILE, (count >> 1) * height, TILE, height);
      count++;
      return "";
    },
    picture() {
      for (const quality of [0.88, 0.75, 0.6, 0.4]) {
        const url = sheet.toDataURL("image/jpeg", quality), data = url.slice(url.indexOf(",") + 1);
        if (data.length * 3 / 4 <= SHEET_MAX) return { mimeType: "image/jpeg", data };
      }
      throw Error("capture-too-large");
    },
  };
}
