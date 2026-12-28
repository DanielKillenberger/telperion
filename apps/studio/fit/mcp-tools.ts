/* The MCP tools as the Studio tab runs them. Each goes through what a person
 * would use: the Fit session's tools (validation, citation guard, timeline),
 * the stage's view and camera, the draft the Add to library form reads, and the
 * library's own checks. */

import type { SceneRow, Submitted, View } from "@telperion/render";
import type { Orbit } from "@telperion/render/orbit";
import { normalizeAge, SEED_MAX, type GrowerParams } from "@telperion/render/params";
import type { Image, LiveTool } from "../../../workers/mcp/src/protocol";
import { listPresets } from "../../../workers/mcp/src/catalogue";
import { LICENCE } from "../../../library/schema";
import { origin, remember, unchanged } from "../add-tree";
import { payload, type Fields } from "../publish";
import { sourceTree } from "../trees";
import { aim, pose } from "./camera";
import type { Bench } from "./check";
import { claiming, explore, EXPLORES, type Explores } from "./explore-tools";
import { floweringStatus } from "./flowering";
import { addResearch, checkCitations, draftFor, fields, missing, removeResearch, setMetadata, type Draft } from "./draft";
import type { Maker } from "./maker-tools";
import type { Reins } from "./reins";
import { searchParameters } from "./parameter-search";
import { applyPatch, changes, execute, FILTER_MAX, getParameters, groupCounts, type Patch, type Step, type Tools } from "./tools";

export interface Host {
  tools: Tools;
  /** Whether the AI or the person shapes the tree. */
  reins?: Reins;
  /** Makes the tree of a named species, and shows its looks: only while an AI is connected. */
  maker?: Maker;
  /** A restricted host can refuse tools or narrow their input before dispatch. */
  prepare?(tool: LiveTool, args: Record<string, unknown>): Record<string, unknown>;
  patchRows?: Parameters<typeof applyPatch>[3];
  live(): { steps: Step[]; head: number; stats: (Submitted & { buildMs?: number }) | null; paired: boolean };
  view(): View;
  setView(view: View): void;
  camera(): Orbit | null;
  look(orbit: Orbit): void;
  /** Frames the tree on the canvas now. */
  frame(): void;
  /** Requests framing on a preset switch. Studio keeps the orbit for basic edits. */
  reframe(reason?: "basics"): void;
  /** Resolves once the page has drawn what was just asked of it. */
  settle(): Promise<void>;
  scene(): SceneRow | null;
  /** Throws the renderer's words for a row it will not have. */
  setScene(patch: SceneRow): void;
  /** A preset or library tree, as the Library opens it. */
  open(id: string): Promise<GrowerParams>;
  /** Public Tree Library cards matching a query; throws when the library is offline. */
  community(query: string): Promise<object[]>;
  draft(): Draft;
  setDraft(draft: Draft): void;
  /** Whether publishing needs the person's human check (Turnstile). */
  human: boolean;
  /** Opens Studio's Add to library form, filled from the draft. */
  openPublish(): void;
  send(fields: Fields): Promise<{ id: string; url: string }>;
  /** Whether a publication, from the dialog or a tool, is being posted. */
  busy(): boolean;
  /** False while the tab is hidden, where the browser pauses drawing. */
  visible(): boolean;
  /** Whether the Two Trees hold the canvas, where the tree being fitted is neither drawn nor changed. */
  occupied(): boolean;
  /** The tree check, where the host offers it. */
  check?: Bench;
}

/** The tools that make the tree of a named species. */
const MAKES: readonly LiveTool[] = ["begin_tree", "start_tree", "look_at_tree", "tree_causes", "improve_tree", "finish_tree"];
/** The tools that add a timeline step. */
export const STEPS: readonly LiveTool[] = ["select_preset", "set_tree_basics", "apply_patch", "revert_to_step"];
/** The tools that only read. */
export const READS: readonly LiveTool[] = ["get_studio_state", "list_presets", "get_parameters", "search_parameters", "get_timeline", "capture_view", "get_publish_payload", "try_parameters", "check_tree"];
/** The tools that need the page drawing. */
const DRAWS: readonly LiveTool[] = [...STEPS, ...EXPLORES, "set_view", "capture_view", "check_tree"];

