import { useCallback, useLayoutEffect, useRef, useState, type ReactNode, type RefObject } from "react";
import type { View } from "@telperion/render";
import type { Guide, Stage } from "@telperion/render/rust-stage";
import "./limb-poke.css";

/** What the drawn tree allows: the reason pushing is blocked ("" when it is not), and
 *  whether the brush rests beside a pair. Blend always draws the whole tree. */
export function pushState({ blending, view, pair, measuring, growing, built }: { blending: boolean;
  view: View; pair: boolean; measuring: boolean; growing: boolean; built: boolean }) {
  if (pair) return { unavailable: "", resting: true };
  const unavailable = !blending && view === "leaf" ? "Choose Whole or Bare to push branches" :
    measuring ? "Timing in progress" : growing ? "Growth in progress" : !built ? "Waiting for a tree" : "";
  return { unavailable, resting: false };
}

/** `resting` holds the brush still without forgetting that Push was chosen. */
export function useLimbPoke(stage: RefObject<Stage | null>, unavailable: string, drawer: boolean, resting = false) {
  const [push, select] = useState(false);
  const [hint, suggest] = useState<"start" | "reframe" | null>("start");
  const overlay = useRef<SVGSVGElement>(null);
  const enabled = push && !unavailable && !drawer && !resting;

  useLayoutEffect(() => {
    stage.current?.enablePush?.(enabled);
    if (unavailable || drawer) select(false);
  }, [stage, enabled, unavailable, drawer]);

  const escape = useCallback(() => {
    if (enabled) select(false);
    return enabled;
  }, [enabled]);

  const events = {
    guide(value: Guide | null) {
      const svg = overlay.current;
      if (!svg) return;
      svg.style.display = value ? "block" : "none";
      if (!value) return;
      const { x, y, radius, state } = value;
      // Highlight the strong inner part of the brush at any zoom.
      const r = Math.max(30, Math.min(62, radius * .58));
      svg.dataset.state = state;
      svg.style.width = svg.style.height = 2 * r + "px";
      svg.style.transform = `translate(${x-r}px,${y-r}px)`;
    },
    started(needsFrame: boolean) { suggest(needsFrame ? "reframe" : null); },
  };
  return { events, escape, enabled, hint, overlay, select, drawer, unavailable };
}

export function PokeModes({ tool }: { tool: ReturnType<typeof useLimbPoke> }) {
  const { enabled, unavailable } = tool;
  return <div className="glass poke-modes" role="group" aria-label="Drag on the tree">
    <button aria-pressed={!enabled} onClick={() => tool.select(false)}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="3"/>
        <path d="M5 8C-2 12 4 18 12 18S26 12 19 8Q15 6 9 6m3-3L9 6l3 3"/>
      </svg>Orbit
    </button>
    <button aria-pressed={enabled} disabled={!!unavailable} title={unavailable || undefined}
      onClick={() => tool.select(true)}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M8 21 3 14q-1-3 2-2l3 3V6a1.5 1.5 0 0 1 3 0v6-3a1.5 1.5 0 0 1 3 0v3-1a1.5 1.5 0 0 1 3 0v2q3-2 3 1v3l-2 4Z M14 5q1-4 7-4-1 5-7 4Z"/>
      </svg>Push branches
    </button>
  </div>;
}

/** The brush's halo and hint, with the modes beside the tree unless they
 *  stand elsewhere (`apart`: a phone's sheet). */
export function LimbPoke({ tool, extra, apart = false }: {
  tool: ReturnType<typeof useLimbPoke>; extra?: ReactNode; apart?: boolean;
}) {
  const { enabled, hint, drawer, unavailable } = tool;
  if (drawer) return null;
  return <>
    <svg ref={tool.overlay} aria-hidden="true" className="poke-guide" viewBox="-50 -50 100 100">
      <defs><radialGradient id="poke-fill">
        <stop stopColor="#ecffbe" stopOpacity="0"/>
        <stop offset=".72" stopColor="#ecffbe" stopOpacity=".09"/>
        <stop offset="1" stopColor="#ecffbe" stopOpacity=".28"/>
      </radialGradient></defs>
      <circle r="49" fill="url(#poke-fill)" stroke="#ebffc4" strokeWidth="1.5" vectorEffect="non-scaling-stroke"/>
    </svg>
    <div className="gd-canvas-tools">
      {!apart && <PokeModes tool={tool}/>}
      {extra}
      <span role="status" className={enabled && hint ? "glass poke-hint" : "poke-status"}>
        {unavailable || (!enabled ? "Drag to orbit" : hint === "reframe" ?
          "Reframe the tree to push branches." : "Drag across a branch, then let go.")}
      </span>
    </div>
  </>;
}
