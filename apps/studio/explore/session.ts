/* The explorer beside the Studio: which of its screens is up, the sheet behind
 * them, the finds kept on this device, and what is known of the open tree. The
 * open tree itself is the Studio's own, so everything the Studio does with a
 * tree it does with a find. */

import { useCallback, useEffect, useRef, useState, useSyncExternalStore, type RefObject } from "react";
import { wire } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import { mark } from "../../../library/claim";
import { GrowthWorkerClient } from "../growth-client";
import { SHEET_ROUTE, type ExploreRoute, type StudioRoute } from "../router";
import { findOf, opening, type Find } from "./finds";
import { keep as keep_, keeper, keptFinds, type Kept } from "./kept";
import { glance, nearestShape } from "./looks";
import { moodOf, type Mood } from "./moods";
import { hands } from "./sheet";
import type { Tile } from "./sources";
import { leafOf } from "./space";
import type { Keep } from "./steps";
import { createViews, type View } from "./views";

/** The sheet, an open find, or the Studio with the known trees. */
export type Place = "sheet" | "find" | "known";

export function useExplore({ route, stage, canvas, ready, small }: {
  route: StudioRoute; stage: RefObject<Stage | null>; canvas: RefObject<HTMLCanvasElement | null>; ready: boolean; small: boolean;
}) {
  const start = route.mode === "explore" ? route : null;
  const [catalogue, setCatalogue] = useState(start?.catalogue);
  const [place, setPlace] = useState<Place>(!start ? "known" : start.key && !start.view ? "find" : "sheet");
  const [find, setFind] = useState<Find | null>(null);
  /** A find an address asks for, until its recipe is here. */
  const [asked, ask] = useState<ExploreRoute | null>(start?.key ? start : null);
  const [trouble, setTrouble] = useState("");
  const [keptOpen, showKept] = useState(false);
  const [views] = useState(() => createViews({
    stage: () => stage.current, canvas: () => canvas.current, hands: hands(navigator.hardwareConcurrency || 4, small),
  }));
  /** The sheet looked at, or the one behind the open tree. */
  const [view, setView] = useState<View>(() => views.all(moodOf(start?.mood ?? null)));
  /** What stays as it is while the rest of the tree changes. */
  const [keep, setKeep] = useState<readonly Keep[]>(start?.keep ?? []);
  const { sheets } = view;
  const sheet = useSyncExternalStore(sheets.subscribe, sheets.state);
  const [kept, setKept] = useState<Kept[]>(() => keptFinds(keeper()));

  // The sheet grows only while somebody looks at it.
  useEffect(() => {
    if ((catalogue === "known" || catalogue === "claimed") && view.kind === "all" || place !== "sheet" || !ready || asked) return;
    let live = true;
    const pace = () => {
      if (document.hidden) return sheets.pause();
      const motion = canvas.current?.parentElement?.getAnimations()[0];
      if (motion) void motion.finished.then(() => { if (live && !document.hidden) sheets.resume(); }, () => {});
      else sheets.resume();
    };
    pace();
    document.addEventListener("visibilitychange", pace);
    return () => { live = false; document.removeEventListener("visibilitychange", pace); sheets.pause(); };
  }, [catalogue, place, ready, sheets, asked]);

  const look = useCallback((next: View) => { setTrouble(""); ask(null); setView(next); setPlace("sheet"); }, []);
  /** What a sheet keeps is what its trees are gone on from with. */
  const holds = (next: View) => { if (next.kind !== "beside") setKeep(next.kind === "like" ? next.keep : []); };
  /** The sheet the open tree leads back to; what is kept of the tree stays kept. */
  const behind = setView;
  const open = useCallback((next: Find) => { setTrouble(""); ask(null); setFind(next); setPlace("find"); }, []);
  /** Back to the sheet the open tree came from. */
  const toSheet = useCallback(() => { setTrouble(""); ask(null); holds(view); setPlace("sheet"); }, [view]);
  /** The endless sheet, or one mood of it. What was kept of a tree is let go with it. */
  const toAll = useCallback((mood: Mood | null) => { setKeep([]); look(views.all(mood)); }, [views, look]);
  const like = useCallback((of: Find, next: readonly Keep[], back: View) => { setKeep(next); look(views.like(of, next, back)); }, [views, look]);
  const beside = useCallback((of: Find, back: View) => look(views.beside(of, back)), [views, look]);

  /** What an address asks for: at once where it is at hand, else as soon as its tree is read. */
  const request = useCallback((next: ExploreRoute) => {
    if (next.key === null) { toAll(moodOf(next.mood)); setCatalogue(next.catalogue); return; }
    const at = next.view && views.known(next.view, next.key, next.keep);
    if (at) { holds(at); return look(at); }
    setTrouble("");
    if (!next.view) setFind(null);
    ask(next);
    setPlace(next.view ? "sheet" : "find");
  }, [views, look, toAll]);
  useEffect(() => {
    if (!asked?.view) return;
    let live = true;
    findOf(asked.key!).then(of => {
      if (live) asked.view === "like" ? like(of, asked.keep, views.all(null)) : beside(of, views.all(null));
    }, (error: Error) => { if (live) { toAll(null); setTrouble(error.message); } });
    return () => { live = false; };
  }, [asked, views, like, beside, toAll]);

  /** To the Studio, with the find its tree is, where that is not the open one. */
  const leave = useCallback((back?: Find | null) => { setTrouble(""); ask(null); setPlace("known"); if (back !== undefined) setFind(back); }, []);

  /** The find of a tile: one grown here is at hand, one of the opening sheet is read. */
  const load = useCallback(async (tile: Tile): Promise<Find | null> => {
    try { return tile.find ?? { ...await findOf(tile.key), picture: tile.picture }; }
    catch (error) { setTrouble((error as Error).message); return null; }
  }, []);

  const keepIt = useCallback((find: Find, params: GrowerParams, picture: string | null) => {
    try { setKept(keep_(keeper(), find, params, picture)); return true; }
    catch (error) { setTrouble((error as Error).message); return false; }
  }, []);

  return { catalogue, setCatalogue, place, view, find, asked, sheet, turn: sheets.turn, keep, setKeep, kept, keepIt, keptOpen, showKept, trouble, setTrouble,
    open, request, toSheet, toAll, like, beside, behind, leave, load };
}
export type Explore = ReturnType<typeof useExplore>;

