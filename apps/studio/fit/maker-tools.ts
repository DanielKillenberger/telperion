/* The tree maker for an AI client: a named species from a known tree, in a few
 * looks. The making runs in workers of its own (`../maker`), so it goes on
 * while the page is hidden; the Studio's tree follows when it is seen. */

import type { GrowerParams } from "@telperion/render/params";
import type { Image, LiveTool } from "../../../workers/mcp/src/protocol";
import guide from "../maker/begin.md?raw";
import type { Step } from "../maker/wire";
import type { TreeMaker } from "../maker/maker";
import type { Tools } from "./tools";

export const MAKES: readonly LiveTool[] = ["begin_tree", "start_tree", "look_at_tree", "tree_causes", "improve_tree", "finish_tree"];
const STEP: Partial<Record<LiveTool, Step>> = { start_tree: "start", look_at_tree: "look", tree_causes: "causes", improve_tree: "improve", finish_tree: "finish" };

export interface Shown { params: GrowerParams; note: string }

/** Puts trees on the canvas one after another as soon as the page is seen. */
export class Easel {
  private next: Shown | null = null;
  private showing = false;
  constructor(private readonly tools: () => Tools, private readonly visible: () => boolean) {}

  show(shown: Shown) {
    this.next = shown;
    void this.turn();
  }

  /** Shows what waits, where the page can draw. */
  async turn() {
    if (this.showing || !this.next || !this.visible()) return;
    this.showing = true;
    const { params, note } = this.next;
    this.next = null;
    try { await this.tools().apply(params, {}, note); }
    catch (error) { console.warn("The Studio could not show a look:", error); }
    finally {
      this.showing = false;
      void this.turn();
    }
  }
}

export async function make(maker: TreeMaker, easel: Easel, tool: LiveTool, args: Record<string, unknown>): Promise<{ result: object; picture?: Image }> {
  const { session_code: _, ...given } = args;
  const step = STEP[tool];
  if (!step) return { result: { how: guide, starts: await maker.starts() } };
  const said = maker.state?.said;
  const answer = await maker.step(step, given);
  if ("status" in answer) return { result: { ...answer, next: "call look_at_tree" } };
  const { picture, tree, from, text, look, belief } = answer;
  if (tree) {
    const species = maker.state?.species ?? "the tree", why = maker.state?.said || said;
    const note = belief ? `AI · ${species}, finished: ${belief}` : look === 1 ? `AI · ${species}, look 1` : `AI · look ${look}: ${why}`;
    easel.show({ params: { family: tree, seed: 1, preset: from ?? tree }, note: note.slice(0, 200) });
  }
  return { result: { ...(look && { look }), text }, ...(picture && { picture }) };
}
