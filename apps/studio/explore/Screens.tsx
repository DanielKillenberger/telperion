/* The explorer's screens over the Studio's canvas: the sheet, the open find,
 * and the dialogs for claiming a tree and for the ones kept on this device. */

import { useEffect, useRef, useState, type ReactNode } from "react";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import { ClaimDialog, KeptDialog } from "./Claim";
import type { Find } from "./finds";
import { FindView } from "./FindView";
import { fromKept, isKept } from "./kept";
import { card, dataUrl } from "./picture";
import { useClaimed, useKin, type Explore } from "./session";
import { Sheet } from "./Sheet";
import type { Tile } from "./sheet";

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
  reseed(): void;
  /** Puts a find on the canvas; `beside` where it takes the last one's place. */
  show(find: Find, beside?: boolean, at?: { seed: number; age: number }): void;
  /** The tree on the canvas is this one now, by its name in the library. */
  adopt(params: GrowerParams): void;
  shape(): void;
  browse(): void;
  toSheet(): void;
  /** Why this browser can grow no tree. */
  still: ReactNode;
}

export function Screens(p: ScreensProps) {
  const { explore, params } = p;
  const { place, find, sheet } = explore;
  const open = place === "find" && find !== null;
  // The tree its dialog was opened for, whatever the canvas shows since.
  const [claiming, claim] = useState<GrowerParams | null>(null);
  useEffect(() => { if (!open) claim(null); }, [open]);
  const live = useRef(params);
  live.current = params;
  const [claimed, again] = useClaimed(params, open);
  const kin = useKin(find, params, open && p.standing);
  const at = sheet.tiles.findIndex(tile => tile.key === find?.key);
  const beside = (tile?: Tile) => at < 0 || !tile ? undefined
    : () => { void explore.load(tile).then(next => next && p.show(next, true)); };
  const kept = open && isKept(explore.kept, params);
  const picture = () => {
    const stage = p.stage(), canvas = p.canvas();
    return stage && canvas ? card(stage, canvas) : Promise.reject(Error("The picture could not be made."));
  };
  const keep = async () => {
    if (!find) return;
    try { explore.keepIt(find, params, kept ? null : await dataUrl(await picture())); }
    catch (error) { explore.setTrouble((error as Error).message); }
  };

  return <>
    <Sheet sheet={sheet} hidden={place !== "sheet"} turn={explore.turn} still={p.still} trouble={place === "sheet" ? explore.trouble : ""}
      open={tile => { void explore.load(tile).then(next => next && p.show(next)); }}/>
    {place === "find" && !find && <p className="find-wait" role="status">Looking for that tree…</p>}
    {open && <FindView key={find.key} phone={p.phone} picture={find.picture} standing={p.standing} doing={p.doing} height={p.height}
      age={params.family.age} setAge={p.setAge} claimed={claimed} kin={kin} moved={!!find.moved} kept={kept} trouble={explore.trouble}
      back={p.toSheet} step={{ before: beside(sheet.tiles[at - 1]), after: beside(sheet.tiles[at + 1]) }}
      closer={near => { const stage = p.stage(); if (near) stage?.zoom(-6); else stage?.frame(); }}
      reseed={p.reseed} keep={() => void keep()} claim={() => claim(params)} shape={p.shape}/>}
    {open && claiming && <ClaimDialog params={claiming} buildMs={p.buildMs} close={() => claim(null)} taken={again} browse={p.browse}
      picture={picture} claimed={({ id, name, author, at }, { licence, notes, sources, citations }) => live.current === claiming && p.adopt({
        ...params, preset: toFamily(params), library: { id, name, author, licence, provenance: { notes, sources, citations }, found: at },
      })}/>}
    {explore.keptOpen && <KeptDialog kept={explore.kept} close={() => explore.showKept(false)} open={one => p.show(fromKept(one), false, one)}
      drop={one => { const find = fromKept(one); explore.keepIt(find, { ...find.params, seed: one.seed }, null); }}/>}
  </>;
}
