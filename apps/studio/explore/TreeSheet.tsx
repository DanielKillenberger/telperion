import { useState, useSyncExternalStore, useLayoutEffect, useRef, type ReactNode } from "react";
import { phoneScreen } from "../../site/page-active";
import { align } from "./ground";
import { OPENING_KEYS } from "./address";
import { Icon } from "../Dock";
import { MOODS, type Mood } from "./moods";

import type { useGallery } from "./gallery";
import { LARGE, type SheetState } from "./sheet";
import { SHEET, type Tile } from "./sources";
import { canStep, KEEPS, type Keep } from "./steps";
import type { View } from "./views";
import { words } from "./words";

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

const wide = "(min-width:2100px)";
const watchWidth = (notify: () => void) => {
  const query = matchMedia(wide);
  query.addEventListener("change", notify);
  return () => query.removeEventListener("change", notify);
};

/** A brief gust in the same tree, recorded from the stage with the card.
 * A browser without motion, video or data to spare keeps the photograph. */
function Breeze() {
  const video = useRef<HTMLVideoElement>(null);
  useLayoutEffect(() => {
    const motion = matchMedia("(prefers-reduced-motion: no-preference)");
    const player = video.current!;
    if (!player.canPlayType('video/webm; codecs="vp9"')) return;
    if ((navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData) return;
    const stop = () => { player.pause(); player.removeAttribute("data-playing"); };
    const watch = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting || !motion.matches || document.hidden) return stop();
      if (!player.src) {
        player.src = "/finds/" + OPENING_KEYS[0] + ".webm";
        void player.play().catch(stop);
      }
    });
    watch.observe(player);
    motion.addEventListener("change", stop);
    return () => { watch.disconnect(); motion.removeEventListener("change", stop); stop(); };
  }, []);
  return <video ref={video} muted playsInline aria-hidden="true"
    onPlaying={e => e.currentTarget.dataset.playing = ""}
    onEnded={e => e.currentTarget.removeAttribute("data-playing")}/>;
}

export function Search({ label, value, change }: { label: string; value: string; change(text: string): void }) {
  return <input type="search" aria-label={label} placeholder={label} value={value} onChange={e => change(e.target.value)}/>;
}

export function Tree({ tile, place, even, open }: { tile?: Tile; place: number; even: boolean; open(tile: Tile): void }) {
  const [failed, fail] = useState<string>();
  const size = !even && LARGE.includes(place % SHEET) ? "tile large" : "tile";
  if (!tile) return <span className={size + " growing"} aria-hidden="true"/>;
  const label = tile.undo ? <span className="label">Your tree</span>
    : tile.species ? <span className="species">{tile.species.name}<small>{tile.species.note}</small></span>
    : tile.dimensions ? <span className="relative">New tree<small>{tile.dimensions}</small></span>
    : tile.label && <span className="label">{tile.label}</span>;
  if (tile.note) return <div className={size + " none"}><p>{tile.note}</p>{label}</div>;
  return <div className="slot"><button className={size} data-find={tile.key} data-opens={tile.find?.key ?? tile.key} aria-label={tile.undo ? "Your tree" : tile.species ? undefined : tile.label ?? `Open tree ${place + 1}${tile.dimensions ? ", " + tile.dimensions : ""}`} onClick={() => open(tile)}>
    {!tile.picture || failed === tile.picture
      ? <span className="unavailable">Preview unavailable</span>
      : <picture><img onLoad={e => align(e.currentTarget)} onError={() => fail(tile.picture)} src={tile.picture} alt="" decoding="async" draggable={false} loading={place < (phoneScreen() ? 4 : SHEET) ? "eager" : "lazy"}/></picture>}
    {!even && !place && !tile.undo && tile.key === OPENING_KEYS[0] && <Breeze/>}{label}
  </button>{tile.undo && <button className="undo" onClick={tile.undo}>Undo</button>}</div>;
}

