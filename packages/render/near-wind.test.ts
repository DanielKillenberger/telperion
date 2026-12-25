import { afterEach, expect, test, vi } from "vitest";
import { NearWind } from "./near-wind";

class TestWorker {
  static last: TestWorker;
  posted: Uint8Array[] = [];
  onmessage!: (ev: { data: unknown }) => void;
  onerror!: (ev: { message: string }) => void;
  constructor() { TestWorker.last = this; }
  postMessage(request: Uint8Array) { this.posted.push(request); }
  terminate() {}
}
afterEach(() => { vi.unstubAllGlobals(); });

/** A renderer whose clock is `time`, one request out at most. */
function standIn() {
  let out = false, posed = 0;
  return {
    time: 0, replies: [] as number[],
    sendNearWindAway() {},
    nearWindRequest() {
      if (out || posed === this.time) return undefined;
      out = true;
      return Uint8Array.of(this.time);
    },
    nearWindReply(answer: Uint8Array) { out = false; [posed] = answer; this.replies.push(posed); },
    nearWindSettled() { return posed === this.time; },
  };
}

function start() {
  vi.stubGlobal("Worker", TestWorker);
  const renderer = standIn(), failed = vi.fn();
  return { renderer, failed, wind: new NearWind(renderer, failed), worker: TestWorker.last };
}

test("one request is out at a time, and the next is for the newest time", () => {
  const { renderer, wind, worker } = start();
  for (const time of [1, 2, 3]) { renderer.time = time; wind.ask(); }
  expect(worker.posted.map(([t]) => t)).toEqual([1]);
  worker.onmessage({ data: Uint8Array.of(1) });
  wind.ask();
  expect(worker.posted.map(([t]) => t)).toEqual([1, 3]);
  expect(renderer.replies).toEqual([1]);
});

test("settle waits past a late answer for the pose of the exact time", async () => {
  const { renderer, wind, worker } = start();
  renderer.time = 1;
  wind.ask();
  renderer.time = 5;
  let done = false;
  const settled = Promise.all([wind.settle(), wind.settle()]).then(() => { done = true; });
  worker.onmessage({ data: Uint8Array.of(1) });
  await Promise.resolve();
  await Promise.resolve();
  expect(done).toBe(false);
  expect(worker.posted.map(([t]) => t)).toEqual([1, 5]);
  worker.onmessage({ data: Uint8Array.of(5) });
  await settled;
  expect(renderer.nearWindSettled()).toBe(true);
});

test("a worker that cannot answer stops the page, and who waits, with its reason", async () => {
  const { renderer, failed, wind, worker } = start();
  renderer.time = 1;
  const settled = expect(wind.settle()).rejects.toThrow("no solver");
  worker.onmessage({ data: { error: "no solver" } });
  worker.onerror({ message: "" });
  expect(failed.mock.calls.map(([err]) => (err as Error).message))
    .toEqual(["no solver", "Near wind worker crashed"]);
  await settled;
});
