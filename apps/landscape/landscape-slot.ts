import type { WorkerRequest, WorkerResponse } from "./landscape-worker";

/** What a tree's or the floor's work asks, and not a worker's own life. */
export type Work = Exclude<WorkerRequest, { type: "clear" | "module" | "lend" | "start" | "take" }>;
export type Job<T = Work> = T extends { jobId: number } ? Omit<T, "jobId"> : never;
export type Reply = Exclude<WorkerResponse, { type: "error" }>;
export type ReplyTo<K extends Reply["type"]> = Extract<Reply, { type: K }>;

interface Pending {
  resolve: (reply: Reply) => void;
  reject: (err: Error) => void;
}

let lastJob = 0;

/** Milliseconds an idle worker that grew one tree at a time waits for more.
 * One that held a share of the forest ends as soon as it holds none: Wasm
 * memory never shrinks, so only its end gives the memory back. */
const IDLE_MS = 1000;

/** A place for a worker: it runs while there is work or a session to hold,
 * and another can take its place and its trees (`replace`). */
export class WorkerSlot {
  readonly queue: ({ request: Work } & Pending)[] = [];
  /** Trees whose session it holds. */
  readonly holds = new Set<number>();
  /** Its worker grew a share of the forest: its memory is that large. */
  spent = false;
  /** The most memory a tree grown again in its worker needed. */
  mark = 0;
  /** Bytes of its worker's memory beyond the trees it holds. */
  spare = 0;
  private worker?: Worker;
  /** Takes the worker's place once it holds all of its trees. */
  private next?: Worker;
  /** The next one runs, and the trees move after the job at hand. */
  private ready = false;
  private moving = false;
  /** What is asked of the next one. */
  private asked?: Pending & { readonly jobId: number };
  /** A tree that could not move: no other try while the worker holds it. */
  private stays?: number;
  private timer?: ReturnType<typeof setTimeout>;

  /** `compiled` spares each worker its own module; none where it failed, and
   * the worker then says why. `replied` follows every reply and move. */
  constructor(
    private readonly compiled: Promise<WebAssembly.Module | undefined>,
    private readonly replied: () => void,
  ) {
    this.start();
  }

  get running(): boolean {
    return !!this.worker;
  }

  /** It holds trees that grow, or has some to grow whole. */
  get grows(): boolean {
    return this.holds.size > 0 || this.queue.some(({ request }) => request.type === "grow");
  }

  /** Jobs before a new one, a worker still to start as half of one. */
  get work(): number {
    return this.queue.length + (this.moving ? 1 : this.worker ? 0 : 0.5);
  }

  get replacing(): boolean {
    return !!this.next;
  }

  /** It holds trees, and none that could not move before. */
  get movable(): boolean {
    return !this.next && this.holds.size > 0 && !(this.stays !== undefined && this.holds.has(this.stays));
  }

  private start(): Worker {
    return this.worker = this.open();
  }

  private open(): Worker {
    const { queue } = this;
    const worker = new Worker(new URL("./landscape-worker.ts", import.meta.url), {
      type: "module",
    });
    void this.compiled.then(module => worker.postMessage({ type: "module", module } satisfies WorkerRequest));
    worker.onmessage = (ev: MessageEvent<WorkerResponse>) => {
      const msg = ev.data;
      const { asked } = this;
      if (asked?.jobId === msg.jobId) {
        this.asked = undefined;
        if (msg.type === "error") asked.reject(Object.assign(new Error(msg.message), { specId: msg.specId }));
        else asked.resolve(msg);
        return;
      }
      const job = queue[0];
      if (job?.request.jobId !== msg.jobId) return; // reply from a cleared valley
      queue.shift();
      if ("spare" in msg) this.spare = msg.spare;
      this.goOn();
      this.replied();
      if (msg.type === "error") job.reject(new Error(msg.message));
      else job.resolve(msg);
    };
    worker.onerror = (ev: ErrorEvent) => {
      const err = new Error(ev.message || "Tree worker crashed");
      if (worker === this.next) this.asked?.reject(err);
      else {
        this.stay(); // its trees are lost, and no move of them ends
        this.crashed(err);
      }
    };
    return worker;
  }

