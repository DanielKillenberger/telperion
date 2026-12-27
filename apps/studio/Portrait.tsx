import { phoneScreen, suspendJob } from "../site/page-active";
import { memo, useEffect, useState } from "react";
import type { TreePreset } from "telperion";
import { wire } from "telperion/internal/wire";
import type { Preview } from "./portrait-worker";

type Sample = TreePreset | string;
const cache = new Map<string, Preview | Promise<Preview>>();
let worker: Worker | undefined;
let tail = Promise.resolve();
const watching = new Map<string, number>();
let current: { key: string; cancel(): void } | undefined;

function request(key: string, input: Sample) {
  const cached = cache.get(key);
  if (cached) return Promise.resolve(cached);

  // One in flight, including during React's development double mount.
  // Release the Wasm heap when the queue drains.
  const job = tail.then(() => new Promise<Preview>(resolve => {
    if (phoneScreen() && !watching.has(key)) { cache.delete(key); return resolve({ error: "Cancelled" }); }
    const release = () => { worker?.terminate(); worker = undefined; };
    const start = () => {
      worker ??= new Worker(new URL("./portrait-worker.ts", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }: MessageEvent<Preview>) => { done(); resolve(data); };
      worker.onerror = event => {
        done();
        release();
        resolve({ error: event.message || "Preview unavailable" });
      };
      worker.postMessage(input);
    };
    const resume = suspendJob(release, start);
    const done = () => { current = undefined; resume(); };
    current = { key, cancel() { cache.delete(key); done(); release(); resolve({ error: "Cancelled" }); } };
    start();
  })).catch(error => ({ error: String(error) }));
  const done = job.then(result => {
    if (cache.get(key) === job) cache.set(key, result);
    if (tail === done) {
      worker?.terminate();
      worker = undefined;
    }
  });
  tail = done;
  cache.set(key, job);
  return job;
}

export const Portrait = memo(function Portrait({ tree }: { tree: Sample }) {
  if (phoneScreen() && typeof tree !== "string")
    return <img className="portrait" src={"/finds/t_" + tree.id + ".webp"} alt=""/>;
  return <Rendered tree={tree}/>;
});

function Rendered({ tree }: { tree: Sample }) {
  // Presets include their authored seed. Saved looks are full recipe links
  // carrying the seed, age and changes relative to this build's preset.
  const key = typeof tree === "string" ? tree : wire(tree);
  const [, refresh] = useState(0);
  const image = cache.get(key);
  useEffect(() => {
    let active = true;
    watching.set(key, (watching.get(key) ?? 0) + 1);
    if (!image || image instanceof Promise) {
      request(key, tree).then(() => { if (active) refresh(n => n+1); });
    }
    return () => {
      active = false;
      const left = watching.get(key)! - 1;
      if (left) return void watching.set(key, left);
      watching.delete(key);
      if (phoneScreen() && current?.key === key) current.cancel();
    };
  }, [tree, key, image]);
  if (!image || image instanceof Promise) return <span className="portrait" aria-hidden="true">···</span>;
  if ("error" in image) return <span className="portrait" aria-hidden="true">Preview unavailable</span>;
  return <img className="portrait" src={image.url} alt="" />;
}
