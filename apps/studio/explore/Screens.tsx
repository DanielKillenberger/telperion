/* The explorer's screens over the Studio's canvas: the sheets, the open find,
 * and the dialogs for claiming a tree and for the ones kept on this device. */

import { useEffect, useMemo, useRef, useState } from "react";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import { LICENCE } from "../../../library/schema";
import { ClaimDialog, KeptDialog } from "./Claim";
import { knownTree, sameKind, standing, type Find } from "./finds";
import { FindView, StillFind, type Named } from "./FindView";
import { useFurther } from "./further";
import { fromKept, isKept } from "./kept";
import { card, dataUrl, whole } from "./picture";
import { useClaimed, useKin, type Explore } from "./session";
import { Sheet } from "./Sheet";
import { inOrder, type Tile } from "./sources";
import { TrailBar } from "./Trail";
import type { Around } from "./views";

export interface ScreensProps {
  explore: Explore;
  phone: boolean;
  params: GrowerParams;
  /** The tree on the canvas is the one asked for. */
  standing: boolean;
  doing: string | null;
  height: number | null;
  buildMs: number;
  stage(): Stage | null;
  canvas(): HTMLCanvasElement | null;
  setAge(age: number, mode?: "push" | "replace"): void;
  /** Puts a find on the canvas; `beside` where it takes the last one's place. */
  show(find: Find, beside?: boolean, at?: { seed: number; age: number }): void;
  /** The tree on the canvas is this one now, by its name in the library. */
  adopt(params: GrowerParams): void;
  shape(): void;
  browse(): void;
  toSheet(): void;
  /** Said before a step the browser's Back undoes. */
  going(): void;
  /** This browser can grow no tree. */
  still: boolean;
}

/** The name of a tree that is nobody's find: a known one, or one of the library that is no find. */
function nameOf(params: GrowerParams): Named | null {
  const { library } = params;
  if (library?.found) return null;
  if (library && sameKind(params, { ...params, family: params.preset })) return { name: library.name, by: library.author };
  const known = knownTree(params);
  return known ? { name: known.name } : null;
}

