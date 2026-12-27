/* The explorer beside the Studio: which of its screens is up, the sheet behind
 * them, the finds kept on this device, and what is known of the open tree. The
 * open tree itself is the Studio's own, so everything the Studio does with a
 * tree it does with a find. */

import { useCallback, useEffect, useRef, useState, useSyncExternalStore, type RefObject } from "react";
import { wire } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import { randomSeed, type GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import { mark } from "../../../library/claim";
import { GrowthWorkerClient } from "../growth-client";
import type { ExploreRoute, StudioRoute } from "../router";
import { findOf, opening, type Find } from "./finds";
import { keep, keeper, keptFinds, type Kept } from "./kept";
import { glance, nearestShape } from "./looks";
import { createSheets, hands, type Tile } from "./sheet";
import { leafOf } from "./space";

/** The sheet, an open find, or the Studio with the known trees. */
export type Place = "sheet" | "find" | "known";

export function useExplore({ route, stage, canvas, ready, small }: {
  route: StudioRoute; stage: RefObject<Stage | null>; canvas: RefObject<HTMLCanvasElement | null>; ready: boolean; small: boolean;
}) {
  const [place, setPlace] = useState<Place>(route.mode !== "explore" ? "known" : route.key ? "find" : "sheet");
  const [find, setFind] = useState<Find | null>(null);
  /** A find an address asks for, until its recipe is here. */
  const [asked, ask] = useState<ExploreRoute | null>(route.mode === "explore" && route.key ? route : null);
  const [trouble, setTrouble] = useState("");
  const [keptOpen, showKept] = useState(false);
  const [sheets] = useState(() => createSheets({
    stage: () => stage.current, canvas: () => canvas.current, from: randomSeed(),
    hands: hands(navigator.hardwareConcurrency || 4, small),
  }));
  const sheet = useSyncExternalStore(sheets.subscribe, sheets.state);
  const [kept, setKept] = useState<Kept[]>(() => keptFinds(keeper()));

  // The sheet grows only while somebody looks at it.
  useEffect(() => {
    if (place !== "sheet" || !ready) return;
    const pace = () => document.hidden ? sheets.pause() : sheets.resume();
    pace();
    document.addEventListener("visibilitychange", pace);
    return () => { document.removeEventListener("visibilitychange", pace); sheets.pause(); };
  }, [place, ready, sheets]);

  const open = useCallback((next: Find) => { setTrouble(""); ask(null); setFind(next); setPlace("find"); }, []);
  const request = useCallback((next: ExploreRoute) => { setTrouble(""); setFind(null); ask(next); setPlace("find"); }, []);
  const toSheet = useCallback(() => { setTrouble(""); ask(null); setPlace("sheet"); }, []);
  /** To the Studio, with the find its tree is, where that is not the open one. */
  const leave = useCallback((back?: Find | null) => { setTrouble(""); ask(null); setPlace("known"); if (back !== undefined) setFind(back); }, []);

  /** The find of a tile: one grown here is at hand, one of the opening sheet is read. */
  const load = useCallback(async (tile: Tile): Promise<Find | null> => {
    try { return tile.find ?? { ...await findOf(tile.key), picture: tile.picture }; }
    catch (error) { setTrouble((error as Error).message); return null; }
  }, []);

  const keepIt = useCallback((find: Find, params: GrowerParams, picture: string | null) => {
    try { setKept(keep(keeper(), find, params, picture)); return true; }
    catch (error) { setTrouble((error as Error).message); return false; }
  }, []);

  return { place, find, asked, sheet, turn: sheets.turn, kept, keepIt, keptOpen, showKept, trouble, setTrouble, open, request, toSheet, leave, load };
}
export type Explore = ReturnType<typeof useExplore>;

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
        at = glance(family, await meter.measure(wire(own ? own.params.family : family)));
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
