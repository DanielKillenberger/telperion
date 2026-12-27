/* Further out: from the open tree in one direction, step after step, for as
 * long as what grows is a tree. Odd and ugly trees are kept without a word;
 * the walk ends only where nothing can be grown or where it is no tree. */

import { useCallback, useEffect, useRef, useState, type Dispatch, type SetStateAction } from "react";
import { suspendJob } from "../../site/page-active";
import { wire } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import { randomSeed, type GrowerParams } from "@telperion/render/params";
import { GrowthRefused, GrowthWorkerClient } from "../growth-client";
import { farStep, on } from "./address";
import { sameKind, standing, type Find } from "./finds";
import { stands, type Metrics } from "./stands";
import { canStep, far, STEP, type Keep } from "./steps";

/** Why a direction ends: the generator refuses, no tree grows, or every row
 *  stands at its bound already. */
export type End = "refused" | "no tree" | "nothing changes";
/** A tree's measures, or the generator's words where it refuses. A worker that
 *  fails says nothing of the tree, and throws. However long one takes, it is waited for. */
export type Grow = (params: GrowerParams) => Promise<Metrics | string>;

/** The next tree that stands in a direction, from `quarters` out, and why the
 *  way ends behind it. A step that ends in no tree is walked back a quarter of
 *  itself at a time; where nothing stands, there is no next tree. */
export async function outward(base: GrowerParams, keep: readonly Keep[], way: number, quarters: number, grow: Grow):
Promise<{ next: { params: GrowerParams; quarters: number; grown: Metrics } | null; end: End | null }> {
  const now = far(base, keep, way, quarters);
  let end: End | null = null;
  for (let step = STEP; step >= 1; step--) {
    const params = far(base, keep, way, quarters + step);
    if (sameKind(params, now)) return { next: null, end: end ?? "nothing changes" };
    const grown = await grow(params);
    if (stands(grown).stands) return { next: { params, quarters: quarters + step, grown: grown as Metrics }, end };
    end ??= typeof grown === "string" ? "refused" : "no tree";
  }
  return { next: null, end };
}

/** A direction's number, short enough for an address. */
export const newWay = () => randomSeed() % 36 ** 4;

/** One tree of the walk, and where it stands in its direction. */
interface Stop { find: Find; base: Find; way: number; quarters: number; end: End | null; failed?: boolean }
const fresh = (find: Find): Stop => ({ find, base: find, way: newWay(), quarters: 0, end: null });
export interface Trail { stops: readonly Stop[]; at: number }

/** So many directions are tried before none is said to lead on. */
const WAYS = 4;

export function useFurther({ find, params, keep, show, trail: [trail, setTrail] }: {
  find: Find | null; params: GrowerParams; keep: readonly Keep[]; show(find: Find): void;
  trail: [Trail | null, Dispatch<SetStateAction<Trail | null>>];
}) {
  const [busy, setBusy] = useState(false);
  const meter = useRef<GrowthWorkerClient | null>(null);

  const stop = useCallback(() => { meter.current?.dispose(); meter.current = null; setBusy(false); }, []);
  const close = useCallback(() => { stop(); setTrail(null); }, [stop]);
  useEffect(() => stop, [stop]);
  // The browser's Back walks the trail back; any other tree ends it.
  const key = find?.key;
  useEffect(() => {
    if (!trail || trail.stops[trail.at].find.key === key) return;
    const at = trail.stops.findIndex(other => other.find.key === key);
    if (at < 0) close(); else { stop(); setTrail({ ...trail, at }); }
  }, [key]);

  // What is kept from here on stays as it stands at each stop, so from every one the way begins anew.
  const kept = keep.join();
  useEffect(() => { setTrail(trail => trail && { ...trail, stops: trail.stops.map(({ find }) => fresh(find)) }); }, [kept]);

  const grow = (hand: GrowthWorkerClient): Grow => params => hand.glimpse(wire(toFamily(params))).catch((error: Error) => {
    if (error instanceof GrowthRefused) return error.message;
    throw error;
  });

  /** Goes on from a stop, and where its own way ends at once and `other` ways may be tried, in one of those. */
  async function go(from: Stop, before: readonly Stop[], other: number) {
    stop();
    setBusy(true);
    let way = from.way;
    for (let tried = 0; ; tried++) {
      const hand = meter.current = new GrowthWorkerClient();
      let parked = false;
      const unwatch = suspendJob(() => { parked = true; hand.dispose(); }, () => {
        unwatch();
        if (meter.current === hand) void go({ ...from, way }, before, other - tried);
      });
      const tree = await outward(from.base.params, keep, way, from.quarters, grow(hand)).catch(() => null);
      if (parked) return;
      unwatch();
      hand.dispose();
      if (meter.current !== hand) return;
      if (!tree) { setTrail({ stops: [...before, { ...from, failed: true }], at: before.length }); break; }
      const { next, end } = tree;
      if (next) {
        const found: Find = { key: on(from.base.key, farStep(keep, way, next.quarters)), params: next.params, moved: from.base.moved };
        const stops = [...before, { ...from, way, failed: false }, { find: found, base: from.base, way, quarters: next.quarters, end }];
        setTrail({ stops, at: stops.length - 1 });
        show(found);
        break;
      }
      if (tried >= other) { setTrail({ stops: [...before, { ...from, end }], at: before.length }); break; }
      way = newWay();
    }
    stop();
  }

  const here = trail?.stops[trail.at];
  return {
    trail, busy, close,
    open() {
      const start = standing(find, params);
      setTrail({ stops: [fresh(start)], at: 0 });
      if (start.key !== key) show(start);
    },
    step() { if (trail && here && !busy && canStep(keep)) void go(here, trail.stops.slice(0, trail.at), here.quarters ? 0 : WAYS - 1); },
    /** From where it stands now, in a direction of its own; one still growing is let go. */
    turn() {
      if (trail && here && canStep(keep)) void go(fresh(here.find), trail.stops.slice(0, trail.at), WAYS - 1);
    },
    to(at: number) {
      if (!trail || at === trail.at || !trail.stops[at]) return;
      stop();
      setTrail({ ...trail, at });
      show(trail.stops[at].find);
    },
  };
}
export type Further = ReturnType<typeof useFurther>;
