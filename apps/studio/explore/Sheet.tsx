import type { ReactNode } from "react";
import { Icon } from "../Dock";
import { LARGE, SHEET, type SheetState, type Tile } from "./sheet";
import type { Place } from "./session";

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

function Tree({ tile, place, open }: { tile?: Tile; place: number; open(tile: Tile): void }) {
  const large = LARGE.includes(place % SHEET) ? "tile large" : "tile";
  if (!tile) return <span className={large + " growing"} aria-hidden="true"/>;
  return <button className={large} data-find={tile.key} aria-label={`Open tree ${place + 1}`} onClick={() => open(tile)}>
    <img src={tile.picture} alt="" decoding="async" draggable={false} loading={place < SHEET ? "eager" : "lazy"}/>
  </button>;
}

/** The sheet of finds. It stays in the page while a tree is open, so the way
 *  back leads to the same place on it. */
export function Sheet({ sheet, hidden, turn, open, trouble, still }: {
  sheet: SheetState; hidden: boolean; turn(): void; open(tile: Tile): void; trouble: string;
  /** Said in place of a next sheet, where this browser can grow none. */
  still: ReactNode;
}) {
  const leaves = Array.from({ length: Math.ceil(sheet.size / SHEET) }, (_, i) => i * SHEET);
  const missing = sheet.size - sheet.tiles.length;
  return <section className="finds" aria-label="Trees waiting to be found" inert={hidden} data-hidden={hidden || undefined}>
    <div className="finds-head">
      <div>
        <h2>Trees waiting to be found</h2>
        <p>Each one grew from its own point in an endless space of trees. Open one, and if nobody has claimed it, give it a name.</p>
      </div>
      <button className="accent others" disabled={!!still} onClick={event => {
        event.currentTarget.closest(".finds")?.scrollTo({ top: 0 });
        turn();
      }}><Icon name="replay"/>Twelve others</button>
    </div>
    {still && <p className="finds-trouble">{still}</p>}
    {trouble && <p className="finds-trouble" role="alert">{trouble}</p>}
    <p className="finds-said" role="status">{sheet.stopped ? "Growing stopped. Press Twelve others to go on." : missing ? `Growing ${missing} more…` : ""}</p>
    {leaves.map(from => <div className="leaf" key={`${sheet.number}-${from}`}>
      {Array.from({ length: SHEET }, (_, i) => <Tree key={sheet.tiles[from + i]?.key ?? from + i} tile={sheet.tiles[from + i]} place={from + i} open={open}/>)}
    </div>)}
  </section>;
}
