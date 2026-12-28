/* Who shapes the tree: the connected AI, or the person once they take over.
 * Until they hand it back, no edit of the AI reaches the page, nor does one
 * that was under way. */
import type { LiveTool } from "../../../workers/mcp/src/protocol";
import type { Tools } from "./tools";

const TAKEN = "taken-over";
/** What an AI may still read while the person shapes the tree. */
const QUIET: readonly LiveTool[] = ["get_studio_state", "list_presets", "get_parameters", "search_parameters", "get_timeline", "get_publish_payload"];

/** Fails as soon as `signal` is aborted. */
export const ended = (signal: AbortSignal) => new Promise<never>((_, reject) =>
  signal.aborted ? reject(signal.reason) : signal.addEventListener("abort", () => reject(signal.reason), { once: true }));

export class Reins {
  private hold = new AbortController();
  private back = false;
  private person = false;

  constructor(private readonly changed: (taken: boolean) => void = () => {}) {}

  get taken() { return this.person; }

  take() {
    if (this.taken) return;
    this.person = true;
    this.hold.abort(Error(TAKEN));
    this.changed(true);
  }

  /** Hands the tree back to the AI, which hears of it. */
  give() {
    if (!this.taken) return;
    this.person = false;
    this.hold = new AbortController();
    this.back = true;
    this.changed(false);
  }

  /** Drops what the AI has under way as its line ends; it changes nothing more
   *  until `begin`. */
  end() { this.hold.abort(Error("The live session has ended")); }

  /** Lets an AI in. On the same session as before, a person who had taken over
   *  still has the tree. */
  begin(anew: boolean) {
    if (anew) this.person = this.back = false;
    if (!this.person && this.hold.signal.aborted) this.hold = new AbortController();
    this.changed(this.person);
  }

  /** Runs one call of the AI, unless the person has taken over or does while it runs. */
  async run<T extends { result: object }>(tool: LiveTool, work: (signal: AbortSignal) => Promise<T>): Promise<T> {
    const { signal } = this.hold;
    const also = (answer: T, more: object): T => ({ ...answer, result: { ...answer.result, ...more } });
    if (this.taken && QUIET.includes(tool)) return also(await work(signal), { taken_over: "The user has taken over: you can read, not change." });
    signal.throwIfAborted();
    const answer = await Promise.race([work(signal), ended(signal)]);
    if (!this.back) return answer;
    this.back = false;
    return also(answer, { handed_back: "The user had taken over and has handed the tree back. The canvas may hold their own changes: read get_studio_state, and keep what they did." });
  }

  /** `tools` as the AI holds them: each edit is dropped once the person takes over. */
  held(tools: Tools): Tools {
    const { signal } = this.hold;
    return { ...tools,
      apply: async (params, rows, note) => { signal.throwIfAborted(); await tools.apply(params, rows, note, signal); },
      revert: async step => { signal.throwIfAborted(); await tools.revert(step, signal); } };
  }

  /** `act`, refused once the person has taken over. */
  guard<A extends unknown[]>(act: (...args: A) => void) {
    return (...args: A) => { this.hold.signal.throwIfAborted(); act(...args); };
  }
}
