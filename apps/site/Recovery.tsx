import { useLayoutEffect, useState, type ReactNode } from "react";
import { Header } from "./Header";
import { phoneScreen } from "./page-active";

type Place = "trees" | "valley";
const key = (place: Place) => "telperion.active." + place;

export function interrupted(place: Place) {
  try { return sessionStorage.getItem(key(place)) === "1"; }
  catch { return false; }
}

function mark(place: Place, active: boolean) {
  try {
    if (active) sessionStorage.setItem(key(place), "1");
    else sessionStorage.removeItem(key(place));
  } catch { /* A private tab may not allow storage. */ }
}

// A reload or history navigation fires pagehide. A killed process can
// leave the marker behind. Never infer a particular reason for the exit.
export function useHeavyVisit(place: Place, active: boolean) {
  useLayoutEffect(() => {
    if (!active || !phoneScreen()) return;
    mark(place, true);
    const clear = () => mark(place, false);
    window.addEventListener("pagehide", clear);
    return () => {
      window.removeEventListener("pagehide", clear);
      clear();
    };
  }, [active, place]);
}

/** Hold off mounting the whole app, including the workers for deep links. */
export function SafeStart({ place, children }: { place: Place; children: ReactNode }) {
  const [paused, pause] = useState(() => {
    if (!phoneScreen()) return null;
    if (interrupted(place)) return "interrupted";
    // A shared random find has no known size before we grow it.
    return place === "trees" && location.pathname.startsWith("/find/c_") ? "shared" : null;
  });
  if (!paused) return children;
  return <Recovery place={place} shared={paused === "shared"} start={() => { mark(place, false); pause(null); }}/>;
}

export function Recovery({ place, start, lost, shared }: { place: Place; start(): void; lost?: boolean; shared?: boolean }) {
  const valley = place === "valley";
  const home = location.pathname === "/" && !location.search;
  return <>
    <Header current={valley ? "Landscape" : home ? "Explore" : "Studio"}/>
    <main className="restart">
      <img src={valley ? "/valley.jpg" : "/finds/o01.webp"} alt=""/>
      <div>
        <h1>{valley ? "Telperion Valley" : home ? "Explore trees" : "Tree Studio"}</h1>
        <p role="status">{lost ? "The graphics device stopped responding."
          : shared ? "Growing this tree may need a lot of memory."
          : "This page closed unexpectedly last time."}</p>
        <button onClick={start}>{lost ? "Start again" : "Start"}</button>
      </div>
    </main>
  </>;
}
