/* The workers a maker grows and draws with. A worker that breaks is one lost
 * tree: another takes its place. */
import type { Draw, Drawn, Grow, Grown } from "./wire";

/** The nodes that may be growing at once, under two gigabytes of them. */
const NODES = 2e6;

type Ask<T> = T extends unknown ? Omit<T, "id"> : never;
interface Task { tree: string; sparing: boolean; until: number; done(measures: string | null): void }

export class Crew {
  private idle: Worker[] = [];
  private busy = 0;
  private waiting: Task[] = [];
  private most = 1;
  private painter?: Worker;
  private pictures = new Map<number, (drawn: Drawn) => void>();
  private ids = 0;
  private growing = new Map<Worker, () => void>();
  private halted = false;

  constructor(
    private readonly workers: number,
    private readonly module: WebAssembly.Module,
    private readonly readings: (id: string) => Promise<string | null>,
    private readonly told: (what: { grown?: boolean; drawing?: boolean }) => void,
  ) {}

  now() { return performance.now() / 1000; }

  fits(nodes: number) { return Math.max(1, Math.min(this.workers, Math.floor(NODES / nodes))); }

  /** Drops all that is being grown or drawn, and refuses more until `free`. */
  halt() {
    this.halted = true;
    for (const { done } of this.waiting.splice(0)) done(null);
    for (const drop of [...this.growing.values()]) drop();
    this.rest("the step was dropped");
  }
  free() { this.halted = false; }

  /** Gives back the workers, and what they hold, until the next step. */
  rest(why = "the drawing worker was let go") {
    for (const worker of this.idle.splice(0)) worker.terminate();
    this.painter?.terminate();
    this.painter = undefined;
    for (const [id, told] of this.pictures) told({ id, error: why });
    this.pictures.clear();
  }

  grown(nodes: number, trees: string[], sparing: boolean, until: number): Promise<(string | null)[]> {
    if (this.halted) return Promise.resolve(trees.map(() => null));
    this.most = this.fits(nodes);
    const all = trees.map(tree => new Promise<string | null>(done => this.waiting.push({ tree, sparing, until, done })));
    this.next();
    return Promise.all(all);
  }

  private next() {
    while (this.busy < this.most && this.waiting.length) {
      const task = this.waiting.shift()!;
      if (this.now() > task.until) { task.done(null); continue; }
      const worker = this.idle.pop() ?? this.grower();
      this.busy++;
      const over = (measures: string | null, whole: boolean) => {
        worker.onmessage = worker.onerror = null;
        this.growing.delete(worker);
        if (whole) this.idle.push(worker); else worker.terminate();
        this.busy--;
        this.told({ grown: true });
        task.done(measures);
        this.next();
      };
      worker.onmessage = ({ data }: MessageEvent<Grown>) => over(data.measures, !data.broken);
      worker.onerror = () => over(null, false);
      this.growing.set(worker, () => over(null, false));
      worker.postMessage({ id: ++this.ids, tree: task.tree, sparing: task.sparing } satisfies Grow);
    }
  }

  private grower() {
    const worker = new Worker(new URL("./grow-worker.ts", import.meta.url), { type: "module" });
    worker.postMessage(this.module);
    return worker;
  }

  reading(id: string) { return this.readings(id); }

  stand(trees: string[]) {
    this.told({ drawing: true });
    return this.drawn({ type: "stand", trees });
  }

  picture(at: number, family: string, whole: boolean, bare: boolean, camera: ArrayLike<number>) {
    return this.drawn({ type: "picture", at, family, whole, bare, camera: Array.from(camera) });
  }

  private async drawn(ask: Ask<Draw>) {
    if (this.halted) throw Error("the step was dropped");
    if (!this.painter) {
      this.painter = new Worker(new URL("./look-worker.ts", import.meta.url), { type: "module" });
      this.painter.onmessage = ({ data }: MessageEvent<Drawn>) => {
        this.pictures.get(data.id)?.(data);
        this.pictures.delete(data.id);
      };
      this.painter.onerror = event => {
        this.rest(event.message || "the drawing worker stopped");
      };
    }
    const id = ++this.ids, painter = this.painter;
    const { value, error } = await new Promise<Drawn>(told => {
      this.pictures.set(id, told);
      painter.postMessage({ ...ask, id });
    });
    if (error !== undefined) throw Error(error);
    return value;
  }
}
