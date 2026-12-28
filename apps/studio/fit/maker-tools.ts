/* The tree maker for an AI client: a named species from a known tree, in a few
 * looks. The making runs in workers of its own (`../maker`), so it goes on
 * while the page is hidden; the Studio's tree follows when it is seen. */

import type { GrowerParams } from "@telperion/render/params";
import type { Image, LiveTool } from "../../../workers/mcp/src/protocol";
import guide from "../maker/begin.md?raw";
import { unable, type TreeMaker } from "../maker/maker";
import type { Fact } from "../maker/state";
import type { Step } from "../maker/wire";
import { addResearch, EMPTY, setMetadata, type Draft } from "./draft";
import type { Host } from "./mcp-tools";
import type { Tools } from "./tools";

export const MAKES: readonly LiveTool[] = ["begin_tree", "start_tree", "look_at_tree", "tree_causes", "improve_tree", "finish_tree"];
const STEP: Partial<Record<LiveTool, Step>> = { start_tree: "start", look_at_tree: "look", tree_causes: "causes", improve_tree: "improve", finish_tree: "finish" };
/** How long a look waits for an edit that still grows, in milliseconds. */
const SOON = 500;

export interface Shown { params: GrowerParams; note: string }

/** Puts every look on the canvas and the timeline, one after another, as soon
 *  as the page is seen. */
export class Easel {
  private waiting: Shown[] = [];
  private showing = false;
  constructor(private readonly tools: () => Tools, private readonly visible: () => boolean) {}

  show(shown: Shown) {
    this.waiting.push(shown);
    void this.turn();
  }

  /** Forgets the looks not shown yet. */
  clear() { this.waiting = []; }

  /** Shows what waits, where the page can draw. */
  async turn(): Promise<void> {
    if (this.showing || !this.waiting.length || !this.visible()) return;
    this.showing = true;
    const waiting = this.waiting, next = waiting.shift()!;
    try { await this.tools().apply(next.params, {}, next.note); }
    catch (error) {
      if (String(error).includes("pending") && waiting === this.waiting) {
        waiting.unshift(next);
        await new Promise(resolve => setTimeout(resolve, SOON));
      } else console.warn("The Studio could not show a look:", error);
    }
    finally { this.showing = false; }
    return this.turn();
  }
}

/** The draft under the new tree's names. What was noted for another tree goes. */
export function named(draft: Draft, args: Record<string, unknown>): Draft {
  const was = draft.common_name.trim().toLowerCase();
  const same = !was || was === String(args.species ?? "").trim().toLowerCase();
  const { published: _, ...kept } = same ? draft : { ...EMPTY, author: draft.author };
  return setMetadata(kept, { common_name: args.species, scientific_name: args.scientific_name });
}

const said = (facts: Fact[]) => facts.map(({ name, low, high, source }) =>
  `${name.replace(/_m$/, "").replaceAll("_", " ")} ${[low, high].filter(v => v !== undefined).join(" to ")} m: ${source}`).join("\n");

const SEASON = { leaf: "The Studio shows it in summer leaf.", flower: "The Studio shows it in flower." };

export async function make(host: Host & { maker: { tree: TreeMaker; easel: Easel } }, tool: LiveTool, args: Record<string, unknown>): Promise<{ result: object; picture?: Image }> {
  const { tree: maker, easel } = host.maker;
  const { session_code: _, ...given } = args;
  const step = STEP[tool];
  if (!step || step === "start") {
    const why = await unable();
    if (why) throw Error(why);
  }
  if (!step) return { result: { how: guide, starts: await maker.starts() } };
  const draft = step === "start" ? named(host.draft(), args) : null;
  const work = maker.step(step, given);
  if (draft) host.setDraft(draft);
  const answer = await work;
  if ("status" in answer) return { result: { ...answer, next: "call look_at_tree" } };
  const { picture, tree, text, look, belief } = answer, state = maker.state;
  if (!tree || !state) return { result: { text } };
  const shown = state.finish ?? state.looks.at(-1)!;
  const { said: why, season } = state.looks.at(-1)!;
  if (look === 1 && !belief && state.facts.length) host.setDraft(addResearch(host.draft(), { notes: said(state.facts) }));
  const note = belief ? `AI · ${state.species}, finished: ${belief}` : look === 1 ? `AI · ${state.species}, look 1` : `AI · look ${look}: ${why}`;
  easel.show({ params: shown.tree, note: note.slice(0, 200) });
  return { result: { look, text: `${text}${SEASON[season]}` }, ...(picture && { picture }) };
}
