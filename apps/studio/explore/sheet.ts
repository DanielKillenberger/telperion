/* ------------------------------------------------------------------ *
 * THE SHEET THAT NEVER RUNS OUT
 *
 * Two sheets at a time: the one looked at, and the next, grown meanwhile. Trees
 * are grown and measured in a few workers and drawn by the Studio's own stage,
 * which stands idle behind the sheet, so a tile is the very picture the open
 * tree gives and no second device is asked for. A sheet that is left stops: its
 * workers end, and all the memory they took goes with them.
 * ------------------------------------------------------------------ */

import { wire } from "telperion/internal/wire";
import { toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import type { Stage } from "@telperion/render/rust-stage";
import { GrowthRefused, GrowthWorkerClient, phonePreviewWorker } from "../growth-client";
import { knownTrees, type Find } from "./finds";
import type { Known } from "./likeness";
import { glance, lead, worth, type Glance } from "./looks";
import { cut, encoded, snap, square } from "./picture";
import { SHEET, type Source, type Tile, type Wanted } from "./sources";
import { stands } from "./stands";

/** Which of a sheet's twelve places are the large ones. */
export const LARGE: readonly number[] = [0, 7];
/** A tree this slow, in milliseconds, is let go and the next one tried; one that
 *  was let go before gets longer, since nobody waits for it. */
const PATIENCE = 25_000, LONGER = 4;
/** On the sheet looked at a slow tree waits for a later one after so long. Where
 *  one after another is slow it is the machine, and each gets longer. */
const HASTE = 2_000, SLOWER = 2, QUICKER = 0.85;
/** So many failures in a row, and the sheet stops asking. */
const GIVE_UP = 8;
/** So many refusals in a row are no run of bad points: nothing grows here at all. */
const REFUSALS = 60;
const TILE_PX = 560;

/** One sheet: what stands on it, and what each tree taken for it looks like,
 *  one still being built included. */
interface Leaf { tiles: Tile[]; taken: Glance[]; size: number }
/** A tree being grown: since when, and whether it was let go once before. */
interface Growing { wanted: Wanted; again: boolean; since: number; bell?: ReturnType<typeof setTimeout>; letGo(): void }
/** What a tree answers that is let go for a later sheet. */
const SLOW = Symbol("slow");
/** `stopped` where one tree after another failed to grow or to be drawn. */
export interface SheetState {
  tiles: readonly Tile[];
  photographs: readonly Tile[];
  size: number;
  number: number;
  stopped: boolean;
}

/** How many trees grow at once: never more than half the machine's threads, and
 *  few enough that a phone keeps its memory. */
export const hands = (threads: number, small: boolean) => Math.max(1, Math.min(small ? 2 : threads < 12 ? 4 : 6, Math.floor(threads / 2)));

export interface Tools {
  stage(): Stage | null;
  canvas(): HTMLCanvasElement | null;
  hands: number;
  /** Phones draw only the sheet in view, one tree at a time. */
  prefetch?: boolean;
  worker?(): Pick<GrowthWorkerClient, "glimpse" | "build" | "dispose" | "warm">;
}

const blank = (size: number): Leaf => ({ tiles: [], taken: [], size });
const forget = (tile: Tile) => { if (tile.picture.startsWith("blob:")) URL.revokeObjectURL(tile.picture); };

export function createSheets(source: Source, tools: Tools) {
  const { stage, canvas, hands, prefetch = true } = tools;
  const preview = !prefetch && source.strange ? phonePreviewWorker : undefined;
  const worker = tools.worker ?? (() => new GrowthWorkerClient(preview));
  // The source's photographs belong to the view, even if the visitor
  // turns the first sheet before either they or the adapter arrive.
  let photographs: readonly Tile[] = source.first.slice();
  let shown: Leaf = { tiles: source.first, taken: source.first.flatMap(tile => tile.glance ?? []), size: source.size };
  let coming = blank(source.goesOn ? SHEET : 0);
  let number = 0, passed = 0, failed = 0, refused = 0;
  /** Trees to take before any other: let go before they stood in their own
   *  place, or grown when no sheet wanted one. */
  const owed: Wanted[] = [];
  /** Slow trees let go on the sheet looked at. They stand on a later one. */
  const later: Wanted[] = [];
  /** The one of them growing again. The next sheet keeps a place for it. */
  let kept: Wanted | null = null;
  const growing = new Set<Growing>();
  let haste = HASTE;
  let known: Known | null = null;
  let job: { stop: AbortController; busy: number } | null = null;
  let drawing: Promise<unknown> = Promise.resolve();
  let state: SheetState;
  const listeners = new Set<() => void>();
  const tell = () => {
    state = { tiles: [...shown.tiles], photographs, size: shown.size, number, stopped: failed >= GIVE_UP };
    for (const listener of listeners) listener();
  };
  tell();
  /** The sheet that still wants a tree, the one looked at first. */
  const wanting = () => (prefetch ? [shown, coming] : [shown]).find(leaf => Math.max(leaf.tiles.length, leaf.taken.length) + (kept && leaf === coming ? 1 : 0) < leaf.size);

  /** The tree drawn on the stage, one at a time, and its picture's address. */
  async function draw(find: Find, packet: ArrayBuffer, signal: AbortSignal): Promise<string> {
    const work = drawing.then(async () => {
      const at = stage(), on = canvas();
      signal.throwIfAborted();
      if (!at || !on) throw Error("The stage is gone");
      at.setFigure(false);
      square(at, on);
      at.submitStudio(toFamily(find.params), new Uint8Array(packet));
      at.frame();
      await at.shown(() => !signal.aborted);
      signal.throwIfAborted();
      return snap(at);
    });
    drawing = work.catch(() => {});
    const picture = await encoded(await cut(await work, TILE_PX), 0.85);
    signal.throwIfAborted();
    return URL.createObjectURL(picture);
  }

  /** The next tree, or nothing where the source has no more. One hand at a time
   *  grows a slow one again, and only for the sheet nobody waits for. */
  function take(): Pick<Growing, "wanted" | "again"> | undefined {
    const again = later.length > 0 && !kept && wanting() === coming;
    const wanted = again ? kept = later.shift()! : owed.shift() ?? source.trees.next().value;
    return wanted ? { wanted, again } : undefined;
  }
  /** While the sheet looked at waits for trees, a slow one is let go, but only once. */
  function hurry(one: Growing) {
    clearTimeout(one.bell);
    if (one.wanted.place === undefined && !one.again && wanting() === shown) one.bell = setTimeout(one.letGo, Math.max(0, one.since + haste - Date.now()));
  }
  /** A tree's measures, or `SLOW` where it was let go. */
  async function grow(from: Pick<Growing, "wanted" | "again">, text: string, hand: ReturnType<typeof worker>) {
    let letGo!: () => void;
    const slow = new Promise<typeof SLOW>(resolve => { letGo = () => resolve(SLOW); });
    const one: Growing = { ...from, since: Date.now(), letGo };
    growing.add(one);
    hurry(one);
    try { return await Promise.race([hand.glimpse(text), slow]); }
    finally { clearTimeout(one.bell); growing.delete(one); }
  }
  /** A tree wanted in its own place that cannot stand there leaves word of it. */
  function missing({ key, place, label }: Wanted, note: string) {
    if (place === undefined) return false;
    shown.tiles.push({ key, picture: "", place, label, note });
    tell();
    return true;
  }

  /** One tree, taken for a sheet where it stands and is worth a place. `spent`
   *  is told when its worker is of no more use, which is before it is drawn. */
  async function round(from: Pick<Growing, "wanted" | "again">, hand: ReturnType<typeof worker>, spent: () => void, signal: AbortSignal): Promise<void> {
    const { wanted, again } = from, { place, label } = wanted, find: Find = { key: wanted.key, params: wanted.params };
    const family = toFamily(find.params), text = wire(family);
    // A point the generator refuses is passed by without a word: some refusals are only for now.
    const grown = await grow(from, text, hand).catch((error: Error) => {
      if (error instanceof GrowthRefused && ++refused < REFUSALS) return error.message;
      throw error;
    });
    signal.throwIfAborted();
    if (grown === SLOW) {
      if (prefetch) later.push(wanted);
      haste = Math.min(PATIENCE, haste * SLOWER);
      return spent();
    }
    haste = Math.max(HASTE, haste * QUICKER);
    if (typeof grown === "string") return void missing(wanted, "It cannot be grown like this.");
    refused = 0;
    if (!stands(grown).stands) return void missing(wanted, "What grows here is no tree yet.");
    // The place kept for it is this one's from here on.
    if (again) kept = null;
    const leaf = wanting(), at = glance(family, grown, source.strange ? known : null);
    // Both sheets filled while it grew: it is the next one's.
    if (!leaf) return void owed.push(wanted);
    if (place === undefined && !source.fits(at)) return;
    // One that was let go before has its place on this sheet, whatever the others are.
    if (place === undefined && !again && worth(at, leaf.taken) < source.bar - source.yields * passed++) return;
    if (place === undefined) passed = 0;
    find.glance = at;
    leaf.taken.push(at);
    growing.forEach(hurry);
    try {
      const packet = await hand.build(text, false);
      signal.throwIfAborted();
      spent();
      const picture = await draw(find, packet, signal);
      const tile: Tile = { key: find.key, picture, find: { ...find, picture }, glance: at, place, label };
      // Its sheet may have been turned away meanwhile.
      if (leaf !== shown && leaf !== coming) return forget(tile);
      leaf.tiles.push(tile);
      if (leaf === shown) tell();
    } catch (error) {
      leaf.taken = leaf.taken.filter(other => other !== at);
      throw error;
    }
  }

  async function work(signal: AbortSignal) {
    let hand = worker();
    signal.addEventListener("abort", () => hand.dispose());
    // A module keeps the memory of the largest tree it ever built, so each
    // builds one. The next starts while that tree is drawn.
    const renew = () => {
      hand.dispose();
      hand = worker();
      if (prefetch && wanting()) hand.warm();
    };
    while (!signal.aborted && failed < GIVE_UP && wanting()) {
      const next = take();
      if (!next) break;
      const { wanted, again } = next;
      const current = hand;
      let bell: ReturnType<typeof setTimeout> | undefined;
      const late = new Promise<never>((_, reject) => { bell = setTimeout(() => reject(Error("late")), again ? PATIENCE * LONGER : PATIENCE); });
      try {
        await Promise.race([round(next, hand, renew, signal), late]);
        failed = 0;
      }
      catch {
        // A worker that failed or takes too long is not asked again.
        hand.dispose();
        if (signal.aborted || !stage()) {
          if (again) later.unshift(wanted);
          else if (wanted.place !== undefined) owed.push(wanted);
          break;
        }
        renew();
        if (missing(wanted, "It takes too long to grow here.")) continue;
        if (++failed === GIVE_UP) tell();
      } finally {
        // A successful glimpse can still fail the sheet's selection.
        if (!prefetch && hand === current && !signal.aborted) renew();
        clearTimeout(bell);
        if (kept === wanted) kept = null;
      }
    }
    hand.dispose();
  }

  /** As many hands as may work, those that ended among them: one that grows a
   *  slow tree again may be the last when the sheet is turned. */
  function resume() {
    if (!wanting() || !stage()) return;
    if (!job) {
      failed = refused = 0;
      job = { stop: new AbortController(), busy: 0 };
      // Until they are read every tree counts as unlike the known ones.
      if (source.strange) void knownTrees().then(trees => { known = trees; }, () => {});
    }
    const task = job, { signal } = task.stop, rest = () => { if (!task.busy && job === task) job = null; };
    void loadModule().then(() => {
      while (!signal.aborted && task.busy < hands) {
        task.busy++;
        void work(signal).catch(() => {}).finally(() => { task.busy--; rest(); });
      }
    }).catch(rest);
  }

  /** Its workers end at once, and what is drawn stays. */
  function pause() {
    job?.stop.abort();
    job = null;
    for (const leaf of [shown, coming]) leaf.taken = leaf.tiles.flatMap(tile => tile.glance ?? []);
  }

  const opened = shown;
  void source.soon?.().then(tiles => {
    photographs = photographs.concat(tiles);
    if (shown !== opened) return tell();
    const early = tiles.slice(0, shown.size - Math.max(shown.tiles.length, shown.taken.length));
    shown.tiles.push(...early);
    shown.taken.push(...early.flatMap(tile => tile.glance ?? []));
    tell();
  }).catch(() => {});

  return {
    state: () => state,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    /** Grows on while the sheet is looked at, until this one and the next are full. */
    resume,
    pause,
    /** Shows the next sheet, with what stands on it so far. */
    turn() {
      // Asked again after a stop, the same sheet goes on.
      if (failed >= GIVE_UP && shown.tiles.length < shown.size) {
        resume();
        return tell();
      }
      // Trees still growing for the sheet that goes are let go with it.
      if (shown.tiles.length < shown.size) pause();
      shown.tiles.forEach(forget);
      const prepared = source.prepared?.slice(number * SHEET, (number + 1) * SHEET);
      shown = prepared?.length === SHEET ? { ...blank(SHEET), tiles: prepared } : coming;
      coming = blank(SHEET);
      number++;
      passed = 0;
      // The only hand there is leaves its slow tree for the sheet now looked at.
      if (kept && hands === 1 && wanting() === shown) pause();
      growing.forEach(hurry);
      // A sheet that was grown out of sight can still choose what it leads with.
      if (shown.taken.length === SHEET && shown.tiles.length === SHEET) LARGE.forEach((place, i) => {
        const best = lead(shown.tiles.map(tile => tile.glance!), LARGE.slice(0, i));
        [shown.tiles[place], shown.tiles[best]] = [shown.tiles[best], shown.tiles[place]];
      });
      tell();
      resume();
    },
    /** Whether "Twelve others" leads anywhere. */
    goesOn: source.goesOn,
    /** Ends it for good, its pictures too. */
    dispose() {
      pause();
      for (const leaf of [shown, coming]) leaf.tiles.forEach(forget);
    },
  };
}
export type Sheets = ReturnType<typeof createSheets>;