/** The tools about the names and the publication of the tree on the canvas. */
const NAMED: readonly LiveTool[] = ["claim_tree", "add_research", "remove_research", "set_tree_metadata", "get_publish_payload", "publish_to_library"];

const VIEWS: View[] = ["whole", "bare", "leaf"];
const PAGE = 60;
const round = (v: number) => Math.round(v * 100) / 100;

function citationsOf(host: Host) {
  const { steps, head } = host.live();
  return steps[head]?.rows ?? {};
}

export function metrics(host: Host) {
  const { stats } = host.live();
  if (!stats) return null;
  const { min, max } = stats.bounds;
  const floret_instances = stats.floretInstances ?? 0;
  return {
    height_m: round(max[1] - min[1]),
    bounds: { min: min.map(round), max: max.map(round) },
    foliage_instances: stats.foliageInstances,
    floret_instances,
    flowering: floweringStatus(host.tools.params(), floret_instances),
    ...(stats.buildMs !== undefined && { build_ms: Math.round(stats.buildMs) }),
  };
}

function readiness(host: Host) {
  const draft = host.draft();
  const gaps = missing(host.tools.params(), draft, citationsOf(host));
  const same = unchanged(host.tools.params());
  return { ready: !gaps.length && !same, missing_fields: gaps, ...(same && { unchanged: same }), human_check: host.human, ...(draft.published && { published: draft.published }) };
}

function timeline(steps: Step[]) {
  return steps.map(({ iter, parent, note, set = {}, rows }) => ({ step: iter, parent, note, changed: set, citations: rows }));
}

export function state(host: Host) {
  const { steps, head } = host.live();
  const params = host.tools.params();
  const tree = sourceTree(params);
  const edited = changes({ ...params, family: params.preset }, params, host.patchRows);
  const count = Object.keys(edited).length;
  const { published: _, notes, sources, citations, made: __, ...metadata } = host.draft();
  const base_name = params.library?.name ?? tree?.name ?? "Custom tree";
  const draft_name = metadata.common_name.trim() || null;
  return {
    tree: {
      name: base_name,
      draft_name,
      base_preset: tree?.id ?? null,
      base_name,
      preset: tree?.id ?? null,
      library: params.library ? { name: params.library.name, author: params.library.author, licence: params.library.licence } : null,
      changed_rows: count,
      edited: count > 40 ? `${count} rows; see get_timeline` : edited,
    },
    age: params.family.age, seed: params.seed, view: host.view(), camera: pose(host.camera()), scene: host.scene(),
    step: head, timeline: timeline(steps.slice(-8)).map(({ citations: _, changed, ...s }) =>
      ({ ...s, changed: Object.keys(changed).length > 12 ? `${Object.keys(changed).length} rows` : changed })),
    metadata, research: { notes, sources, citations, timeline_citations: citationsOf(host) },
    metrics: metrics(host), publish: readiness(host), visible: host.visible(),
  };
}

function basics(host: Host, { age, seed }: Record<string, unknown>) {
  if (age === undefined && seed === undefined) throw Error("empty-basics · Give age, seed or both");
  const current = host.tools.params();
  let next: GrowerParams = current;
  if (age !== undefined) {
    const years = typeof age === "number" ? normalizeAge(String(age)) : null;
    if (years === null) throw Error("bad-age · Age is a whole number of years from 1");
    next = { ...next, family: { ...next.family, age: years } };
  }
  if (seed !== undefined) {
    if (!Number.isInteger(seed) || (seed as number) < 0 || (seed as number) > SEED_MAX) throw Error("bad-seed · Seed is a whole number from 0 to " + SEED_MAX);
    next = { ...next, seed: seed as number };
  }
  return next;
}

async function patch(host: Host, args: Record<string, unknown>) {
  const { set, source, citations = {}, note } = args;
  if (source !== undefined && typeof source !== "string") throw Error("bad-argument · source");
  // Every citation, shared or per row, is held to the library's rules before anything moves.
  const given = checkCitations(citations);
  const shared = (source as string | undefined)?.trim();
  const paths = Object.keys(set && typeof set === "object" ? set : {});
  const cite = checkCitations(Object.fromEntries(paths.map(path => [path, given[path] ?? shared]).filter(([, text]) => text)));
  const { params, rows } = applyPatch(host.tools.params(), set as Patch, cite, host.patchRows);
  for (const path of Object.keys(given)) if (path in (set as Patch)) rows[path] = given[path];
  const line = typeof note === "string" && note.trim() ? note.trim().slice(0, 200) : "edit";
  await host.tools.apply(params, rows, "AI · " + line);
}

