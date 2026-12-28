/* The tree maker as the page holds it: nothing of it is loaded, and no worker
 * runs, until a connected AI asks for a tree. */
import type { Answer, Ask, Making, Step, Told } from "./wire";

/** Where the making stands, for the page to draw from. */
export interface State {
  species: string;
  /** What is happening now; `resting` between two steps, while the AI thinks. */
  doing: "starting" | "improving" | "drawing" | "finishing" | "resting" | "finished";
  /** Trees grown in this step. */
  trees: number;
  look: number;
  /** How many of the measures asked for the last look meets. */
  met: number;
  asked: number;
  /** What the AI said last of why it does this. */
  said: string;
  belief?: string;
}
const NOTHING: State = { species: "", doing: "resting", trees: 0, look: 0, met: 0, asked: 0, said: "" };
const DOING = { start: "starting", improve: "improving", finish: "finishing" } as const;

/** The threads a maker takes: all but what the page and its canvas need. */
export function threads(cores = navigator.hardwareConcurrency || 4) {
  return Math.max(1, cores - Math.max(2, Math.ceil(cores / 8)));
}

export class TreeMaker {
  private worker: Worker | null = null;
  private asks = new Map<number, { resolve(answer: Answer | Making): void; reject(error: Error): void }>();
  private id = 0;
  state: State | null = null;

  constructor(private readonly changed: (state: State | null) => void = () => {}) {}

  private set(patch: Partial<State>) {
    this.state = { ...(this.state ?? NOTHING), ...patch };
    this.changed(this.state);
  }

  private open() {
    if (this.worker) return this.worker;
    const worker = new Worker(new URL("./make-worker.ts", import.meta.url), { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<Told>) => {
      if (data.type === "progress") {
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
    const worker = this.open();
    if (step === "start") this.state = { ...NOTHING, species: String(args.species ?? "") };
    if (step in DOING) this.set({ doing: DOING[step as keyof typeof DOING], trees: 0, ...(typeof args.why === "string" && { said: args.why }) });
    const id = ++this.id;
    const answer = await new Promise<Answer | Making>((resolve, reject) => {
      this.asks.set(id, { resolve, reject });
      worker.postMessage({ type: "step", id, step, args } satisfies Ask);
    });
    if (!("status" in answer) && step !== "causes" && step !== "starts") {
      const { look, met, asked, belief } = answer;
      this.set({ doing: belief ? "finished" : "resting", ...(look && { look }), ...(asked && { met, asked }), belief });
    }
    return answer;
  }

  /** The known trees a species can start from. */
  async starts() {
    const answer = await this.step("starts", {});
    return "starts" in answer ? answer.starts : [];
  }

  /** Ends the making and gives back all it held. */
  end(why = Error("The live session has ended")) {
    this.worker?.terminate();
    this.worker = null;
    for (const { reject } of this.asks.values()) reject(why);
    this.asks.clear();
    this.state = null;
    this.changed(null);
  }
}