export interface SheetProps {
  view: View;
  sheet: SheetState;
  gallery: ReturnType<typeof useGallery>;
  filter?: "known" | "new" | "claimed";
  filterBy(value?: "known" | "new" | "claimed"): void;
  hidden: boolean;
  pairing?: ReactNode;
  picking?: ReactNode;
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
const left = new WeakMap<View, Map<string, number>>();

/** A sheet of trees. It stays in the page while a tree is open, so the way
 *  back leads to the same place on it. */
export function Sheet({ pairing, picking, view, sheet, gallery, filter, filterBy, hidden, turn, open, back, choose, keep, trouble, still }: SheetProps) {
  const around = view.kind !== "all", even = around || gallery.only;
  const columns = useSyncExternalStore(watchWidth, () => matchMedia(wide).matches, () => false) ? 13 : 7;
  const lead = !even && sheet.size >= columns;
  const cards = (start: number, end: number) => Array.from({ length: end - start }, (_, n) => {
    const i = start + n;
    return <Tree key={at(i)?.key ?? i} tile={at(i)} place={i} even={even} open={open}/>;
  });
  const missing = sheet.size - sheet.tiles.filter(Boolean).length;
  const [title, says] = words(view), others = view.kind === "like" ? "Others like it" : "Twelve others";
  const ref = useRef<HTMLElement>(null);
  const shelf = JSON.stringify([filter, gallery.search]);
  useLayoutEffect(() => {
    if (!left.has(view)) left.set(view, new Map());
    ref.current?.scrollTo({ top: left.get(view)?.get(shelf) ?? 0 });
  }, [view, shelf]);
  // A tree with a place of its own stands there, whenever it comes; the rest stand in the order they came.
  const placed = sheet.tiles.some(tile => tile.place !== undefined);
  const free = placed ? sheet.tiles.filter(tile => tile.place === undefined) : sheet.tiles, own = sheet.tiles.length - free.length;
  const at = (place: number) => placed ? sheet.tiles.find(tile => tile.place === place) ?? free[place - own] : free[place];
  return <section ref={ref} className="finds" data-kind={view.kind} aria-label={title} inert={hidden} data-hidden={hidden || undefined}
    onScroll={event => { left.get(view)?.set(shelf, event.currentTarget.scrollTop); }}>
    {/* Keep the lit tree opaque while the blue of the distant sky recedes into the page. */}
    <svg width="0" height="0" aria-hidden="true" style={{ position: "absolute" }}>
      <filter id="clearing-sky" colorInterpolationFilters="sRGB">
        <feColorMatrix values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  7 1 -5 0 0"/>
        <feComponentTransfer>
          <feFuncR type="gamma" exponent=".91"/>
          <feFuncG type="gamma" exponent=".91"/>
          <feFuncB type="gamma" exponent=".91"/>
        </feComponentTransfer>
      </filter>
    </svg>
    <div className="finds-head">
      <div>
        <h2>{still ? "Tree gallery" : title}</h2>
        {!still && <p>{says}{view.kind === "all" && !view.mood && !picking &&
          <> Or <a href="/about#ai">ask your own AI for a tree by name</a>.</>}</p>}
      </div>
      <div className="finds-ways">
        {pairing}
        {view.kind === "beside" && <button className="back" onClick={back}><Icon name="back"/>Original tree</button>}
        {!still && !gallery.only && view.sheets.goesOn && <button className="accent others" disabled={!!still} onClick={event => {
          event.currentTarget.closest(".finds")?.scrollTo({ top: 0 });
          turn();
        }}><Icon name="replay"/>{others}</button>}
      </div>
    </div>
    {view.kind === "all" && <div className="gallery-tools">
      <div className="scope" role="group" aria-label="Which trees">
        {([undefined, "known", "new", "claimed"] as const).map((value, i) => <button key={i} aria-pressed={filter === value}
          onClick={() => filterBy(value)}>{["All trees", "Known species", "New trees", "Claimed"][i]}</button>)}
      </div>
      {!gallery.people && !still && <select aria-label="What kind of tree" value={view.mood?.id ?? ""}
        onChange={event => choose(MOODS.find(mood => mood.id === event.target.value) ?? null)}>
        <option value="">Any mood</option>
        {MOODS.map(mood => <option key={mood.id} value={mood.id}>{mood.name}</option>)}
      </select>}
      {filter !== "new" && <Search label={gallery.people ? "Search claimed trees" : "Search species"}
        value={gallery.search} change={gallery.setSearch}/>}
    </div>}
    {picking}
    {gallery.empty && <p role="status">{gallery.empty}</p>}
    {view.kind === "like" && <Keeping keep={view.keep} change={keep} off={!!still}/>}
    {still && <p className="finds-trouble">{still}</p>}
    {trouble && <p className="finds-trouble" role="alert">{trouble}</p>}
    <p className="finds-said" role="status">{sheet.stopped ? `Growing stopped. Press ${others} to go on.` : missing > 0 ? `Growing ${missing} more…` : ""}</p>
    <div className={even ? "leaf even" : "leaf"} key={sheet.number}>
      {lead && <div className="cluster">{cards(0, columns)}</div>}
      {cards(lead ? columns : 0, sheet.size)}
    </div>
    {gallery.people?.more && <button onClick={gallery.people.more}>More claimed trees</button>}
    {gallery.people?.retry && <button onClick={gallery.people.retry}>Try again</button>}
  </section>;
}
