import type { WebForestRenderer } from "./render/telperion_render.js";
import type { NearWindAnswer } from "./near-wind-worker";

type Renderer = Pick<
  WebForestRenderer, "sendNearWindAway" | "nearWindRequest" | "nearWindReply" | "nearWindSettled"
>;

/**
 * The sway of a renderer's near trees, stepped in a worker of its own and
 * drawn one picture late. The renderer holds one request out at most; a late
 * answer covers the whole time since the last.
 */
export class NearWind {
  private readonly worker = new Worker(new URL("./near-wind-worker.ts", import.meta.url), {
    type: "module",
  });
  /** Milliseconds this thread spent on answers since `takeMs`. */
  private ms = 0;
  private waiting: (() => void) | null = null;

  constructor(private readonly renderer: Renderer, private readonly failed: (err: Error) => void) {
    renderer.sendNearWindAway();
    this.worker.onmessage = ({ data }: MessageEvent<NearWindAnswer>) => {
      const begin = performance.now();
      try {
        if (!(data instanceof Uint8Array)) throw new Error(data.error);
        renderer.nearWindReply(data);
      } catch (err) {
        this.fail(err);
      }
      this.ms += performance.now() - begin;
      this.waiting?.();
    };
    this.worker.onerror = (ev) => this.fail(new Error(ev.message || "Near wind worker crashed"));
  }

  private fail(reason: unknown): void {
    this.failed(reason instanceof Error ? reason : new Error(String(reason)));
  }

  /** Asks for the wind clock's new time. Call after `setWindTime`, before
   * each picture; it asks nothing while an answer is out. */
  ask(): void {
    const request = this.renderer.nearWindRequest();
    if (request) this.worker.postMessage(request, [request.buffer as ArrayBuffer]);
  }

  /** Resolves once the next picture draws every near tree at exactly the
   * wind clock's time, so a still repeats. */
  async settle(): Promise<void> {
    while (!this.renderer.nearWindSettled()) {
      const answered = new Promise<void>((resolve) => { this.waiting = resolve; });
      this.ask();
      await answered;
    }
    this.waiting = null;
  }

  takeMs(): number {
    const { ms } = this;
    this.ms = 0;
    return ms;
  }

  dispose(): void {
    this.worker.terminate();
  }
}
