import { useEffect, useState } from "react";
import { toFamily } from "@telperion/render/family";
import { suspendJob } from "../site/page-active";
import { blend } from "./tree-space";
import type { Model } from "./use-mix";
import type { Preview } from "./portrait-worker";

const steps = [.25, .5, .75];

/** Reuse the cards. A shared recipe may have none, and a gallery blob
 * belongs to the sheet just left. Draw those ends too, in the same worker.
 * The caller remounts for each set of trees, never for a change of share. */
export function usePictures({ plane, trees, seed }: Model, ready: boolean) {
  const [pictures, show] = useState(() => trees.map(tree => {
    const url = tree?.picture;
    return url?.startsWith("blob:") ? undefined : url;
  }));
  const [started, start] = useState(false);
  useEffect(() => { if (ready && plane) start(true); }, [ready, plane]);
  useEffect(() => {
    if (!started || !plane) return;
    const jobs = trees.flatMap((tree,i) => !tree || tree.picture && !tree.picture.startsWith("blob:") ? []
      : [{ index: i, family: toFamily({ family: tree.family, seed, preset: tree.family }) }]);
    if (trees.length === 2) steps.forEach((t,i) =>
      jobs.push({ index: 2+i, family: toFamily(blend(plane, [1-t,t], seed)) }));
    if (!jobs.length) return;
    let worker: Worker, index = 0;
    const stop = () => worker.terminate();
    const run = () => {
      worker = new Worker(new URL("./portrait-worker.ts", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }: MessageEvent<Preview>) => {
        const at = jobs[index].index;
        if ("url" in data) show(old => {
          const next = old.slice();
          next[at] = data.url;
          return next;
        });
        if (++index === jobs.length) { stop(); unwatch(); }
        else worker.postMessage({ dusk: jobs[index].family });
      };
      worker.onerror = () => { stop(); unwatch(); };
      worker.postMessage({ dusk: jobs[index].family });
    };
    const unwatch = suspendJob(stop, run);
    run();
    return () => { unwatch(); stop(); };
  }, [started, plane, trees, seed]);
  return pictures;
}

export function MixSteps({ pictures, value, names, move }: {
  pictures: (string | undefined)[]; value: number; names: string[]; move(second: number): void;
}) {
  return <div className="mix-steps">{steps.map((t,i) => {
    const picture = pictures[2+i];
    return <button key={t} aria-pressed={value === t} onClick={() => move(t)}
      aria-label={names[0] + " " + (1-t)*100 + "%, " + names[1] + " " + t*100 + "%"}>
      {picture ? <img src={picture} alt=""/> : <span aria-hidden="true">{["¼","½","¾"][i]}</span>}
    </button>;
  })}</div>;
}
