/* The tree maker as the page holds it: nothing of it is loaded, and no worker
 * runs, until a connected AI asks for a tree. */
import type { Look, Measure, State } from "./state";
import type { Answer, Ask, Making, Step, Told } from "./wire";

export type { State } from "./state";

const PHONE = "unable · Making a tree of a named species needs a computer: a phone has too little memory for it. The rest of the Studio works here.";
const NO_CARD = "unable · This browser cannot draw trees off the screen, so it cannot make one of a named species. It needs WebGPU: a current Chrome, Edge or Safari on a computer.";

/** Why this device cannot make a tree, in words for the person; nothing where it can. */
export async function unable(at: { navigator: Navigator; phone: boolean } = {
  navigator, phone: matchMedia("(pointer: coarse)").matches && Math.min(screen.width, screen.height) < 600,
}): Promise<string | null> {
  if (at.phone) return PHONE;
  const gpu = (at.navigator as { gpu?: { requestAdapter(): Promise<unknown> } }).gpu;
  const adapter = await gpu?.requestAdapter().catch(() => null);
  return adapter && typeof OffscreenCanvas !== "undefined" ? null : NO_CARD;
}

/** The threads a maker takes: all but what the page and its canvas need. */
export function threads(cores = navigator.hardwareConcurrency || 4) {
  return Math.max(1, cores - Math.max(2, Math.ceil(cores / 8)));
}

const EMPTY: State = { species: "", scientific: "", doing: "thinking", said: "", trees: 0, facts: [], looks: [] };
const WORKS: readonly Step[] = ["start", "improve", "finish"];

/** A making as the AI asks for it, before anything of it is made. */
export function begun(args: Record<string, unknown>): State {
  const sizes = Object.entries((args.sizes ?? {}) as Record<string, { low?: unknown; high?: unknown; source?: string } | null>);
  const number = (v: unknown) => typeof v === "number" ? v : undefined;
  const from = Object.keys((args.from ?? {}) as object).map(id => id.replaceAll("-", " "));
  return { ...EMPTY, species: String(args.species ?? ""), scientific: String(args.scientific_name ?? ""),
    said: from.length ? `It starts from the known trees nearest in build: ${from.join(" and ")}.` : "",
    facts: sizes.map(([name, size]) => ({ name, low: number(size?.low), high: number(size?.high), source: size?.source ?? "" }))
      .filter(({ low, high }) => low !== undefined || high !== undefined) };
}

const params = (answer: Answer, last?: Look): Look["tree"] => ({ family: answer.tree!, seed: 1, preset: answer.from ?? last?.tree.preset ?? answer.tree! });
const measures = (told: Answer["measures"] = {}): Measure[] =>
  Object.entries(told).map(([name, { is, range: [low, high], met }]) => ({ name, low, high, is, met }));

export class TreeMaker {
  private worker: Worker | null = null;
  private asks = new Map<number, { resolve(answer: Answer | Making): void; reject(error: Error): void }>();
  private id = 0;
  /** What stood before the step under way; null where nothing did. */
  private before?: State | null;
  state: State | null = null;

  constructor(private readonly changed: (state: State | null) => void = () => {}, private readonly make = () =>
    new Worker(new URL("./make-worker.ts", import.meta.url), { type: "module" })) {}

  private set(patch: Partial<State>) {
    if (!this.state) return;
    this.state = { ...this.state, ...patch };
    this.changed(this.state);
  }

  private open() {
    if (this.worker) return this.worker;
    const worker = this.make();
    worker.onmessage = ({ data }: MessageEvent<Told>) => {
      if (data.type === "progress") {
        // A tree that ends after the step was dropped says nothing any more.
        if (this.state?.doing === "growing" || this.state?.doing === "drawing")
          this.set({ trees: data.trees, ...(data.drawing && { doing: "drawing" as const }) });
        return;
      }
      const ask = this.asks.get(data.id);
      this.asks.delete(data.id);
      if (data.type === "refused") ask?.reject(Error(data.error)); else ask?.resolve(data.answer);
    };
    worker.onerror = event => this.end(Error(event.message || "the tree maker stopped"));
    worker.postMessage({ type: "open", workers: threads() } satisfies Ask);
    return this.worker = worker;
  }

  async step(step: Step, args: Record<string, unknown>): Promise<Answer | Making> {
    const worker = this.open(), begins = WORKS.includes(step) && this.before === undefined;
    if (begins) this.before = this.state;
    if (begins && step === "start") this.state = begun(args);
    if (begins) this.set({ doing: "growing", trees: 0, ...(typeof args.why === "string" && { said: args.why }) });
    const id = ++this.id;
    let answer: Answer | Making;
    try {
      answer = await new Promise<Answer | Making>((resolve, reject) => {
        this.asks.set(id, { resolve, reject });
        worker.postMessage({ type: "step", id, step, args } satisfies Ask);
      });
    } catch (error) {
      if (begins || step === "look") this.back();
      throw error;
    }
    if (!("status" in answer) && answer.tree) this.made(answer);
    return answer;
  }

  /** A step refused or dropped leaves what stood before it. */
  private back() {
    if (this.before === undefined) return;
    this.state = this.before ?? this.state;
    this.before = undefined;
    this.resume();
  }

  private made(answer: Answer) {
    this.before = undefined;
    const { looks, said } = this.state ?? EMPTY, all = measures(answer.measures), tree = params(answer, looks.at(-1));
    if (answer.belief) {
      const { look = 1, belief, stands = {}, gaps = [], left = [] } = answer;
      this.set({ doing: "finished", finish: { look, belief, stands, gaps, left, tree } });
      return;
    }
    const picture = answer.picture ? `data:${answer.picture.mimeType};base64,${answer.picture.data}` : "";
    const look: Look = { n: answer.look ?? looks.length + 1, picture, said, measures: all,
      met: all.filter(m => m.met).length, asked: all.length, season: answer.season ?? "leaf", tree };
    this.set({ doing: "thinking", looks: [...looks, look], finish: undefined });
  }

  /** The known trees a species can start from, numbered as in their picture. */
  async starts() {
    const { starts = [], picture } = await this.step("starts", {}) as Answer;
    return { starts: starts.map((start, n) => ({ n: n + 1, ...start })), picture };
  }

  /** Drops the step being made. What was made before it stays. */
  halt(why: Error) {
    this.worker?.postMessage({ type: "halt", unseen: this.before !== undefined } satisfies Ask);
    this.back();
    for (const { reject } of this.asks.values()) reject(why);
    this.asks.clear();
    this.set({ doing: "taken" });
  }

  /** The person hands the tree back. */
  resume() { this.set({ doing: this.state?.finish ? "finished" : "thinking" }); }

  /** Ends the making and gives back all it held. */
  end(why = Error("The live session has ended")) {
    this.worker?.terminate();
    this.worker = null;
    for (const { reject } of this.asks.values()) reject(why);
    this.asks.clear();
    this.state = null;
    this.before = undefined;
    this.changed(null);
  }
}
