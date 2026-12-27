/* Further out: from the open tree in one direction, step after step, for as
 * long as what grows is a tree. Odd and ugly trees are kept without a word;
 * the walk ends only where nothing can be grown or where it is no tree. */

import { useCallback, useEffect, useRef, useState } from "react";
import { wire } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import { randomSeed, type GrowerParams } from "@telperion/render/params";
import { GrowthRefused, GrowthWorkerClient } from "../growth-client";
import { farStep, on } from "./address";
import { sameKind, standing, type Find } from "./finds";
import { stands, type Metrics } from "./stands";
import { canStep, far, STEP, type Keep } from "./steps";

/** Why a direction ends: the generator refuses, no tree grows, this device
 *  cannot grow it, or every row stands at its bound already. */
export type End = "refused" | "no tree" | "too large" | "nothing changes";
/** A tree's measures, the generator's words where it refuses, or null where this device gives up. */
export type Grow = (params: GrowerParams) => Promise<Metrics | string | null>;

/** The next tree that stands in a direction, from `quarters` out, and why the
 *  way ends behind it. A step that ends in no tree is walked back to a half
 *  and a quarter of itself; where neither stands, there is no next tree. */
export async function outward(base: GrowerParams, keep: readonly Keep[], way: number, quarters: number, grow: Grow):
Promise<{ next: { params: GrowerParams; quarters: number; grown: Metrics } | null; end: End | null }> {
  const now = far(base, keep, way, quarters);
  let end: End | null = null;
  for (let step = STEP; step >= 1; step /= 2) {
    const params = far(base, keep, way, quarters + step);
    if (sameKind(params, now)) return { next: null, end: end ?? "nothing changes" };
    const grown = await grow(params);
    if (grown && stands(grown).stands) return { next: { params, quarters: quarters + step, grown: grown as Metrics }, end };
    end ??= grown === null ? "too large" : typeof grown === "string" ? "refused" : "no tree";
  }
  return { next: null, end };
}

/** A direction's number, short enough for an address. */
export const newWay = () => randomSeed() % 36 ** 4;

/** One tree of the walk, and where it stands in its direction. */
interface Stop { find: Find; base: Find; way: number; quarters: number; end: End | null }
export interface Trail { stops: readonly Stop[]; at: number }

/** So long, in milliseconds, one tree may take before the walk gives it up. */
const PATIENCE = 40_000;
/** So many directions are tried before none is said to lead on. */
const WAYS = 4;

export function useFurther({ find, params, keep, show }: { find: Find | null; params: GrowerParams; keep: readonly Keep[]; show(find: Find): void }) {
  const [trail, setTrail] = useState<Trail | null>(null);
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

  // What is kept from here on stays as it stands here, so the way begins anew.
  const kept = keep.join();
  useEffect(() => {
    if (!trail) return;
    const { find } = trail.stops[trail.at];
    setTrail({ ...trail, stops: trail.stops.map((other, i) => i === trail.at ? { find, base: find, way: newWay(), quarters: 0, end: null } : other) });
  }, [kept]);

  const grow = (hand: GrowthWorkerClient): Grow => async params => {
    let bell: ReturnType<typeof setTimeout> | undefined;
    const late = new Promise<null>(resolve => { bell = setTimeout(() => resolve(null), PATIENCE); });
    try { return await Promise.race([hand.measure(wire(toFamily(params))), late]); }
    catch (error) { return error instanceof GrowthRefused ? error.message : null; }
    finally { clearTimeout(bell); }
  };

  /** Goes on from a stop, and where its own way ends at once and `other` ways may be tried, in one of those. */
  async function go(from: Stop, before: readonly Stop[], other: number) {
    stop();
    setBusy(true);
    let way = from.way;
    for (let tried = 0; ; tried++) {
      const hand = meter.current = new GrowthWorkerClient();
      const { next, end } = await outward(from.base.params, keep, way, from.quarters, grow(hand));
      hand.dispose();
      if (meter.current !== hand) return;
      if (next) {
        const found: Find = { key: on(from.base.key, farStep(keep, way, next.quarters)), params: next.params, moved: from.base.moved };
        const stops = [...before, { ...from, way }, { find: found, base: from.base, way, quarters: next.quarters, end }];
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
      setTrail({ stops: [{ find: start, base: start, way: newWay(), quarters: 0, end: null }], at: 0 });
      if (start.key !== key) show(start);
    },
    step() { if (trail && here && !busy && canStep(keep)) void go(here, trail.stops.slice(0, trail.at), here.quarters ? 0 : WAYS - 1); },
    /** From where it stands now, in a direction of its own. */
    turn() {
      if (trail && here && !busy && canStep(keep)) void go({ find: here.find, base: here.find, way: newWay(), quarters: 0, end: null }, trail.stops.slice(0, trail.at), WAYS - 1);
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
