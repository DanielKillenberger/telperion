/* An in-memory Studio for the MCP tests: the Fit timeline as session.ts
 * keeps it, a stage with a camera and a scene row, the draft and a library. */

import { PRESETS } from "telperion";
import type { SceneRow, View } from "@telperion/render";
import { presetToParams } from "@telperion/render/family";
import type { Orbit } from "@telperion/render/orbit";
import { OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import type { Fields } from "../publish";
import { createChecks, type Meter } from "./check";
import { EMPTY, type Draft } from "./draft";
import type { Host } from "./mcp-tools";
import { branch, type Step } from "./tools";

const FRAMED: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1.25, furthest: 160 };
/** The leaf view frames one leaf, with its own distance range, as the stage does. */
const LEAF: Orbit = { target: [0, 0, 0], yaw: 0.4, elevation: 0.3, distance: 0.3, closest: 0.05, furthest: 2 };
const SCENE_MAX: SceneRow = { sunElevation: 90, sunAzimuth: 360, windStrength: 1, sunRed: 10, sunGreen: 10, sunBlue: 10,
  skyZenithRed: 10, skyZenithGreen: 10, skyZenithBlue: 10, skyHorizonRed: 10, skyHorizonGreen: 10, skyHorizonBlue: 10,
  groundRed: 1, groundGreen: 1, groundBlue: 1 };

/** The longest a timer can wait, 24 days. */
const TIMER_MAX = 2 ** 31 - 1;

export interface Options {
  image?: string;
  capture?: () => Promise<string>;
  /** Milliseconds an edit takes to grow. */
  delay?: number;
  visible?: boolean;
  paired?: boolean;
  occupied?: boolean;
  human?: boolean;
  offline?: boolean;
  floretInstances?: number | ((params: GrowerParams) => number);
  /** Builds a family for the tree check: its measures as `species_metrics` words them. */
  measure?: Meter["measure"];
  /** The server behind `ask`. */
  ask?: (what: "judge" | "gap", body: object) => Promise<object>;
  /** Milliseconds a check waits before it says "running". Without it none runs out: a busy desk is no answer. */
  patience?: number;
}

/** What a tree of `height` measures; `shape` stands for the digest of its geometry. */
export const measures = (shape: string, height = 12) => ({ geometry: shape, height_m: { value: height }, crown_width_m: { value: 8 },
  crown_base_m: { value: 2 }, dbh_m: { value: 0.3, stems: 1 }, leaf_area_m2: { value: 100 + height }, retained_instances: { value: 1200 },
  foliage_length_m: { median: 0.07 } });

export function fakeStudio({ image = "data:image/webp;base64," + "A".repeat(4000), capture, delay = 0,
  visible = true, paired = false, occupied = false, human = false, offline = false, floretInstances,
  measure = async wire => measures(wire), ask = async () => ({ answer: "good" }), patience = TIMER_MAX }: Options = {}) {
  let head = 0;
  let view: View = "whole";
  let orbit: Orbit | null = FRAMED;
  let draft: Draft = EMPTY;
  const scene: SceneRow = { sunElevation: 30, sunAzimuth: 135, windStrength: 0, sunRed: 3, sunGreen: 2.8, sunBlue: 2.4 };
  const steps: Step[] = [branch([], 0, OPENING_PARAMS, "Starting tree")];
  const log = { image, reframes: 0, frames: 0, published: 0, busy: false, order: [] as string[], sent: [] as Fields[], shown: [] as number[], asked: [] as { what: string; body: object }[] };
  const host: Host = {
    tools: {
      head: () => head,
      params: () => steps[head].params,
      async apply(params: GrowerParams, rows, note = "Fit", signal) {
        log.order.push("apply " + note);
        if (delay) await new Promise(resolve => setTimeout(resolve, delay));
        signal?.throwIfAborted();
        steps.push(branch(steps, head, params, note, rows));
        head = steps.length - 1;
      },
      async revert(step) { if (!steps[step]) throw Error("no-iteration"); head = step; },
      capture: capture ?? (async () => log.image),
    },
    live: () => {
      const current = steps[head].params;
      const computedFlorets = typeof floretInstances === "function"
        ? floretInstances(current)
        : floretInstances ?? (current.family.supernatural.enabled
          && Object.values(current.family.supernatural.flowering ?? {}).some(v => typeof v === "number" && v > 0) ? 420 : 0);
      return {
        steps,
        head,
        stats: { foliageInstances: 1200, floretInstances: computedFlorets, bounds: { min: [-3, 0, -3], max: [3, 12.5, 3] }, height: 12.5, buildMs: 40 },
        paired,
      };
    },
    view: () => view,
    setView: next => { view = next; orbit = next === "leaf" ? LEAF : FRAMED; },
    camera: () => orbit,
    look: next => { orbit = next; },
    frame: () => { orbit = view === "leaf" ? LEAF : FRAMED; log.frames++; },
    reframe: () => { log.reframes++; log.order.push("reframe"); },
    settle: async () => {},
    scene: () => scene,
    setScene: patch => {
      for (const [key, value] of Object.entries(patch)) if (!(value >= 0 && value <= SCENE_MAX[key])) throw Error(`${key} is out of range`);
      Object.assign(scene, patch);
    },
    open: async id => {
      const preset = PRESETS.find(p => p.id === id);
      if (!preset) throw Error("This library tree is unavailable.");
      return presetToParams(preset);
    },
    community: async query => {
      if (offline) throw Error("offline");
      return [{ id: "hedge-oak-1", name: "Hedge oak", author: "ada", tier: "community", query }];
    },
    draft: () => draft,
    setDraft: next => { draft = next; },
    human,
    openPublish: () => { log.published++; },
    send: async fields => {
      log.sent.push(fields);
      if (offline) throw Error("Publishing is offline.");
      return { id: "tree-1", url: "https://telperion.test/?tree=tree-1" };
    },
    busy: () => log.busy,
    visible: () => visible,
    occupied: () => occupied,
    check: {
      checks: createChecks({ measure, rest: () => {} }, patience),
      base: () => "european-beech",
      page: () => "/tree/european-beech?age=40",
      async aside(trees, look, restore) {
        try { for (const [index, tree] of trees.entries()) { log.shown.push(tree.seed); await look(index); } }
        finally { await restore(true); }
      },
      sheet: () => ({ add: () => "", picture: () => ({ mimeType: "image/jpeg", data: "AAAA" }) }),
      ask: async (what, body) => { log.asked.push({ what, body }); return ask(what, body); },
    },
  };
  return { host, steps, log, scene };
}
