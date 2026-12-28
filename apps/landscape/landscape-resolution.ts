// A 60 Hz page presents at 16.7 ms even when its work took only 8 ms.
// Sample one frame through queue completion every quarter second, without
// blocking the next draw. Upgrade only when the next step fits at p90.
const STEPS = [1, 1.25, 1.5];
const FRAME_MS = 1000 / 60;
interface Queue {
  onSubmittedWorkDone(): Promise<void>;
}
export class LandscapeResolution {
  private step = 0;
  private samples: number[] = [];
  private next = 0;
  private pending = false;
  get pixels() { return STEPS[this.step]; }

  /** Called before drawing. A turn in place also interrupts a still view.
   * Discard old timings, including a late completion from the previous pose. */
  prepare(still: boolean) {
    if (!still) {
      if (this.pending || this.samples.length) this.samples = [];
      return false;
    }
    if (this.samples.length < 20) return false;
    const ms = this.samples.sort((a, b) => a - b)[17];
    this.samples = [];
    const before = this.step;
    if (ms > FRAME_MS && this.step > 0) this.step--;
    else if (this.step + 1 < STEPS.length &&
             ms * STEPS[this.step + 1] < FRAME_MS * this.pixels) this.step++;
    return this.step !== before;
  }

  drawn(queue: Queue, start: number) {
    if (start < this.next || this.pending) return;
    this.pending = true;
    this.next = start + 250;
    const samples = this.samples;
    void queue.onSubmittedWorkDone().then(() => {
      samples.push(performance.now() - start);
      this.pending = false;
    }, () => { this.pending = false; }); // Device loss is handled by the page.
  }
}
