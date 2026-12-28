import { memo, useLayoutEffect, useMemo, useRef, useState, type PointerEvent } from "react";
import { AXES, labels, short, turn, type Spot } from "./tree-space";

/** The colours of a blend's first, second and third species. */
export const colors = ["#d2f29a", "#87d6fc", "#ffb382"];

/* The map's own units. The plot keeps a clear margin for the axis captions,
   and dots/labels stay inset inside the plot so edge names never crowd an axis. */
const W = 336, H = 284;
const PLOT = { left: 28, top: 8, width: 300, height: 246 };
const DOT_PAD = 10;
const INNER = { left: PLOT.left + DOT_PAD, top: PLOT.top + DOT_PAD, width: PLOT.width - 2 * DOT_PAD, height: PLOT.height - 2 * DOT_PAD };
const SAFE = { left: PLOT.left + 8, top: PLOT.top + 8, width: PLOT.width - 16, height: PLOT.height - 16 };
// A press within SNAP of a dot is a press on that dot; anywhere else blends.
const SNAP = 5, HOVER = 10;

export interface Dot extends Spot { id: string; name: string; library: boolean }

const px = (dot: Spot) => ({ x: INNER.left + dot.x * INNER.width, y: INNER.top + (1 - dot.y) * INNER.height });
const clamp = (v: number) => Math.max(0, Math.min(1, v));

/** Anchors a hover tooltip using its measured text width so Latin, CJK and
 *  shared-spot suffixes never clip past either edge of the plot. */
export function placeTip(dotX: number, textWidth: number) {
  const leftEdge = PLOT.left + 4, rightEdge = PLOT.left + PLOT.width - 4;
  const w = Math.min(textWidth, rightEdge - leftEdge);
  const end = dotX + 8 + w > rightEdge;
  const x = end ? Math.min(rightEdge, Math.max(leftEdge + w, dotX - 8)) : Math.max(leftEdge, Math.min(rightEdge - w, dotX + 8));
  return { x, end };
}

function closest(dots: Dot[], at: Spot, within: number) {
  let found = -1, best = within * within;
  for (const [i, dot] of dots.entries()) {
    const p = px(dot);
    const d2 = (p.x - at.x) ** 2 + (p.y - at.y) ** 2;
    if (d2 < best || found < 0 && d2 === best) { best = d2; found = i; }
  }
  return found;
}

/* Hundreds of dots are drawn once per Library change, never per pointer move. */
const Field = memo(function Field({ dots }: { dots: Dot[] }) {
  const named = useMemo(() =>
    labels(dots.map(dot => { const p = px(dot); return { x: p.x - SAFE.left, y: p.y - SAFE.top, name: short(dot.name) }; }),
      SAFE.width, SAFE.height, 6.8, 15, 6)
      .map(label => ({ ...label, x: label.x + SAFE.left, y: label.y + SAFE.top })),
  [dots]);
  return <g>
    {dots.map(dot => { const p = px(dot);
      return <circle key={dot.id} className={dot.library ? "dot" : "dot builtin"} cx={p.x} cy={p.y} r={dot.library ? 2.6 : 3.4}/>; })}
    {named.map(({ index, x, y, end }) => <text key={dots[index].id} className={dots[index].library ? "name" : "name builtin"}
      x={x} y={y + 4} textAnchor={end ? "end" : "start"}>{short(dots[index].name)}</text>)}
  </g>;
});

