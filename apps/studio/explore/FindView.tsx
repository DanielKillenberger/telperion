import { useEffect, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { Opening } from "./Opening";
import { Icon } from "../Dock";
import { day, type Claimed } from "./session";
import { sizeOf } from "./sources";

/** What a tree is called where it is no find: a known tree, or one of the library. */
export interface Named { name: string; by?: string }

export interface FindViewProps {
  phone: boolean;
  /** The picture it was opened by, shown until the tree itself stands. */
  window?: HTMLElement | null;
  picture?: string;
  /** What stood here before it, which fades into this tree once it stands. */
  veil?: string;
  standing: boolean;
  doing: string | null;
  height: number | null;
  age: number;
  claimed: Claimed;
  named: Named | null;
  moved: boolean;
  trouble: string;
  step: { before?(): void; after?(): void };
  /** Going on from it: small steps, one direction, its other ages and seeds. */
  like(): void;
  mix(): void;
  /** The way further out, in place of the bar while one is on it. */
  trail: ((size: string) => ReactNode) | null;
}

/** A find where the browser can grow none: its picture, and why it is only that. */
export function StillFind({ picture, back }: { picture?: string; back(): void }) {
  return <>
    {picture ? <img className="find-picture still" src={picture} alt="Tree preview"/> : <div className="starting">No preview is available for this tree.</div>}
    <div className="find-top find-still">
      <button className="glass round-end" aria-label="All trees" onClick={back}><Icon name="back"/><span>All trees</span></button>
      <div className="find-name"><p role="status">This is a still picture. Growing and editing need a browser with WebGPU.</p></div>
    </div>
  </>;
}

/** One find over the whole screen: what is known of it, and what one can do. */
export function FindView(p: FindViewProps) {
  // Its picture stands in until the tree has stood once; a year more or less never brings it back.
  const [stood, stand] = useState(false);
  useEffect(() => { if (p.standing) stand(true); }, [p.standing]);
  const claim = typeof p.claimed === "object" ? p.claimed : null;
  const size = p.doing ?? sizeOf(p.age, p.height);
  const name = claim?.name ?? p.named?.name ?? "Unnamed tree";
  const by = claim && `Found by ${claim.author}, ${day(claim.at)}`;
  return <>
    {p.picture && p.window && createPortal(<Opening gone={stood} src={p.picture}/>, p.window)}
    {p.veil && <img className="find-picture veil" data-gone={stood || undefined} src={p.veil} alt=""/>}
    <div className="find-top" data-covers>
      <div className="find-name">
        <h2>{name}</h2>
        {by && <p className="by"><span>{by}.</span> <span>A find, not a species.</span></p>}
        {p.named?.by && <p>By {p.named.by}.</p>}
        <p role="status">{size}</p>

        {p.trouble && <p className="moved" role="alert">{p.trouble}</p>}
        {p.moved && <p className="moved">The known trees have changed since this link was made, so this may be another tree.</p>}
      </div>
    </div>
    {!p.phone && !p.trail && <>
      {p.step.before && <button className="glass step before" aria-label="The tree before" onClick={p.step.before}><Icon name="before"/></button>}
      {p.step.after && <button className="glass step after" aria-label="The next tree" onClick={p.step.after}><Icon name="after"/></button>}
    </>}
    {p.trail ? p.trail(size) : <section data-covers className="walk" aria-label="This tree">
      <button className="glass mix-open" disabled={!p.standing} onClick={p.mix}><Icon name="mix"/>Mix</button>
      <button className="glass" disabled={!p.standing} onClick={p.like} aria-label="More like this"><Icon name="like"/>{p.phone ? "Similar" : "More like this"}</button>
    </section>}
  </>;
}
