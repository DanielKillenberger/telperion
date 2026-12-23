import { presetById } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { AGE_RANGE, DEFAULT_SPECIES, DESIGN_ROWS, speciesId, type Design } from "../../library/gift-rows";
import { validateFamily } from "../../library/schema";
import { EMPTY } from "../studio/fit/draft";
import { encode, connect, mcpUrl, startSession } from "../studio/fit/mcp-client";
import { STEPS, type Host } from "../studio/fit/mcp-tools";
import { branch, changes, type Step } from "../studio/fit/tools";
import { sourceTree } from "../studio/trees";
import type { GiftState } from "./gift-api";
import type { Stage } from "./gift-stage";

const allowed = new Set([...STEPS, "get_studio_state", "list_presets", "get_parameters",
  "search_parameters", "get_timeline", "set_view", "set_scene", "capture_view"]);
const patchRows = DESIGN_ROWS.map(row => row.parameter);
const clamp = (age: number) => Math.min(AGE_RANGE[1], Math.max(AGE_RANGE[0], age));
function refused(): never { throw Error("Unavailable for gift trees"); }

function preset(id: string, seed: number) {
  const species = speciesId(id);
  if (!species) throw Error("Choose an official species");
  const params = presetToParams(presetById(species));
  params.family.age = clamp(params.family.age);
  params.seed = seed;
  return params;
}

// Always rebuild a live edit from the named preset. A same-species reset
// or a revert must also remove edits stored during a previous turn.
function design(params: GrowerParams): Design {
  const species = sourceTree(params)?.id;
  if (!species) throw Error("Unknown preset");
  const rows = Object.entries(changes({ ...params, family: params.preset }, params, patchRows))
    .filter(([path]) => path !== "/age" && path !== "/skeleton/seed")
    .map(([path, value]) => ({ path, value }));
  return { species, seed: params.seed, age: params.family.age, fromPreset: true, rows };
}

export function giftHost(stage: Stage, gift: GiftState) {
  const initial = preset(gift.species ?? DEFAULT_SPECIES, gift.seed);
  if (gift.family) initial.family = gift.family;
  const steps: Step[] = [branch([], 0, initial, gift.family ? "Gift draft" : "Empty meadow. Select a preset.")];
  let head = 0, active = false, edited = false;
  const params = () => steps[head].params;
  function show(next: GrowerParams) {
    if (!active) refused();
    const family = toFamily(next);
    validateFamily(family);
    stage.show(family);
    edited = true;
  }
  const host: Host = {
    patchRows,
    prepare(tool, args) {
      if (!active || !allowed.has(tool)) refused();
      if (tool === "apply_patch" && Object.keys(args.set ?? {}).some(p => p.startsWith("/traits/wood/"))) refused();
      if (tool === "set_tree_basics" && typeof args.age === "number") return { ...args, age: clamp(args.age) };
      return args;
    },
    tools: {
      head: () => head, params,
      async apply(next, rows, note = "Gift edit") {
        show(next);
        steps.push(branch(steps, head, next, note, rows, patchRows));
        head = steps.length - 1;
      },
      async revert(step) {
        if (!steps[step]) throw Error("no-iteration");
        show(steps[step].params);
        head = step;
      },
      async capture(format = encode) { return stage.capture(format); },
    },
    live: () => ({ steps, head, stats: stage.stats, paired: false }),
    view: () => stage.view, setView: view => stage.setView(view),
    camera: () => stage.orbit, look: orbit => stage.look(orbit),
    frame: () => stage.frameTree(), reframe() {}, async settle() {},
    scene: () => JSON.parse(stage.renderer.scene()),
    setScene: patch => stage.renderer.setScene(JSON.stringify({ ...host.scene(), ...patch })),
    open: async id => preset(id, params().seed), community: async () => [],
    draft: () => EMPTY, setDraft: refused, openPublish: refused, send: refused,
    link: () => "", human: false, busy: () => false, occupied: () => false, visible: () => !document.hidden,
  };
  return {
    host,
    active: () => active,
    begin() {
      stage.uncarve();
      active = true;
      edited = false;
    },
    finish() {
      if (!active) return null;
      active = false;
      stage.designView();
      return edited ? design(params()) : null;
    },
  };
}

const progress: Record<string, string> = {
  select_preset: "Choosing a species…", set_tree_basics: "Growing your tree…",
  apply_patch: "Shaping your tree…", capture_view: "Checking the view…",
  revert_to_step: "Restoring an earlier shape…",
};

export function giftRelay(stage: Stage, gift: GiftState, busy: (message: string) => void) {
  const adapter = giftHost(stage, gift);
  const url = mcpUrl(import.meta.env.VITE_TELPERION_MCP_URL, location.origin, location.hostname);
  const controller = new AbortController();
  type Session = { sessionCode: string; expiresAt: number; close(): void };
  let session: Session | undefined;
  async function ready() {
    if (session && session.expiresAt > Date.now()) return session;
    session?.close();
    session = undefined;
    const created = await startSession(url, controller.signal);
    controller.signal.throwIfAborted();
    return new Promise<Session>((resolve, reject) => {
      const timer = setTimeout(() => { socket.close(); reject(Error("Relay unavailable")); }, 15_000);
      const socket = connect(created, adapter.host, status => {
        if (status.kind === "waiting" && !session) {
          clearTimeout(timer);
          session = { ...socket, sessionCode: created.sessionCode, expiresAt: created.expiresAt };
          resolve(session);
        } else if (status.kind === "offline") {
          clearTimeout(timer);
          session = undefined;
          reject(Error("Relay disconnected"));
        } else if (status.kind === "working" && adapter.active()) busy(progress[status.tool] ?? "Inspecting your tree…");
      });
      controller.signal.addEventListener("abort", () => {
        clearTimeout(timer);
        socket.close();
        reject(Error("Closed"));
      }, { once: true });
    });
  }
  return {
    async begin() {
      const { sessionCode } = await ready();
      controller.signal.throwIfAborted();
      adapter.begin();
      return { url, sessionCode };
    },
    finish: adapter.finish,
    close() {
      controller.abort();
      adapter.finish();
    },
  };
}
