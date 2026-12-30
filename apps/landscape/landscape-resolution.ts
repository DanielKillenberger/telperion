import type { WebForestRenderer } from "@telperion/render/bindings";
import type { CameraPose } from "@telperion/render/camera";
import { drawingQueue } from "../site/page-active";
import { applyPose } from "./landscape-tour";

/** The still covers initial buffer growth. Once released, no later
 * shortage can stop motion. Recreate only when rebuilding the view. */
export class OpeningHold {
  pending = true;
  private start?: number;

  release(stats: { skipped?: boolean; woodReady?: boolean }, now: number) {
    if (!this.pending) return false;
    this.start ??= now;
    const complete = !stats.skipped && stats.woodReady === true;
    if (!complete && now - this.start < 1000) return false;
    this.pending = false;
    performance.measure("landscape-reveal", {
      start: this.start, end: now, detail: { timedOut: !complete },
    });
    if (!complete) console.warn("Wood was still growing after one second. Showing the available draw.");
    return true;
  }
}

interface Opening {
  canvas: HTMLCanvasElement;
  renderer: WebForestRenderer;
  phone: boolean;
  /** The costliest measured pose of this path, with near detail already placed. */
  heaviest: CameraPose;
  first: CameraPose;
  isCurrent: () => boolean;
}

const WARMUP = 4;
const SAMPLES = 12;

/** Run once, after placement and before releasing the still or starting the
 * tour. The visit that shows trees growing never enters here. Return false
 * if the page went away while the device was drawing. */
export async function prepareOpening({
  canvas, renderer, phone, heaviest, first, isCurrent,
}: Opening): Promise<boolean> {
  if (!isCurrent()) return false;
  const queue = phone ? undefined : drawingQueue(canvas);

  // Skip compilation and in-flight backpressure. Time actual submissions
  // through queue completion, excluding the wait for the next refresh.
  async function frame() {
    for (;;) {
      await new Promise<void>(done => requestAnimationFrame(() => done()));
      if (!isCurrent()) return;
      const start = performance.now();
      if (JSON.parse(renderer.draw()).skipped) continue;
      await queue?.onSubmittedWorkDone();
      if (!isCurrent()) return;
      return performance.now() - start;
    }
  }

  let pixels = 1;
  if (queue) {
    applyPose(renderer, heaviest);
    const times: number[] = [];
    for (let i = -WARMUP; i < SAMPLES; i++) {
      const ms = await frame();
      if (ms === undefined) return false;
      if (i >= 0) times.push(ms);
    }
    const p90 = times.sort((a, b) => a - b)[Math.ceil(0.9 * SAMPLES) - 1];
    // Charge the whole frame per pixel and reserve 1.67 ms at 60 Hz.
    if (p90 * 1.5 <= 15) pixels = 1.5;
    else if (p90 * 1.25 <= 15) pixels = 1.25;
  }

  renderer.selectEntryPixels(pixels);
  applyPose(renderer, first);
  const hold = new OpeningHold();
  const deadline = performance.now() + 1000;
  while (isCurrent()) {
    await new Promise<void>(done => requestAnimationFrame(() => done()));
    if (!isCurrent()) return false;
    const stats = JSON.parse(renderer.draw());
    if (!hold.release(stats, performance.now())) continue;
    if (queue && stats.woodReady) {
      let timer: ReturnType<typeof setTimeout> | undefined;
      try {
        await Promise.race([
          queue.onSubmittedWorkDone(),
          new Promise<void>(done => { timer = setTimeout(done, deadline - performance.now()); }),
        ]);
      } finally {
        clearTimeout(timer);
      }
    }
    return isCurrent();
  }
  return false;
}