export function SpaceMap({ dots, spot, ids, corners, weights, place }: {
  dots: Dot[]; spot: Spot; ids: string[]; corners: (Spot | undefined)[]; weights: number[]; place(at: Spot, id?: string): void;
}) {
  const [hover, point] = useState(-1);
  const at = (event: PointerEvent<SVGSVGElement>) =>
    new DOMPoint(event.clientX, event.clientY).matrixTransform(event.currentTarget.getScreenCTM()!.inverse());
  const free = (p: Spot) => ({ x: clamp((p.x - INNER.left) / INNER.width), y: clamp(1 - (p.y - INNER.top) / INNER.height) });
  const marker = px(spot);
  const parts = corners.map((dot, i) => ({ dot, weight: weights[i], color: colors[i] }))
    .filter(part => part.dot && part.weight > .0005);
  const shown = hover >= 0 ? dots[hover] : undefined;
  const twins = shown ? dots.filter(dot => dot.x === shown.x && dot.y === shown.y).length - 1 : 0;
  const tip = shown && px(shown);
  const tipText = shown ? short(shown.name) + (twins ? ` +${twins} here` : "") : "";
  const tipRef = useRef<SVGTextElement>(null);
  const fallback = tip ? placeTip(tip.x, tipText.length * 12) : { x: 0, end: false };
  useLayoutEffect(() => {
    const el = tipRef.current;
    if (!tip || !el) return;
    const width = typeof el.getComputedTextLength === "function" ? el.getComputedTextLength() : tipText.length * 12;
    const placed = placeTip(tip.x, width);
    el.setAttribute("x", String(placed.x));
    el.setAttribute("text-anchor", placed.end ? "end" : "start");
  }, [tip?.x, tip?.y, tipText]);
  const library = dots.filter(dot => dot.library).length;
  return <figure className="space">
    <svg className="space-map" viewBox={`0 0 ${W} ${H}`} tabIndex={0} role="application"
      aria-label={`Tree-space map of ${dots.length} species. ${AXES[0].label} across, ${AXES[1].label} up. Press or drag to blend the nearest species; arrow keys move the point.`}
      onPointerDown={event => {
        event.currentTarget.setPointerCapture(event.pointerId);
        const p = at(event);
        const on = closest(dots, p, SNAP);
        // A press on a dot is a species by name; where several share the spot, each press is the next.
        const one = on >= 0 && turn(dots, on, weights[0] === 1 ? ids[0] : undefined);
        if (one) place({ x: one.x, y: one.y }, one.id);
        else place(free(p));
      }}
      onPointerMove={event => {
        const p = at(event);
        if (event.currentTarget.hasPointerCapture(event.pointerId)) place(free(p));
        point(closest(dots, p, HOVER));
      }}
      onPointerLeave={() => point(-1)}
      onKeyDown={event => {
        const dx = Number(event.key === "ArrowRight") - Number(event.key === "ArrowLeft");
        const dy = Number(event.key === "ArrowUp") - Number(event.key === "ArrowDown");
        if (!dx && !dy) return;
        event.preventDefault();
        place({ x: clamp(spot.x + dx * .02), y: clamp(spot.y + dy * .02) });
      }}>
      <rect className="plot" x={PLOT.left} y={PLOT.top} width={PLOT.width} height={PLOT.height} rx="8"/>
      <path className="grid" d={[.25, .5, .75].map(t =>
        `M${INNER.left + t * INNER.width} ${PLOT.top}v${PLOT.height}M${PLOT.left} ${INNER.top + t * INNER.height}h${PLOT.width}`).join("")}/>
      <text className="axis" x={PLOT.left} y={H - 10}>← {AXES[0].low}</text>
      <text className="axis title" x={PLOT.left + PLOT.width / 2} y={H - 10} textAnchor="middle">{AXES[0].label}</text>
      <text className="axis" x={PLOT.left + PLOT.width} y={H - 10} textAnchor="end">{AXES[0].high} →</text>
      <g transform={`rotate(-90) translate(${-PLOT.top - PLOT.height} 16)`}>
        <text className="axis" x={-2}>← {AXES[1].low}</text>
        <text className="axis title" x={PLOT.height * 0.45} textAnchor="middle">{AXES[1].label}</text>
        <text className="axis" x={PLOT.height + 2} textAnchor="end">{AXES[1].high} →</text>
      </g>
      <Field dots={dots}/>
      {parts.map(({ dot, color, weight }) => { const p = px(dot!); return <g key={color}>
        <line x1={marker.x} y1={marker.y} x2={p.x} y2={p.y} stroke={color} strokeWidth={.6 + 2.4 * weight} strokeLinecap="round" opacity=".75"/>
        <circle cx={p.x} cy={p.y} r="5.5" fill="none" stroke={color} strokeWidth="1.6"/>
      </g>; })}
      <circle className="marker" cx={marker.x} cy={marker.y} r="6"/>
      {tip && <text ref={tipRef} className="name tip" x={fallback.x} y={tip.y < 24 ? tip.y + 16 : tip.y - 8}
        textAnchor={fallback.end ? "end" : "start"}>{tipText}</text>}
    </svg>
    <figcaption>{dots.length} species on the map{library ? ` · ${library} from the Library` : " · built-ins only until the Library has trees"}</figcaption>
  </figure>;
}