/** The address of what the explorer shows. */
export function routeOf({ catalogue, place, view, find, asked }: Pick<Explore, "catalogue" | "place" | "view" | "find" | "asked">, params: GrowerParams): ExploreRoute {
  if (asked) return asked;
  if (place === "find") return { ...SHEET_ROUTE, key: find?.key ?? null,
    seed: find && params.seed !== find.params.seed ? params.seed : null,
    age: find && params.family.age !== find.params.family.age ? params.family.age : null };
  if (view.kind === "all") return { ...SHEET_ROUTE, catalogue, mood: view.mood?.id ?? null };
  return { ...SHEET_ROUTE, key: view.of.key, view: view.kind, keep: view.kind === "like" ? view.keep : [] };
}

/** Who claimed a tree, as its card in the library says. */
export interface Claim { id: string; name: string; author: string; at: number }
export type Claimed = Claim | "nobody" | "unknown" | null;

const dated = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "long", year: "numeric" });
export const day = (at: number) => dated.format(at);

/** Whether somebody has claimed this very tree: null until the library answers,
 *  "unknown" where it does not. */
export function useClaimed(params: GrowerParams, on: boolean): [Claimed, () => void] {
  const [claimed, tell] = useState<Claimed>(null);
  const [turn, again] = useState(0);
  const { library, seed } = params;
  // A tree opened from its card needs no asking, unless it grew again from another seed.
  const card = library?.found && seed === params.preset.skeleton.seed ? library : null;
  useEffect(() => {
    tell(null);
    if (!on || card) return;
    const task = new AbortController();
    const timer = setTimeout(async () => {
      try {
        const tag = await mark(toFamily(params));
        const response = await fetch("/api/trees?" + new URLSearchParams({ tag, limit: "1" }), { signal: task.signal });
        const { cards } = await response.json() as { cards: { id: string; common_name: string; author: string; created_at: number }[] };
        if (task.signal.aborted) return;
        if (!response.ok || !Array.isArray(cards)) throw Error();
        const [card] = cards;
        tell(card ? { id: card.id, name: String(card.common_name), author: String(card.author), at: card.created_at } : "nobody");
      } catch { if (!task.signal.aborted) tell("unknown"); }
    }, 250);
    return () => { clearTimeout(timer); task.abort(); };
  }, [params.preset, seed, on, turn, card]);
  return [card ? { id: card.id, name: card.name, author: card.author, at: card.found! } : claimed, useCallback(() => again(n => n + 1), [])];
}

export interface Kin { shape: string; leaf: string }

/** Which known trees the open one is nearest to, in shape and in leaf. The
 *  shape is read from the grown tree: measured once here for a find that came
 *  by its address, and known already for one from a sheet. */
export function useKin(find: Find | null, params: GrowerParams, on: boolean): Kin | null {
  const [kin, tell] = useState<Kin | null>(null);
  const own = find && params.seed === find.params.seed ? find : null;
  const measured = useRef(new WeakMap<Find, NonNullable<Find["glance"]>>());
  useEffect(() => {
    if (!on || !find) return;
    let meter: GrowthWorkerClient | null = null, live = true;
    const read = async () => {
      const family = toFamily(params);
      let at = own?.glance ?? (own && measured.current.get(own));
      if (!at) {
        meter = new GrowthWorkerClient();
        at = glance(family, await meter.glimpse(wire(own ? own.params.family : family)));
        meter.dispose();
        if (own) measured.current.set(own, at);
      }
      const { known } = await opening();
      if (live) tell({ shape: nearestShape(at, known).name, leaf: leafOf(family).name });
    };
    read().catch(() => { if (live) tell(null); });
    return () => { live = false; meter?.dispose(); };
  }, [on, find, own, params.seed]);
  return on ? kin : null;
}