async function look(host: Host, { view, camera }: Record<string, unknown>) {
  if (view !== undefined && !VIEWS.includes(view as View)) throw Error("bad-view · View is whole, bare or leaf");
  if (camera !== undefined && !host.camera()) throw Error("no-build · Wait for the first tree to be drawn");
  if (!host.live().stats?.bounds && host.tools.wait) await host.tools.wait();
  const bounds = host.live().stats?.bounds;
  const before = { view: host.view(), orbit: host.camera() };
  if (camera !== undefined) {
    if (!before.orbit || !bounds) throw Error("no-build · Wait for the first tree to be drawn");
    // The request's shape now; its distance against the range of the view it lands in.
    aim({ ...before.orbit, closest: 0, furthest: Infinity }, camera, bounds);
  }
  if (view !== undefined && view !== before.view) {
    host.setView(view as View);
    await host.settle();
  }
  if (camera === undefined) return;
  if (typeof camera === "string") host.frame();
  try {
    host.look(aim(host.camera()!, camera, bounds!));
  } catch (error) {
    if (host.view() !== before.view) { host.setView(before.view); await host.settle(); }
    host.look(before.orbit!);
    throw error;
  }
}

const SCENE: Record<string, string | [string, string, string]> = {
  wind: "windStrength", sun_elevation: "sunElevation", sun_azimuth: "sunAzimuth",
  sun_color: ["sunRed", "sunGreen", "sunBlue"],
  sky_zenith: ["skyZenithRed", "skyZenithGreen", "skyZenithBlue"],
  sky_horizon: ["skyHorizonRed", "skyHorizonGreen", "skyHorizonBlue"],
  ground_color: ["groundRed", "groundGreen", "groundBlue"],
};

function scene(host: Host, args: Record<string, unknown>) {
  const row: SceneRow = {};
  for (const [key, value] of Object.entries(args)) {
    const target = SCENE[key];
    if (!target) throw Error("bad-scene · Unknown field " + key + "; use " + Object.keys(SCENE).join(", "));
    const values = typeof target === "string" ? [value] : value;
    const names = typeof target === "string" ? [target] : target;
    if (!Array.isArray(values) || values.length !== names.length || !values.every(v => typeof v === "number" && Number.isFinite(v)))
      throw Error("bad-scene · " + key + (typeof target === "string" ? " is a number" : " is [red, green, blue]"));
    names.forEach((name, i) => { row[name] = values[i] as number; });
  }
  if (!Object.keys(row).length) throw Error("empty-scene · Give at least one field");
  if (!host.scene()) throw Error("no-renderer · The renderer has not started");
  try { host.setScene(row); } catch (error) { throw Error("bad-scene · " + (error as Error).message); }
}

/** The entry this draft makes, as the Add to library form fills it. */
const entry = (host: Host, draft: Draft) => fields(draftFor(draft, host.tools.params()), citationsOf(host), origin(host.tools.params(), null));

/** What names a tree in this call. A licence is only read to refuse another than the library's. */
const NAMES = ["common_name", "scientific_name", "tags", "author", "licence"];

