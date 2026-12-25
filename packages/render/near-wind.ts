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
  /** Told of the next answer, or of why none comes. */
  private waiting: { resolve(): void; reject(err: Error): void }[] = [];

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
      for (const { resolve } of this.waiting.splice(0)) resolve();
    };
    this.worker.onerror = (ev) => this.fail(new Error(ev.message || "Near wind worker crashed"));
  }

  private fail(reason: unknown): void {
    const err = reason instanceof Error ? reason : new Error(String(reason));
    for (const { reject } of this.waiting.splice(0)) reject(err);
    this.failed(err);
  }

  /** Asks for the wind clock's new time, once a picture is enough: call after
   * `setWindTime`. Whether it asked; it does not while an answer is out. */
  ask(): boolean {
    const request = this.renderer.nearWindRequest();
    if (request) this.worker.postMessage(request, [request.buffer as ArrayBuffer]);
    return request !== undefined;
  }

  /** Resolves once the next picture draws every near tree at exactly the
   * wind clock's time, so a still repeats. */
  async settle(): Promise<void> {
    while (!this.renderer.nearWindSettled()) {
      this.ask();
      await new Promise<void>((resolve, reject) => this.waiting.push({ resolve, reject }));
    }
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