export function Screens(p: ScreensProps) {
  const { explore, params } = p;
  const { place, view, find, sheet, keep } = explore;
  const open = place === "find" && find !== null;
  // The tree its dialog was opened for, whatever the canvas shows since.
  const [claiming, claim] = useState<GrowerParams | null>(null);
  /** Counts the times a tree was left, for what still waits for a picture of it. */
  const visit = useRef(0);
  useEffect(() => { if (!open) { claim(null); visit.current++; } }, [open]);
  const live = useRef(params);
  live.current = params;
  const named = useMemo(() => open ? nameOf(params) : null, [open, params.family, params.library]);
  const [claimed, again] = useClaimed(params, open && !named);
  const kin = useKin(find, params, open && p.standing);
  const row = inOrder(sheet.tiles).filter(tile => !tile.note), at = row.findIndex(tile => tile.key === find?.key);
  const beside = (tile?: Tile) => at < 0 || !tile ? undefined
    : () => { void explore.load(tile).then(next => next && p.show(next, true)); };
  const kept = open && isKept(explore.kept, params);
  const picture = () => {
    const stage = p.stage(), canvas = p.canvas();
    return stage && canvas ? card(stage, canvas) : Promise.reject(Error("The picture could not be made."));
  };
  const keepTree = async () => {
    if (!find) return;
    try { explore.keepIt(find, params, kept ? null : await dataUrl(await picture())); }
    catch (error) { explore.setTrouble((error as Error).message); }
  };

  /* While one goes further out, what stood before fades into what stands next. */
  const [veil, setVeil] = useState<string>();
  const turn = useRef(0);
  const further = useFurther({ find: open ? find : null, params, keep, async show(next) {
    const stage = p.stage(), own = ++turn.current;
    const picture = stage && p.standing ? await whole(stage).catch(() => undefined) : undefined;
    // One went elsewhere while the picture was taken.
    if (turn.current !== own) { if (picture) URL.revokeObjectURL(picture); return; }
    setVeil(picture);
    p.show(next);
  } });
  const going = further.trail !== null;
  useEffect(() => { if (!going) { turn.current++; setVeil(undefined); } }, [going]);
  useEffect(() => () => { if (veil) URL.revokeObjectURL(veil); }, [veil]);

  /** Opens a sheet around the open tree, whose picture stands in its first place. A
   *  sheet takes its own pictures with it when it goes, so this one is a copy. */
  const around = async (go: (of: Find) => void) => {
    const now = standing(find, params), own = visit.current;
    const of = now.picture && !now.picture.startsWith("blob:") ? now : { ...now, picture: await picture().then(dataUrl).catch(() => undefined) };
    if (live.current !== params || visit.current !== own) return;
    p.going();
    go(of);
  };
  /** From such a sheet back to its tree, and to the sheet that one came from. */
  const back = () => {
    const { of, back } = view as Around;
    explore.behind(back);
    p.show(of);
  };
  const from = view.kind === "like" ? "More like this" : view.kind === "beside" ? "Side by side" : view.mood?.name ?? "All trees";

  /** The picture there is of this very tree, kept or of the opening sheet: a link may ask for another seed or age. */
  const pictured = () => {
    const now = (one: { seed: number; age: number }) => one.seed === params.seed && one.age === params.family.age;
    return explore.kept.find(one => one.key === find?.key && now(one))?.picture
      ?? (find && now({ seed: find.params.seed, age: find.params.family.age }) ? find.picture : undefined);
  };

  return <>
    {!explore.asked && <Sheet view={view} sheet={sheet} hidden={place !== "sheet"} turn={explore.turn}
      still={p.still && "This browser cannot grow new trees: that needs WebGPU. These are pictures of trees grown before."} trouble={place === "sheet" ? explore.trouble : ""}
      open={tile => { if (view.kind === "like" && tile.place === 0) back(); else void explore.load(tile).then(next => next && p.show(next)); }}
      back={back} choose={mood => { p.going(); explore.toAll(mood); }}
      keep={next => explore.like((view as Around).of, next, (view as Around).back)}/>}
    {p.still && !explore.asked && place === "find" && <StillFind picture={pictured()} back={p.toSheet}/>}
    {(explore.asked || !p.still && place === "find" && !find) && <p className="find-wait" role="status">Looking for that tree…</p>}
    {open && !p.still && <FindView key={find.key} phone={p.phone} picture={veil ? undefined : find.picture} veil={veil} standing={p.standing} doing={p.doing} height={p.height}
      age={params.family.age} setAge={p.setAge} claimed={claimed} named={named} kin={kin} moved={!!find.moved} kept={kept} trouble={explore.trouble}
      from={from} back={p.toSheet} step={{ before: beside(row[at - 1]), after: beside(row[at + 1]) }}
      closer={near => { const stage = p.stage(); if (near) stage?.zoom(-6); else stage?.frame(); }}
      like={() => void around(of => explore.like(of, keep, view))} beside={() => void around(of => explore.beside(of, view))} further={further.open}
      trail={further.trail && (size => <TrailBar further={further} keep={keep} change={explore.setKeep} size={size} standing={p.standing}/>)}
      keep={() => void keepTree()} claim={() => claim(params)} shape={p.shape}/>}
    {open && claiming && <ClaimDialog params={claiming} buildMs={p.buildMs} close={() => claim(null)} taken={again} browse={p.browse}
      picture={picture} claimed={({ id, name, author, at }, { notes, sources, citations }) => live.current === claiming && p.adopt({
        ...params, preset: toFamily(params), library: { id, name, author, licence: LICENCE, provenance: { notes, sources, citations }, found: at },
      })}/>}
    {explore.keptOpen && <KeptDialog kept={explore.kept} close={() => explore.showKept(false)} open={one => p.show(fromKept(one), false, one)}
      drop={one => { const find = fromKept(one); explore.keepIt(find, { ...find.params, seed: one.seed }, null); }}/>}
  </>;
}