async function publish(host: Host, args: Record<string, unknown>) {
  const { notes, sources, confirm } = args;
  if (confirm !== undefined && typeof confirm !== "boolean") throw Error("bad-argument · confirm");
  // A publication outlives its call's deadline, and the dialog may be posting one.
  if (host.busy()) throw Error("pending · A publication is still being posted");
  let draft = host.draft();
  const names = Object.fromEntries(NAMES.filter(k => args[k] !== undefined).map(k => [k, args[k]]));
  if (Object.keys(names).length) draft = setMetadata(draft, names);
  if (notes !== undefined || sources !== undefined) draft = addResearch(draft, { notes, sources });
  host.setDraft(draft);
  const params = host.tools.params();
  const same = unchanged(params);
  if (same) throw Error("unchanged · " + same);
  const gaps = missing(params, draft, citationsOf(host));
  const filled = entry(host, draft);
  const { common_name, scientific_name, author, tags } = filled;
  const payload_summary = {
    common_name, scientific_name, author, licence: LICENCE, tags,
    age: params.family.age, seed: params.seed,
    sources: filled.sources.length, citations: Object.keys(filled.citations).length,
  };
  if (confirm !== true && gaps.length > 0) {
    return {
      status: "incomplete_draft",
      missing_fields: gaps,
      payload_summary,
      message: `Draft is missing required fields before publishing: ${gaps.join(", ")}. Ask the user for them when they are ready to publish (author is the name to show under the tree; a nickname is fine), then set them with set_tree_metadata or add_research.`,
    };
  }
  if (gaps.length) throw Error("not-ready · Missing " + gaps.join(", "));
  if (host.human) {
    host.openPublish();
    return { status: "awaiting_user_confirmation", missing_fields: gaps, prefilled: filled,
      message: "The tree is not in the library yet: the user has to finish it. Tell them: go to the Studio tab in your browser, where the form is open and filled in. Do the human check there and press Add to library. Afterwards get_studio_state shows the link under publish.published." };
  }
  if (confirm !== true) {
    host.openPublish();
    return { status: "ready_to_publish", missing_fields: gaps, payload_summary,
      message: "The filled form is open in Studio for review. Call again with confirm: true to publish." };
  }
  const { steps, head, stats } = host.live();
  if (params !== steps[head].params || !stats) throw Error("pending · Wait for the tree to finish growing");
  try {
    const sent = host.tools.params(), published = await host.send(filled);
    remember(filled);
    host.setDraft({ ...host.draft(), published });
    host.check?.checks.published(sent, published.url);
    return { status: "published", ...published };
  } catch (error) {
    const message = (error as Error).message;
    if (/offline|unavailable|fetch/i.test(message)) return { status: "offline", error: message };
    throw Error("publish-refused · " + message);
  }
}

function bench({ check }: Host): Bench {
  if (!check) throw Error("unavailable · This page has no tree check");
  return check;
}

interface Done { result: object; image?: boolean; picture?: Image }

/** One tool call: its result, and whether a screenshot goes with it, or the picture it made itself. */
export async function run(host: Host, tool: LiveTool, args: Record<string, unknown>): Promise<Done> {
  const work = (signal?: AbortSignal) => dispatch(host, tool, args, signal);
  return host.reins ? host.reins.run(tool, work) : work();
}

