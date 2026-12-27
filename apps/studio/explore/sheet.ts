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
import { GrowthRefused, GrowthWorkerClient } from "../growth-client";
import { keyOf, OPENING_KEYS, openingPicture, type Find } from "./finds";
import { glance, lead, worth, type Glance } from "./looks";
import { encoded, shoot, square } from "./picture";
import { candidate } from "./space";
import { stands } from "./stands";

export const SHEET = 12;
/** Which of a sheet's twelve places are the large ones. */
export const LARGE: readonly number[] = [0, 7];
/** What a tree must be worth to a sheet, and how far that falls with each one
 *  passed over since the last was taken: a sheet always fills. */
const BAR = 0.75, YIELD = 0.12;
/** A tree this slow, in milliseconds, is let go and the next one tried. */
const PATIENCE = 25_000;
/** So many failures in a row, and the sheet stops asking. */
const GIVE_UP = 8;
/** So many refusals in a row are no run of bad points: nothing grows here at all. */
const REFUSALS = 60;
const TILE_PX = 560;

export interface Tile { key: string; picture: string; find?: Find }
/** One sheet: what stands on it, and what each tree taken for it looks like,
 *  one still being built included. */
interface Leaf { tiles: Tile[]; taken: Glance[]; size: number }
/** `stopped` where one tree after another failed to grow or to be drawn. */
export interface SheetState { tiles: readonly Tile[]; size: number; number: number; stopped: boolean }

/** How many trees grow at once: half the machine's threads, and few enough
 *  that a phone keeps its memory. */
export const hands = (threads: number, small: boolean) => Math.max(1, Math.min(small ? 2 : 4, Math.floor(threads / 2)));

export interface Tools {
  stage(): Stage | null;
  canvas(): HTMLCanvasElement | null;
  hands: number;
  /** Where this visit's numbers begin. */
  from: number;
  worker?(): Pick<GrowthWorkerClient, "measure" | "build" | "dispose">;
}

const blank = (): Leaf => ({ tiles: [], taken: [], size: SHEET });
const forget = (tile: Tile) => { if (tile.picture.startsWith("blob:")) URL.revokeObjectURL(tile.picture); };

export function createSheets({ stage, canvas, hands, from, worker = () => new GrowthWorkerClient() }: Tools) {
  let shown: Leaf = { tiles: OPENING_KEYS.map(key => ({ key, picture: openingPicture(key) })), taken: [], size: OPENING_KEYS.length };
  let coming = blank();
  let number = 0, next = from >>> 0, passed = 0, failed = 0, refused = 0;
  let job: AbortController | null = null;
  let drawing: Promise<unknown> = Promise.resolve();
  let state: SheetState;
  const listeners = new Set<() => void>();
  const tell = () => {
    state = { tiles: [...shown.tiles], size: shown.size, number, stopped: failed >= GIVE_UP };
    for (const listener of listeners) listener();
  };
  tell();
  /** The sheet that still wants a tree, the one looked at first. */
  const wanting = () => [shown, coming].find(leaf => Math.max(leaf.tiles.length, leaf.taken.length) < leaf.size);

  /** The tree drawn on the stage, and its picture's address. One at a time. */
  function draw(find: Find, packet: ArrayBuffer, signal: AbortSignal): Promise<string> {
    const work = drawing.then(async () => {
      const at = stage(), on = canvas();
      signal.throwIfAborted();
      if (!at || !on) throw Error("The stage is gone");
      square(at, on);
      at.submitStudio(toFamily(find.params), new Uint8Array(packet));
      at.frame();
      await at.shown(() => !signal.aborted);
      signal.throwIfAborted();
      const picture = await encoded(await shoot(at, TILE_PX), 0.85);
      signal.throwIfAborted();
      return URL.createObjectURL(picture);
    });
    drawing = work.catch(() => {});
    return work;
  }

  /** The next number, taken for a sheet where it stands and is worth a place. Says whether it was built. */
  async function round(hand: ReturnType<typeof worker>, signal: AbortSignal): Promise<boolean> {
    const find: Find = { key: keyOf(next), params: candidate(next) };
    next = next + 1 >>> 0;
    const family = toFamily(find.params), text = wire(family);
    // A point the generator refuses is passed by without a word: some refusals are only for now.
    const grown = await hand.measure(text).catch((error: Error) => {
      if (error instanceof GrowthRefused && ++refused < REFUSALS) return error.message;
      throw error;
    });
    signal.throwIfAborted();
    if (typeof grown === "string") return false;
    refused = 0;
    if (!stands(grown).stands) return false;
    const leaf = wanting(), at = glance(family, grown);
    if (!leaf || worth(at, leaf.taken) < BAR - YIELD * passed++) return false;
    passed = 0;
    find.glance = at;
    leaf.taken.push(at);
    try {
      const picture = await draw(find, await hand.build(text, false), signal);
      const tile = { key: find.key, picture, find: { ...find, picture } };
      // Its sheet may have been turned away meanwhile.
      if (leaf !== shown && leaf !== coming) { forget(tile); return true; }
      leaf.tiles.push(tile);
      if (leaf === shown) tell();
      return true;
    } catch (error) {
      leaf.taken = leaf.taken.filter(other => other !== at);
      throw error;
    }
  }

  async function work(signal: AbortSignal) {
    let hand = worker();
    signal.addEventListener("abort", () => hand.dispose());
    while (!signal.aborted && failed < GIVE_UP && wanting()) {
      let bell: ReturnType<typeof setTimeout> | undefined;
      const late = new Promise<never>((_, reject) => { bell = setTimeout(() => reject(Error("late")), PATIENCE); });
      try {
        const built = await Promise.race([round(hand, signal), late]);
        failed = 0;
        // A module keeps the memory of the largest tree it ever built, so each builds one.
        if (built) { hand.dispose(); hand = worker(); }
      }
      catch {
        // A worker that failed or takes too long is not asked again.
        hand.dispose();
        if (!stage()) break;
        if (signal.aborted) break;
        hand = worker();
        if (++failed === GIVE_UP) tell();
      } finally { clearTimeout(bell); }
    }
    hand.dispose();
  }

  function resume() {
    if (job || !wanting() || !stage()) return;
    failed = refused = 0;
    const task = job = new AbortController();
    void loadModule().then(() => task.signal.aborted ? null : Promise.all(Array.from({ length: hands }, () => work(task.signal))))
      .catch(() => {}).finally(() => { if (job === task) job = null; });
  }

  /** Its workers end at once, and what is drawn stays. */
  function pause() {
    job?.abort();
    job = null;
    for (const leaf of [shown, coming]) leaf.taken = leaf.tiles.flatMap(tile => tile.find?.glance ?? []);
  }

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
      shown = coming;
      coming = blank();
      number++;
      passed = 0;
      // A sheet that was grown out of sight can still choose what it leads with.
      if (shown.tiles.length === SHEET) LARGE.forEach((place, i) => {
        const best = lead(shown.tiles.map(tile => tile.find!.glance!), LARGE.slice(0, i));
        [shown.tiles[place], shown.tiles[best]] = [shown.tiles[best], shown.tiles[place]];
      });
      tell();
      resume();
    },
    dispose: pause,
  };
}
export type Sheets = ReturnType<typeof createSheets>;
