import { useLayoutEffect, useRef, type ReactNode } from "react";
import { Icon } from "../Dock";
import { MOODS, type Mood } from "./moods";
import type { Place } from "./session";
import { LARGE, type SheetState } from "./sheet";
import { SHEET, type Tile } from "./sources";
import { canStep, KEEPS, type Keep } from "./steps";
import type { View } from "./views";
import { words } from "./words";

/** The bar over every screen: the name, the way between the two halves of the
 *  Studio, which never moves, and whatever the screen puts beside it. */
export function Bar({ place, explore, known, children }: {
  place: Place; explore(): void; known(): void; children?: ReactNode;
}) {
  return <div className="top-bar">
    <h1><a href="/about" title="What Telperion is"><Icon name="leaf"/><span>Telperion</span></a></h1>
    <nav className="places" aria-label="Telperion Studio">
      <button aria-pressed={place !== "known"} onClick={explore}>Explore</button>
      <button aria-pressed={place === "known"} onClick={known}>Known trees</button>
    </nav>
    <nav className="bar-links" aria-label="More of Telperion">{children}<a className="about" href="/about">About</a></nav>
  </div>;
}

/** What stays while the rest of a tree changes. Something always changes. */
export function Keeping({ keep, change, off }: { keep: readonly Keep[]; change(keep: Keep[]): void; off?: boolean }) {
  return <div className="chips keeps" role="group" aria-label="Keep a part">
    <span aria-hidden="true">Keep the</span>
    {KEEPS.map(name => {
      const on = keep.includes(name), next = KEEPS.filter(other => other === name ? !on : keep.includes(other));
      return <button key={name} aria-label={"Keep the " + name} aria-pressed={on} disabled={off || !canStep(next)} onClick={() => change(next)}>{name}</button>;
    })}
  </div>;
}

function Tree({ tile, place, even, open }: { tile?: Tile; place: number; even: boolean; open(tile: Tile): void }) {
  const size = !even && LARGE.includes(place % SHEET) ? "tile large" : "tile";
  if (!tile) return <span className={size + " growing"} aria-hidden="true"/>;
  const label = tile.label && <span className="label">{tile.label}</span>;
  if (tile.note) return <div className={size + " none"}><p>{tile.note}</p>{label}</div>;
  return <button className={size} data-find={tile.key} aria-label={tile.label ?? `Open tree ${place + 1}`} onClick={() => open(tile)}>
    {tile.picture && <img src={tile.picture} alt="" decoding="async" draggable={false} loading={place < SHEET ? "eager" : "lazy"}/>}{label}
  </button>;
}

export interface SheetProps {
  view: View;
  sheet: SheetState;
  hidden: boolean;
  turn(): void;
  open(tile: Tile): void;
  /** Back to the tree this sheet goes on from. */
  back(): void;
  choose(mood: Mood | null): void;
  keep(keep: Keep[]): void;
  trouble: string;
  /** Said in place of a next sheet, where this browser can grow none. */
  still: ReactNode;
}

/** Where each sheet was left, for the way back to it. */
const left = new WeakMap<View, number>();

/** A sheet of trees. It stays in the page while a tree is open, so the way
 *  back leads to the same place on it. */
export function Sheet({ view, sheet, hidden, turn, open, back, choose, keep, trouble, still }: SheetProps) {
  const leaves = Array.from({ length: Math.ceil(sheet.size / SHEET) }, (_, i) => i * SHEET);
  const missing = sheet.size - sheet.tiles.length, around = view.kind !== "all";
  const [title, says] = words(view), others = view.kind === "like" ? "Others like it" : "Twelve others";
  const ref = useRef<HTMLElement>(null);
  useLayoutEffect(() => { ref.current?.scrollTo({ top: left.get(view) ?? 0 }); }, [view]);
  // A tree with a place of its own stands there, whenever it comes; the rest stand in the order they came.
  const placed = sheet.tiles.some(tile => tile.place !== undefined);
  const free = sheet.tiles.filter(tile => tile.place === undefined), own = sheet.tiles.length - free.length;
  const at = (place: number) => placed ? sheet.tiles.find(tile => tile.place === place) ?? free[place - own] : free[place];
  return <section ref={ref} className="finds" aria-label={title} inert={hidden} data-hidden={hidden || undefined}
    onScroll={event => { left.set(view, event.currentTarget.scrollTop); }}>
    <div className="finds-head">
      <div><h2>{title}</h2><p>{says}</p></div>
      <div className="finds-ways">
        {around && <button className="back" onClick={back}><Icon name="back"/>Back to the tree</button>}
        {view.sheets.goesOn && <button className="accent others" disabled={!!still} onClick={event => {
          event.currentTarget.closest(".finds")?.scrollTo({ top: 0 });
          turn();
        }}><Icon name="replay"/>{others}</button>}
      </div>
    </div>
    {view.kind === "all" && <div className="chips" role="group" aria-label="What kind of tree">
      {[null, ...MOODS].map(mood => <button key={mood?.id ?? ""} aria-pressed={view.mood === mood} disabled={!!still && !!mood}
        onClick={() => { if (view.mood !== mood) choose(mood); }}>{mood?.name ?? "Anywhere"}</button>)}
    </div>}
    {view.kind === "like" && <Keeping keep={view.keep} change={keep} off={!!still}/>}
    {still && <p className="finds-trouble">{still}</p>}
    {trouble && <p className="finds-trouble" role="alert">{trouble}</p>}
    <p className="finds-said" role="status">{sheet.stopped ? `Growing stopped. Press ${others} to go on.` : missing > 0 ? `Growing ${missing} more…` : ""}</p>
    {leaves.map(from => <div className={around ? "leaf even" : "leaf"} key={`${sheet.number}-${from}`}>
      {Array.from({ length: SHEET }, (_, i) => <Tree key={at(from + i)?.key ?? from + i} tile={at(from + i)} place={from + i} even={around} open={open}/>)}
    </div>)}
  </section>;
}