async function dispatch(host: Host, tool: LiveTool, args: Record<string, unknown>, signal?: AbortSignal): Promise<Done> {
  if (host.prepare) args = host.prepare(tool, args);
  const { tools } = host;
  if (host.live().paired) throw Error("paired · Studio is paired with the local CLI bridge; ask the user to disconnect it");
  if (host.occupied()) throw Error("two-trees");
  if (DRAWS.includes(tool) && !host.visible()) throw Error("studio-hidden");
  if (NAMED.includes(tool)) host.maker?.easel.whole();
  // While the tree check draws, the page shows another tree.
  const busy = host.check?.checks.drawing();
  if (busy && tool !== busy) throw Error("pending · The tree check is drawing its pictures");
  const step = () => ({ step: tools.head(), metrics: metrics(host) });
  if (MAKES.includes(tool)) {
    if (!host.maker) throw Error("unavailable · This page has no tree maker");
    return host.maker.make(host, tool, args, signal);
  }
  switch (tool) {
    case "get_studio_state": return { result: state(host) };
    case "list_presets": {
      const official = listPresets({ query: args.query });
      if (!args.include_community) return { result: official };
      try { return { result: { ...official, community: await host.community(String(args.query ?? "")) } }; }
      catch { return { result: { ...official, community: { status: "offline", error: "The Public Tree Library is not reachable from this Studio." } } }; }
    }
    case "get_parameters": {
      const { filter = "", offset = 0 } = args;
      if (typeof filter !== "string" || filter.length > FILTER_MAX) throw Error("bad-argument · filter");
      if (!Number.isInteger(offset) || (offset as number) < 0) throw Error("bad-argument · offset");
      const rows = getParameters(tools.params(), filter);
      const start = offset as number;
      return { result: { total: rows.length, offset: start, next_offset: start + PAGE < rows.length ? start + PAGE : null,
        ...(start === 0 && !filter.trim() && { groups: groupCounts(rows) }), rows: rows.slice(start, start + PAGE) } };
    }
    case "search_parameters": return { result: searchParameters(tools.params(), args) };
    case "get_timeline": {
      const { steps, head } = host.live();
      return { result: { head, steps: timeline(steps) } };
    }
    case "select_preset": {
      if (typeof args.id !== "string" || !/^[\w-]+$/.test(args.id)) throw Error("bad-id · Use an id from list_presets");
      const params = await host.open(args.id);
      host.reframe();
      await tools.apply(params, {}, "AI · start from " + (params.library?.name ?? sourceTree(params)?.name ?? args.id));
      const draft = host.draft();
      // The author is the person, remembered on the device, and goes with any tree.
      const has_metadata = Boolean(draft.common_name.trim() || draft.scientific_name.trim() || draft.tags.length || draft.summary.trim());
      const has_research = Boolean(draft.notes.trim() || draft.sources.length || Object.keys(draft.citations).length);
      return {
        result: {
          ...step(),
          tree: state(host).tree,
          age: params.family.age,
          seed: params.seed,
          carried_over_draft: { has_metadata, has_research, sources_count: draft.sources.length },
        },
        image: true,
      };
    }
    case "set_tree_basics": {
      const next = basics(host, args);
      const before = tools.params();
      if (next.family.age !== before.family.age || next.seed !== before.seed) host.reframe("basics");
      const said = ["age", "seed"].filter(k => args[k] !== undefined).map(k => `${k} ${args[k]}`).join(", ");
      await tools.apply(next, {}, "AI · " + said);
      return { result: { ...step(), age: next.family.age, seed: next.seed }, image: true };
    }
    case "find_new_tree": case "more_like_this": case "go_further_out": {
      const found = await explore(tool satisfies Explores, bench(host).checks.grow, tools.params(), args);
      if (!("params" in found)) return { result: found.say };
      host.reframe();
      await tools.apply(found.params, {}, "AI · " + found.note);
      return { result: { ...step(), ...found.say, tree: state(host).tree }, image: true };
    }
    case "claim_tree":
      host.setDraft(claiming(host.draft(), tools.params(), args));
      return { result: await publish(host, { confirm: args.confirm }) };
    case "apply_patch": await patch(host, args); return { result: step(), image: true };
    case "revert_to_step":
      await execute({ tool: "revert_to_step", step: args.step as number }, tools, tools.head());
      return { result: step(), image: true };
    case "add_research": host.setDraft(addResearch(host.draft(), args)); return { result: { research: state(host).research } };
    case "remove_research": host.setDraft(removeResearch(host.draft(), args)); return { result: { research: state(host).research } };
    case "set_tree_metadata": host.setDraft(setMetadata(host.draft(), args)); return { result: { metadata: state(host).metadata, publish: readiness(host) } };
    case "set_view": await look(host, args); return { result: { view: host.view(), camera: pose(host.camera()) }, image: true };
    case "set_scene": scene(host, args); return { result: { scene: host.scene() } };
    case "capture_view": await look(host, args);
      return { result: { view: host.view(), camera: pose(host.camera()), step: tools.head(), metrics: metrics(host) }, image: true };
    case "get_publish_payload": {
      const draft = host.draft();
      const preview = payload(tools.params(), entry(host, draft), { buildMs: host.live().stats?.buildMs ?? 0 }, false);
      return { result: { ...readiness(host), payload: preview, note: "The portrait and buildMs are made when the tree is published." } };
    }
    case "publish_to_library": return { result: await publish(host, args) };
    case "try_parameters": return bench(host).checks.tryParameters(host, bench(host), args);
    case "check_tree": return { result: await bench(host).checks.checkTree(host, bench(host), args) };
    case "file_engine_gap": return { result: await bench(host).checks.fileGap(host, bench(host), args) };
    default: throw Error("unknown-tool");
  }
}
