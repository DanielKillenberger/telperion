import { memo, useEffect, useState } from "react";
import type { TreePreset } from "telperion";
import { wire } from "telperion/internal/wire";
import type { Preview } from "./portrait-worker";

type Sample = TreePreset | string;
const cache = new Map<string, Preview | Promise<Preview>>();
let worker: Worker | undefined;
let tail = Promise.resolve();
let retry: (() => void) | undefined;

// The page is being frozen. Resume the unfinished portrait on a fresh worker.
export function pausePortraits() {
  if (!worker || !retry) return;
  worker.terminate();
  worker = undefined;
  window.addEventListener("pageshow", retry, { once: true });
}

function request(key: string, input: Sample) {
  const cached = cache.get(key);
  if (cached) return Promise.resolve(cached);

  // One in flight, including during React's development double mount.
  // Release the Wasm heap when the queue drains.
  const job = tail.then(() => new Promise<Preview>(resolve => {
    const start = () => {
      worker ??= new Worker(new URL("./portrait-worker.ts", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }: MessageEvent<Preview>) => resolve(data);
      worker.onerror = event => {
        worker?.terminate();
        worker = undefined;
        resolve({ error: event.message || "Preview unavailable" });
      };
      worker.postMessage(input);
    };
    retry = start;
    start();
  })).catch(error => ({ error: String(error) }));
  const done = job.then(result => {
    retry = undefined;
    cache.set(key, result);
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
  // Presets include their authored seed. Saved looks are full recipe links
  // carrying the seed, age and changes relative to this build's preset.
  const key = typeof tree === "string" ? tree : wire(tree);
  const [, refresh] = useState(0);
  const image = cache.get(key);
  useEffect(() => {
    let active = true;
    if (!image || image instanceof Promise) {
      request(key, tree).then(() => { if (active) refresh(n => n+1); });
    }
    return () => { active = false; };
  }, [tree, key, image]);
  if (!image || image instanceof Promise) return <span className="portrait" aria-hidden="true">···</span>;
  if ("error" in image) return <span className="portrait" aria-hidden="true">Preview unavailable</span>;
  return <img className="portrait" src={image.url} alt="" />;
});
