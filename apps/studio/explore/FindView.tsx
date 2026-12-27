import { useEffect, useState } from "react";
import { AgeNumber, AgeSlider, Icon } from "../Dock";
import { day, type Claimed, type Kin } from "./session";

export interface FindViewProps {
  phone: boolean;
  /** The picture it was opened by, shown until the tree itself stands. */
  picture?: string;
  standing: boolean;
  doing: string | null;
  height: number | null;
  age: number;
  setAge(age: number, mode?: "push" | "replace"): void;
  claimed: Claimed;
  kin: Kin | null;
  moved: boolean;
  kept: boolean;
  trouble: string;
  back(): void;
  step: { before?(): void; after?(): void };
  closer(near: boolean): void;
  reseed(): void;
  keep(): void;
  claim(): void;
  /** The Studio's own tools, for going on from this tree by hand. */
  shape(): void;
}

/** One find over the whole screen: what is known of it, and what one can do. */
export function FindView(p: FindViewProps) {
  const [near, setNear] = useState(false);
  // Its picture stands in until the tree has stood once; a year more or less never brings it back.
  const [stood, stand] = useState(false);
  useEffect(() => { if (p.standing) stand(true); else setNear(false); }, [p.standing]);
  const claim = typeof p.claimed === "object" ? p.claimed : null;
  const free = p.claimed === "nobody";
  const size = p.doing ?? `${p.age} ${p.age === 1 ? "year" : "years"} old${p.height ? `, ${p.height < 10 ? p.height.toFixed(1) : Math.round(p.height)} m tall` : ""}`;
  const name = claim?.name ?? (free ? "No name yet" : "A tree on its own");
  const by = claim && `Found by ${claim.author}, ${day(claim.at)}`;
  const kin = p.kin && `Nearest known tree by shape: ${p.kin.shape}. By leaf: ${p.kin.leaf}.`;
  const close = () => { p.closer(!near); setNear(!near); };
  const main = claim ? <button className="accent claim" onClick={p.shape}><Icon name="grow"/>Go on from it</button>
    : <button className="accent claim" disabled={!p.standing || p.claimed === null} onClick={p.claim}><Icon name="flag"/>Claim this tree</button>;
  return <>
    {!stood && p.picture && <img className="find-picture" src={p.picture} alt=""/>}
    <div className="find-top" data-covers>
      <button className="glass round-end" aria-label="All trees" onClick={p.back}><Icon name="back"/><span>All trees</span></button>
      <div className="find-name">
        <h2>{name}</h2>
        {by && <p className="by"><span>{by}.</span> <span>A find, not a species.</span></p>}
        <p role="status">{size}{free && !p.phone && !p.doing && ". Nobody has claimed it yet."}</p>
        {!p.phone && kin && <p>{kin}</p>}
        {p.claimed === "unknown" && <p>The library does not answer, so its name, if it has one, is not known.</p>}
        {p.trouble && <p className="moved" role="alert">{p.trouble}</p>}
        {p.moved && <p className="moved">The known trees have changed since this link was made, so this may be another tree.</p>}
      </div>
      <button className="glass round-end closer" aria-label={near ? "Whole tree" : "Closer"} disabled={!p.standing} onClick={close}>
        <Icon name={near ? "frame" : "closer"}/><span>{near ? "Whole tree" : "Closer"}</span></button>
    </div>
    {!p.phone && <>
      {p.step.before && <button className="glass step before" aria-label="The tree before" onClick={p.step.before}><Icon name="before"/></button>}
      {p.step.after && <button className="glass step after" aria-label="The next tree" onClick={p.step.after}><Icon name="after"/></button>}
    </>}
    <section className="glass find-bar" aria-label="This tree" data-covers>
      {p.phone && kin && <p className="find-kin">{kin}</p>}
      <div className="find-age"><div className="line"><AgeNumber age={p.age} onChange={p.setAge}/></div><AgeSlider age={p.age} onChange={p.setAge}/></div>
      <div className="find-acts">
        <button title="Grow it again from another seed" disabled={!p.standing} onClick={p.reseed}><Icon name="dice"/>Another seed</button>
        <button aria-pressed={p.kept} disabled={!p.standing} title={p.kept ? "Kept on this device. Press to let it go." : "Keep it on this device, without publishing it"}
          onClick={p.keep}><Icon name="keep"/>{p.kept ? "Kept" : "Keep it"}</button>
        {!claim && <button title="Change it by hand with the Studio's tools" onClick={p.shape}><Icon name="grow"/>Shape it</button>}
        {main}
      </div>
    </section>
  </>;
}
