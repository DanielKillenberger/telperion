import { useEffect, useState, type ReactNode } from "react";
import { AgeNumber, AgeSlider, Icon } from "../Dock";
import { day, type Claimed, type Kin } from "./session";
import { years } from "./sources";

/** What a tree is called where it is no find: a known tree, or one of the library. */
export interface Named { name: string; by?: string }

export interface FindViewProps {
  phone: boolean;
  /** The picture it was opened by, shown until the tree itself stands. */
  picture?: string;
  /** What stood here before it, which fades into this tree once it stands. */
  veil?: string;
  standing: boolean;
  doing: string | null;
  height: number | null;
  age: number;
  setAge(age: number, mode?: "push" | "replace"): void;
  claimed: Claimed;
  named: Named | null;
  kin: Kin | null;
  moved: boolean;
  kept: boolean;
  trouble: string;
  /** Where Back leads, in words. */
  from: string;
  back(): void;
  step: { before?(): void; after?(): void };
  closer(near: boolean): void;
  /** Going on from it: small steps, one direction, its other ages and seeds. */
  like(): void;
  further(): void;
  beside(): void;
  /** The way further out, in place of the bar while one is on it. */
  trail: ((size: string) => ReactNode) | null;
  keep(): void;
  claim(): void;
  /** The Studio's own tools, for going on from this tree by hand. */
  shape(): void;
}

/** A find where the browser can grow none: its picture, and why it is only that. */
export function StillFind({ picture, back }: { picture?: string; back(): void }) {
  return <>
    {picture && <img className="find-picture still" src={picture} alt=""/>}
    <div className="find-top find-still">
      <button className="glass round-end" aria-label="All trees" onClick={back}><Icon name="back"/><span>All trees</span></button>
      <div className="find-name"><p role="status">This browser cannot grow this tree: that needs WebGPU, which a current Chrome, Edge or Safari has.</p></div>
    </div>
  </>;
}

/** One find over the whole screen: what is known of it, and what one can do. */
export function FindView(p: FindViewProps) {
  const [near, setNear] = useState(false);
  // Its picture stands in until the tree has stood once; a year more or less never brings it back.
  const [stood, stand] = useState(false);
  useEffect(() => { if (p.standing) stand(true); else setNear(false); }, [p.standing]);
  const claim = typeof p.claimed === "object" ? p.claimed : null;
  const free = !p.named && p.claimed === "nobody";
  const size = p.doing ?? `${years(p.age)} old${p.height ? `, ${p.height < 10 ? p.height.toFixed(1) : Math.round(p.height)} m tall` : ""}`;
  const name = claim?.name ?? p.named?.name ?? (free ? "No name yet" : "A tree on its own");
  const by = claim && `Found by ${claim.author}, ${day(claim.at)}`;
  const kin = !p.named && p.kin && `Nearest known tree by shape: ${p.kin.shape}. By leaf: ${p.kin.leaf}.`;
  const close = () => { p.closer(!near); setNear(!near); };
  const main = claim || p.named ? <button className="accent claim" onClick={p.shape}><Icon name="grow"/>Shape it further</button>
    : <button className="accent claim" disabled={!p.standing || p.claimed === null} onClick={p.claim}><Icon name="flag"/>Claim this tree</button>;
  return <>
    {!stood && p.picture && <img className="find-picture" src={p.picture} alt=""/>}
    {p.veil && <img className="find-picture veil" data-gone={stood || undefined} src={p.veil} alt=""/>}
    <div className="find-top" data-covers>
      <button className="glass round-end" aria-label={p.from} onClick={p.back}><Icon name="back"/><span>{p.from}</span></button>
      <div className="find-name">
        <h2>{name}</h2>
        {by && <p className="by"><span>{by}.</span> <span>A find, not a species.</span></p>}
        {p.named?.by && <p>By {p.named.by}.</p>}
        <p role="status">{size}{free && !p.phone && !p.doing && ". Nobody has claimed it yet."}</p>
        {!p.phone && kin && <p>{kin}</p>}
        {!p.named && p.claimed === "unknown" && <p>The library does not answer, so its name, if it has one, is not known.</p>}
        {p.trouble && <p className="moved" role="alert">{p.trouble}</p>}
        {p.moved && <p className="moved">The known trees have changed since this link was made, so this may be another tree.</p>}
      </div>
      <button className="glass round-end closer" aria-label={near ? "Whole tree" : "Closer"} disabled={!p.standing} onClick={close}>
        <Icon name={near ? "frame" : "closer"}/><span>{near ? "Whole tree" : "Closer"}</span></button>
    </div>
    {!p.phone && !p.trail && <>
      {p.step.before && <button className="glass step before" aria-label="The tree before" onClick={p.step.before}><Icon name="before"/></button>}
      {p.step.after && <button className="glass step after" aria-label="The next tree" onClick={p.step.after}><Icon name="after"/></button>}
    </>}
    {p.trail ? p.trail(size) : <section className="glass find-bar" aria-label="This tree" data-covers>
      {p.phone && kin && <p className="find-kin">{kin}</p>}
      <div className="find-on">
        <button disabled={!p.standing} title="Small steps away from it, in many directions" onClick={p.like}><Icon name="like"/>More like this</button>
        <button disabled={!p.standing} title="On and on in one direction" onClick={p.further}><Icon name="far"/>Further out</button>
        <button disabled={!p.standing} title="The same tree at other ages and from other seeds" aria-label="Ages and siblings"
          onClick={p.beside}><Icon name="sides"/>{p.phone ? "Siblings" : "Ages and siblings"}</button>
      </div>
      <div className="find-age"><div className="line"><AgeNumber age={p.age} onChange={p.setAge}/></div><AgeSlider age={p.age} onChange={p.setAge}/></div>
      <div className="find-acts">
        <button aria-pressed={p.kept} disabled={!p.standing} title={p.kept ? "Kept on this device. Press to let it go." : "Keep it on this device, without publishing it"}
          onClick={p.keep}><Icon name="keep"/>{p.kept ? "Kept" : "Keep it"}</button>
        {!claim && !p.named && <button title="Change it by hand with the Studio's tools" onClick={p.shape}><Icon name="grow"/>Shape it</button>}
        {main}
      </div>
    </section>}
  </>;
}
