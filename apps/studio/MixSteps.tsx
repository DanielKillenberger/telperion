import { useEffect, useState } from "react";
import { toFamily } from "@telperion/render/family";
import { suspendJob } from "../site/page-active";
import { blend } from "./tree-space";
import type { Model } from "./use-mix";
import type { Preview } from "./portrait-worker";

export type Capture = () => Promise<string>;
// At phone size, the heavier of the two measured visits crossed 750 MiB
// with 374,890 leaves at half. The other had 79,479. Decide once from
// what the pair actually grew, never from the names on the cards.
export const HEAVY_CROWN = 250_000;

const steps = [.25, .5, .75];

/** Reuse the cards. A shared recipe may have none, and a gallery blob
 * belongs to the sheet just left. Draw those ends too, in the same worker.
 * The caller remounts for each set of trees, never for a change of share. */
export function usePictures({ plane, trees, seed, weights }: Model, ready: boolean, capture?: Capture) {
  const [pictures, show] = useState(() => trees.map(tree => {
    const url = tree?.picture;
    return url?.startsWith("blob:") ? undefined : url;
  }));
  const [source, start] = useState<{ capture?: Capture }>();
  useEffect(() => {
    if (!source && ready && plane) start({ capture });
  }, [source, ready, plane, capture]);

  const index = steps.indexOf(weights[1]);
  const visited = index >= 0 && !!pictures[2 + index];
  useEffect(() => {
    const take = source?.capture;
    if (!take || !ready || index < 0 || visited || trees.length !== 2) return;
    // Let the camera settle first. A slider in motion never stops to take a picture.
    const timer = setTimeout(() => {
      void take().then(picture => show(old => {
        const next = old.slice();
        next[2 + index] = picture;
        return next;
      })).catch(() => { /* The named step remains tappable. */ });
    }, 420);
    return () => clearTimeout(timer);
  }, [source, ready, index, visited, trees.length]);
  useEffect(() => {
    if (!source || !plane) return;
    const jobs = trees.flatMap((tree,i) => !tree || tree.picture && !tree.picture.startsWith("blob:") ? []
      : [{ index: i, family: toFamily({ family: tree.family, seed, preset: tree.family }) }]);
    if (!source.capture && trees.length === 2) steps.forEach((t,i) =>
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
  }, [source, plane, trees, seed]);
  return { pictures, named: !!source?.capture };
}

export function MixSteps({ pictures, named, value, names, move }: {
  pictures: (string | undefined)[]; named: boolean; value: number; names: string[]; move(second: number): void;
}) {
  const more = names.map((name, i) => {
    const word = name.trim().split(" ").at(-1)!;
    return word.length <= 8 && !names[1-i].endsWith(word) ? "More " + word.toLowerCase() : i ? "More right" : "More left";
  });
  const labels = named ? [more[0], "Half and half", more[1]] : ["¼","½","¾"];
  return <div className="mix-steps">{steps.map((t,i) => {
    const picture = pictures[2+i];
    return <button key={t} aria-pressed={value === t} onClick={() => move(t)}
      aria-label={names[0] + " " + (1-t)*100 + "%, " + names[1] + " " + t*100 + "%"}>
      {picture ? <img className={named ? "visited" : undefined} src={picture} alt=""/> : <span aria-hidden="true">{labels[i]}</span>}
    </button>;
  })}</div>;
}
