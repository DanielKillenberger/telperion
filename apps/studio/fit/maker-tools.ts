/* The tree maker for an AI client: a named species from a known tree, in a few
 * looks. The making runs in workers of its own (`../maker`), so it goes on
 * while the page is hidden; the Studio's tree follows when it is seen. */

import type { GrowerParams } from "@telperion/render/params";
import type { Image, LiveTool } from "../../../workers/mcp/src/protocol";
import guide from "../maker/begin.md?raw";
import { begun, TreeMaker, unable } from "../maker/maker";
import type { Fact, State } from "../maker/state";
import type { Step } from "../maker/wire";
import { addResearch, EMPTY, setMetadata, type Draft } from "./draft";
import type { Host } from "./mcp-tools";
import type { Tools } from "./tools";

const STEP: Partial<Record<LiveTool, Step>> = { start_tree: "start", look_at_tree: "look", tree_causes: "causes", improve_tree: "improve", finish_tree: "finish" };
export { unable };
/** How long a look waits for an edit that still grows, in milliseconds. */
const SOON = 500;

/** Puts the names of a tree into the draft. */
type Rename = (draft: Draft) => Draft;
export interface Shown { params: GrowerParams; note: string; names?: Rename }

/** Puts every look on the canvas and the timeline, one after another, as soon
 *  as the page is seen. */
export class Easel {
  private waiting: Shown[] = [];
  private showing = false;
  /** Why the last look is not on the canvas, and what is there in its place. */
  private failed?: { why: string; on: GrowerParams };
  constructor(private readonly tools: () => Tools, private readonly visible: () => boolean, private readonly rename: (names: Rename) => void) {}

  show(shown: Shown) {
    this.waiting.push(shown);
    void this.turn();
  }

  /** The names of the tree begun last, for the draft once a look of it stands. */
  private names?: Rename;

  /** A look of the tree begun last stands on the canvas. Where the person put
   *  it there, they `rename` it too, which the AI may not while they have it. */
  stands(rename = this.rename) {
    if (this.names) rename(this.names);
    this.names = undefined;
  }

  /** Forgets the looks not shown yet. */
  clear() {
    this.names = this.waiting.findLast(shown => shown.names)?.names ?? this.names;
    this.waiting = [];
  }

  /** Fails while the canvas is not the tree the AI was last told of. */
  whole() {
    if (this.showing || this.waiting.length) throw Error(this.visible()
      ? "pending · The last look is still being drawn in the Studio; call again in a few seconds"
      : "pending · The Studio draws the tree once its tab is in view; ask the user to open the tab, then call again");
    if (this.failed?.on === this.tools().params()) throw Error("not-shown · The Studio could not draw the last look: " + this.failed.why);
  }

  /** Shows what waits, where the page can draw. */
  async turn(): Promise<void> {
    if (this.showing || !this.waiting.length || !this.visible()) return;
    this.showing = true;
    const waiting = this.waiting, next = waiting.shift()!;
    this.names = next.names ?? this.names;
    try {
      await this.tools().apply(next.params, {}, next.note);
      this.failed = undefined;
      this.stands();
    }
    catch (error) {
      if (String(error).includes("pending") && waiting === this.waiting) {
        waiting.unshift(next);
        await new Promise(resolve => setTimeout(resolve, SOON));
      } else if (waiting === this.waiting) this.failed = { why: String((error as Error).message ?? error), on: this.tools().params() };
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
  return setMetadata({ ...kept, made: true }, { common_name: args.species, scientific_name: args.scientific_name });
}

const said = (facts: Fact[]) => facts.map(({ name, low, high, source }) =>
  `${name.replace(/_m$/, "").replaceAll("_", " ")} ${[low, high].filter(v => v !== undefined).join(" to ")} m: ${source}`).join("\n");

const SEASON = { leaf: "The Studio shows it in summer leaf.", flower: "The Studio shows it in flower." };

/** What a connected AI makes trees with; the page holds none before. */
export class Maker {
  readonly easel: Easel;
  readonly tree: TreeMaker;
  readonly make = make;
  constructor(host: Pick<Host, "tools" | "visible" | "draft" | "setDraft">, changed?: (state: State | null) => void, tree = new TreeMaker(changed)) {
    this.easel = new Easel(() => host.tools, () => host.visible(), names => host.setDraft(names(host.draft())));
    this.tree = tree;
  }

  /** Lets go of everything, with the AI's session. */
  end() {
    this.easel.clear();
    this.tree.end();
  }
}

/** The draft of the tree the AI begins, with the sizes it read of it. */
function drafted(draft: Draft, args: Record<string, unknown>, facts: Fact[]): Draft {
  const next = named(draft, args), notes = said(facts);
  return notes && !next.notes.includes(notes) ? addResearch(next, { notes }) : next;
}

/** The same once the tree stands. The person may have filled the notes since:
 *  theirs stay, and the sizes stand in the panel alone. */
function standing(draft: Draft, { species, scientific, facts }: State): Draft {
  const names = { species, scientific_name: scientific || undefined };
  try { return drafted(draft, names, facts); } catch { return named(draft, names); }
}

async function make(host: Host, tool: LiveTool, args: Record<string, unknown>, signal?: AbortSignal): Promise<{ result: object; picture?: Image }> {
  const { tree: maker, easel } = host.maker!;
  const { session_code: _, ...given } = args;
  const step = STEP[tool];
  if (!step || step === "start") {
    const why = await unable();
    if (why) throw Error(why);
    // The person may have taken over while the browser was asked.
    signal?.throwIfAborted();
  }
  if (!step) {
    const { starts, picture } = await maker.starts();
    return { result: { how: guide, starts }, ...(picture && { picture }) };
  }
  // Names the library will not have are refused before anything grows.
  if (step === "start") drafted(host.draft(), args, begun(args).facts);
  const answer = await maker.step(step, given);
  signal?.throwIfAborted();
  if ("status" in answer) return { result: { ...answer, next: "call look_at_tree" } };
  const { picture, tree, text, look, belief } = answer, state = maker.state;
  if (!tree || !state) return { result: { text } };
  const shown = state.finish ?? state.looks.at(-1)!;
  const { said: why, season } = state.looks.at(-1)!;
  const note = belief ? `AI · ${state.species}, finished: ${belief}` : look === 1 ? `AI · ${state.species}, look 1` : `AI · look ${look}: ${why}`;
  const names = look === 1 && !belief ? (draft: Draft) => standing(draft, state) : undefined;
  easel.show({ params: shown.tree, note: note.slice(0, 200), names });
  return { result: { look, text: `${text}${SEASON[season]}` }, ...(picture && { picture }) };
}
