/* The explorer's screens over the Studio's canvas: the sheets, the open find,
 * and the dialogs for claiming a tree and for the ones kept on this device. */

import { useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import { LICENCE } from "../../../library/schema";
import { Icon } from "../Dock";
import { DRAWN_KEYS } from "./address";
import { ClaimDialog, KeptDialog } from "./Claim";
import { knownTree, sameKind, standing, type Find } from "./finds";
import { FindView, StillFind, type Named } from "./FindView";
import { useFurther } from "./further";
import { fromKept, isKept } from "./kept";
import { card, dataUrl, whole } from "./picture";
import { useClaimed, type Explore } from "./session";
import { ReportName } from "../ReportName";
import { reportable, type NamedTree } from "../report-name";
import { photograph, useEdits } from "./edits";
import { useFlight } from "./flight";
import { Opening } from "./Opening";
import { useGallery } from "./gallery";
import { Sheet } from "./TreeSheet";
import { inOrder, type Tile } from "./sources";
import { TrailBar } from "./Trail";
import type { Around } from "./views";

export interface ScreensProps {
  explore: Explore;
  phone: boolean;
  panel: boolean;
  tools: HTMLElement | null;
  closeMenu(): void;
  params: GrowerParams;
  /** The tree on the canvas is the one asked for. */
  standing: boolean;
  failed: boolean;
  doing: string | null;
  height: number | null;
  buildMs: number;
  stage(): Stage | null;
  canvas(): HTMLCanvasElement | null;
  /** Puts a find on the canvas; `beside` where it takes the last one's place. */
  show(find: Find, beside?: boolean, at?: { seed: number; age: number }): void;
  /** The tree on the canvas is this one now, by its name in the library. */
  adopt(params: GrowerParams): void;
  browse(): void;
  mix(): void;
  pair(first: Find, second: Find): void;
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
  const { place, view, find, keep } = explore;
  const gallery = useGallery(explore, p.still);
  const sheet = useEdits(p, gallery.cards);
  const open = place === "find" && find !== null;
  // A cold click can beat both the recipe file and the engine. Start from
  // the photograph then, too, and let Back cancel that particular request.
  const [waiting, wait] = useState<Tile | null>(null);
  const request = useRef(0);
  const cancel = () => { request.current++; wait(null); };
  useEffect(() => { cancel(); loadingPick(false); }, [place, view, explore.catalogue]);
  const [picking, pick] = useState<Find | null | false>(false);
  const [loading, loadingPick] = useState(false);
  const stop = () => { cancel(); pick(false); loadingPick(false); };
  useEffect(() => { if (place !== "sheet") stop(); }, [place]);
  const choose = async (tile: Tile) => {
    if (picking !== false) {
      const id = ++request.current;
      loadingPick(true);
      const next = await explore.load(tile);
      if (id !== request.current) return;
      loadingPick(false);
      if (!next) return;
      if (!picking || picking.key === next.key) return pick(picking ? null : next);
      p.pair(picking, next);
      return stop();
    }
    if (view.kind === "like" && tile.place === 0) return back();
    const id = ++request.current;
    const frame = requestAnimationFrame(() => { if (id === request.current) wait(tile); });
    const next = await explore.load(tile);
    cancelAnimationFrame(frame);
    if (id !== request.current) return;
    wait(null);
    if (next) p.show(next);
  };
  const start = useFlight(waiting ? "find" : place, waiting?.key ?? find?.key, p.failed || p.still);
  const stageWindow = p.canvas()?.parentElement;
  // The tree its dialog was opened for, whatever the canvas shows since.
  const [claiming, claim] = useState<GrowerParams | null>(null);
  /** Counts the times a tree was left, for what still waits for a picture of it. */
  const visit = useRef(0);
  useEffect(() => { if (!open) { claim(null); visit.current++; } }, [open]);
  const live = useRef(params);
  live.current = params;
  const named = useMemo(() => open ? nameOf(params) : null, [open, params.family, params.library]);
  const [claimed, again] = useClaimed(params, open && !named);
  const shown = reportable(params.library, open, claimed, named);
  // The tree whose name is being reported, whatever the canvas shows since.
  const [reported, report] = useState<NamedTree | null>(null);
  const row = inOrder(sheet.tiles.filter(Boolean)).filter(tile => !tile.note), at = row.findIndex(tile => (tile.find?.key ?? tile.key) === find?.key);
  const beside = (tile?: Tile) => at < 0 || !tile ? undefined
    : () => { void explore.load(tile).then(next => next && p.show(next, true)); };
  const source = p.tools && (find && sameKind(params, find.params) ? find : standing(null, params));
  const saved = source && source !== find ? source.params : params;
  const kept = !!source && isKept(explore.kept, saved);
  const picture = () => {
    const stage = p.stage(), canvas = p.canvas();
    return stage && canvas ? card(stage, canvas) : Promise.reject(Error("The picture could not be made."));
  };
  const keepTree = async () => {
    if (!source) return;
    try { explore.keepIt(source, saved, kept ? null : await dataUrl(await picture())); }
    catch (error) { explore.setTrouble((error as Error).message); }
  };

  /* While one goes further out, what stood before fades into what stands next. */
  const [veil, setVeil] = useState<string>();
  const turn = useRef(0);
  const further = useFurther({ trail: explore.trail, find: open ? find : null, params, keep, async show(next) {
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
    const stage = p.stage(), root = p.canvas()?.closest("main");
    const of = stage && root && (!now.picture || now.picture.startsWith("blob:"))
      ? { ...now, picture: await photograph(stage, root).catch(() => undefined) } : now;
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
  /** The picture there is of this very tree, kept or of the opening sheet: a link may ask for another seed or age. */
  const pictured = () => {
    const now = (one: { seed: number; age: number }) => one.seed === params.seed && one.age === params.family.age;
    return explore.kept.find(one => one.key === find?.key && now(one))?.picture
      ?? (find && now({ seed: find.params.seed, age: find.params.family.age }) ? find.picture : undefined);
  };

  return <>
    <div style={{ display: "contents" }} onClickCapture={e => {
      const card = (e.target as Element).closest<HTMLButtonElement>("button.tile");
      if (card && picking === false) start(card);
    }}>
    {!explore.asked && <Sheet view={view} sheet={sheet} hidden={place !== "sheet" || !!waiting} turn={explore.turn}
      gallery={gallery} filter={explore.catalogue}
      filterBy={value => {
        if (value === explore.catalogue) return;
        p.going();
        gallery.setSearch("");
        if (value === "claimed") explore.toAll(null);
        explore.setCatalogue(value);
      }}
      still={p.still && "Open a picture or browse known trees. Growing and editing need a browser with WebGPU."} trouble={place === "sheet" ? explore.trouble : ""}
      pairing={!p.still && picking === false && <button className="mix-two" onClick={() => pick(null)}><Icon name="mix"/>Mix two trees</button>}
      picking={picking !== false && <div className="picking glass">
        {picking?.picture && <img src={picking.picture} alt=""/>}
        <div role="status">
          {picking && <strong>{nameOf(picking.params)?.name ?? picking.params.library?.name ?? "Your first tree"}</strong>}
          {loading ? "Opening…" : picking ? "Pick another tree to mix with it." : "Pick your first tree."}
        </div>
        <button onClick={stop}>Cancel</button>
      </div>}
      open={choose}
      back={back} choose={mood => { p.going(); explore.toAll(mood); }}
      keep={next => explore.like((view as Around).of, next, (view as Around).back)}/>}
    </div>
    {waiting && <>
      {stageWindow && waiting.picture && createPortal(<Opening src={waiting.picture}/>, stageWindow)}
      <div className="find-top" data-covers>
        <button className="glass" onClick={cancel}>Back</button>
        <div className="find-name"><p role="status">Opening this tree…</p></div>
      </div>
    </>}
    {p.still && !explore.asked && place === "find" && <StillFind picture={pictured()} back={p.toSheet}/>}
    {explore.asked?.key && DRAWN_KEYS.includes(explore.asked.key) && explore.asked.age === null && explore.asked.seed === null &&
      <Opening src={"/finds/" + explore.asked.key + ".webp"}/>}
    {(explore.asked || !p.still && place === "find" && !find) && <p className="find-wait" role="status">Looking for that tree…</p>}
    {p.tools && createPortal(<>
      {!open && explore.trouble && <p className="keep-trouble" role="alert">{explore.trouble}</p>}
      <button aria-pressed={kept} disabled={!p.standing} onClick={() => void keepTree()}>
        <Icon name="keep"/>{kept ? "Kept" : "Keep it"}</button>
      {open && <>
        {!named && claimed === "unknown" && <p>Library unavailable</p>}
        {!named && typeof claimed !== "object" && <button disabled={!p.standing} onClick={() => { p.closeMenu(); claim(params); }}>
          <Icon name="flag"/>Claim this tree</button>}
        <button disabled={!p.standing} onClick={() => { p.closeMenu(); further.open(); }}><Icon name="far"/>Further out</button>
        <button disabled={!p.standing} onClick={() => { p.closeMenu(); void around(of => explore.beside(of, view)); }}>
          <Icon name="sides"/>Ages and siblings</button>
      </>}
      {shown && <button className="report-open" onClick={() => report(shown)}>Report this name</button>}
    </>, p.tools)}
    {open && !p.still && <FindView window={stageWindow} key={find.key} phone={p.phone} picture={veil ? undefined : pictured()} veil={veil} standing={p.standing} doing={p.doing} height={p.height}
      age={params.family.age} claimed={claimed} named={named} moved={!!find.moved} trouble={explore.trouble}
      step={{ before: beside(row[at - 1]), after: beside(row[at + 1]) }}
      mix={p.mix}
      like={() => void around(of => explore.like(of, keep, view))}
      trail={further.trail && (size => <TrailBar further={further} keep={keep} change={explore.setKeep} size={size} standing={p.standing}/>)}/>}
    {open && claiming && <ClaimDialog params={claiming} buildMs={p.buildMs} close={() => claim(null)} taken={again} browse={p.browse}
      picture={picture} claimed={({ id, name, author, at }, { notes, sources, citations }) => live.current === claiming && p.adopt({
        ...params, preset: toFamily(params), library: { id, name, author, licence: LICENCE, provenance: { notes, sources, citations }, found: at },
      })}/>}
    {reported && <ReportName tree={reported} close={() => report(null)}/>}
    {explore.keptOpen && <KeptDialog kept={explore.kept} close={() => explore.showKept(false)} open={one => p.show(fromKept(one), false, one)}
      drop={one => { const find = fromKept(one); explore.keepIt(find, { ...find.params, seed: one.seed }, null); }}/>}
  </>;
}
