import { Icon } from "../Dock";
import type { End, Further } from "./further";
import { Keeping } from "./TreeSheet";
import type { Keep } from "./steps";

const ENDS: Readonly<Record<End, string>> = {
  "no tree": "One step more, and nobody would call it a tree.",
  refused: "One step more, and it can no longer be grown.",
  "nothing changes": "One step more, and it looks no different.",
};

/** Going further out from the open tree, with every tree on the way to look back at. */
export function TrailBar({ further, keep, change, size, standing }: {
  further: Further; keep: readonly Keep[]; change(keep: Keep[]): void; size: string; standing: boolean;
}) {
  const { trail, busy } = further;
  if (!trail) return null;
  const { stops, at } = trail, { end, failed } = stops[at], last = stops.length - 1;
  const say = busy ? "Growing the next tree…" : end ? `This is as far as it goes this way. ${ENDS[end]} Try another direction.`
    : failed ? "The next tree did not grow this time. Try again, or another direction."
    : at ? "Go on, or turn off in another direction." : "Each step leaves this tree further behind.";
  return <section className="glass find-bar trail" aria-label="Further out" data-covers>
    <div className="line trail-head">
      <h3>Further out</h3>
      <span>{at > 0 && `${at} ${at === 1 ? "step" : "steps"} out, `}{size}</span>
      <button onClick={further.close}>Done</button>
    </div>
    {last > 0 && <div className="trail-way">
      <input type="range" min={0} max={last} value={at} aria-label="How far from the tree you left"
        aria-valuetext={at ? `${at} steps out` : "The tree you left"} onChange={event => further.to(event.currentTarget.valueAsNumber)}/>
      <div className="line"><span>The tree you left</span><span>Furthest so far</span></div>
    </div>}
    <p role="status">{say}</p>
    <Keeping keep={keep} change={change} off={busy}/>
    <div className="trail-acts">
      <button className={end ? "accent" : ""} disabled={!standing} onClick={further.turn}><Icon name="turn"/>Another direction</button>
      <button className={end ? "" : "accent"} disabled={busy || !standing || !!end} onClick={further.step}>One step further<Icon name="after"/></button>
    </div>
  </section>;
}