  /** What a crash ends; the pool cancels all its work. */
  crashed: (err: Error) => void = err => this.cancel(err);

  /** Queues a job, last or at place `at`. */
  ask(job: Job, at = this.queue.length): Promise<Reply> {
    return new Promise((resolve, reject) => {
      this.queue.splice(at, 0, { request: { ...job, jobId: ++lastJob }, resolve, reject });
      if (at === 0) this.send();
    });
  }

  private goOn(): void {
    if (this.ready && this.holds.size) void this.move();
    else if (this.queue.length) this.send();
    else this.idle();
  }

  /** Hands the job at the head of the queue to the worker. */
  private send(): void {
    if (this.moving) return; // once its trees have moved
    clearTimeout(this.timer);
    (this.worker ?? this.start()).postMessage(this.queue[0].request);
  }

  /** Ends a worker that nothing needs, unless work comes first. */
  private idle(): void {
    clearTimeout(this.timer);
    if (this.holds.size) return;
    if (this.spent) this.end();
    else this.timer = setTimeout(() => this.end(), IDLE_MS);
  }

  /** Ends the worker, whatever it was at. */
  end(): void {
    clearTimeout(this.timer);
    this.stay();
    this.worker?.terminate();
    this.worker = undefined;
    this.spent = false;
    this.mark = this.spare = 0;
  }

  cancel(err: Error): void {
    for (const job of this.queue) job.reject(err);
    this.queue.length = 0;
  }

  /** Forgets every tree. The next valley grows in the same worker. */
  clear(): void {
    this.holds.clear();
    this.stay();
    this.worker?.postMessage({ type: "clear" } satisfies WorkerRequest);
    this.spent = false;
    this.idle();
  }

  /** Starts the worker that will take a swollen one's place. The old one works
   * on until it is there. */
  async replace(): Promise<void> {
    const next = this.next = this.open();
    try {
      await this.askNext(next, { type: "start" });
      if (this.next !== next) return;
      this.ready = true;
      if (!this.queue.length) this.goOn();
    } catch (err) {
      if (this.next === next) this.keep([...this.holds][0], err);
    }
  }

  /** Moves the worker's trees to the next one and ends it. Its queue waits. It
   * keeps every tree until the next one holds them all, so a tree that is
   * refused or finds no memory leaves all as it was. */
  private async move(): Promise<void> {
    const { worker, next } = this, { port1, port2 } = new MessageChannel();
    this.ready = false;
    this.moving = true;
    // One that will be let go may have work before that.
    const going = this.queue.flatMap(({ request }) => request.type === "release" ? [request.specId] : []);
    const specIds = [...new Set([...this.holds, ...going])];
    try {
      worker!.postMessage({ type: "lend", to: port1 } satisfies WorkerRequest, [port1]);
      await this.askNext(next!, { type: "take", specIds, from: port2 }, [port2]);
      if (this.next !== next) return; // the valley was reset
      worker!.terminate();
      this.worker = next;
      this.next = undefined;
      this.spare = 0;
    } catch (err) {
      if (this.next !== next) return;
      this.keep((err as { specId?: number }).specId ?? specIds[0], err);
    }
    this.moving = false;
    this.goOn();
    this.replied();
  }

  /** The trees stay with the worker they are with, for tree `specId`. */
  private keep(specId: number, err: unknown): void {
    this.stay();
    this.stays = specId;
    console.warn(`Tree ${specId} keeps its worker: ${err instanceof Error ? err.message : err}`);
  }

  private askNext(worker: Worker, job: Job<WorkerRequest>, transfer: Transferable[] = []): Promise<Reply> {
    const jobId = ++lastJob;
    return new Promise((resolve, reject) => {
      this.asked = { jobId, resolve, reject };
      worker.postMessage({ ...job, jobId }, transfer);
    });
  }

  /** Ends the next worker, wherever its start or the move was. */
  private stay(): void {
    const { next, asked } = this;
    this.next = this.asked = this.stays = undefined;
    this.ready = this.moving = false;
    next?.terminate();
    asked?.reject(new Error("Move ended"));
  }
}
