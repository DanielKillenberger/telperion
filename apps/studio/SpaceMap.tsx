import { memo, useMemo, useState, type PointerEvent } from "react";
import { AXES, labels, short, turn, type Spot } from "./tree-space";

/** The colours of a blend's first, second and third species. */
export const colors = ["#d2f29a", "#87d6fc", "#ffb382"];

/* The map's own units. The plot keeps a margin for the axis captions and
   for a name that starts on a dot at its edge. */
const W = 360, H = 286;
const PLOT = { left: 24, top: 10, width: 326, height: 244 };
// A press within SNAP of a dot is a press on that dot; anywhere else blends.
const SNAP = 5, HOVER = 10;

export interface Dot extends Spot { id: string; name: string; library: boolean }

const px = (dot: Spot) => ({ x: PLOT.left + dot.x * PLOT.width, y: PLOT.top + (1 - dot.y) * PLOT.height });
const clamp = (v: number) => Math.max(0, Math.min(1, v));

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
  const named = useMemo(() => labels(dots.map(dot => ({ ...px(dot), name: short(dot.name) })), W, H, 6.4, 13), [dots]);
  return <g>
    {dots.map(dot => { const p = px(dot);
      return <circle key={dot.id} className={dot.library ? "dot" : "dot builtin"} cx={p.x} cy={p.y} r={dot.library ? 2.6 : 3.4}/>; })}
    {named.map(({ index, x, y, end }) => <text key={dots[index].id} className={dots[index].library ? "name" : "name builtin"}
      x={x} y={y + 3.8} textAnchor={end ? "end" : "start"}>{short(dots[index].name)}</text>)}
  </g>;
});

export function SpaceMap({ dots, spot, ids, weights, place }: {
  dots: Dot[]; spot: Spot; ids: string[]; weights: number[]; place(at: Spot, id?: string): void;
}) {
  const [hover, point] = useState(-1);
  const at = (event: PointerEvent<SVGSVGElement>) =>
    new DOMPoint(event.clientX, event.clientY).matrixTransform(event.currentTarget.getScreenCTM()!.inverse());
  const free = (p: Spot) => ({ x: clamp((p.x - PLOT.left) / PLOT.width), y: clamp(1 - (p.y - PLOT.top) / PLOT.height) });
  const marker = px(spot);
  const parts = ids.map((id, i) => ({ dot: dots.find(dot => dot.id === id), weight: weights[i], color: colors[i] }))
    .filter(part => part.dot && part.weight > .0005);
  const shown = hover >= 0 ? dots[hover] : undefined;
  const twins = shown ? dots.filter(dot => dot.x === shown.x && dot.y === shown.y).length - 1 : 0;
  const tip = shown && px(shown);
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
        `M${PLOT.left + t * PLOT.width} ${PLOT.top}v${PLOT.height}M${PLOT.left} ${PLOT.top + t * PLOT.height}h${PLOT.width}`).join("")}/>
      <text className="axis" x={PLOT.left} y={H - 10}>← {AXES[0].low}</text>
      <text className="axis title" x={PLOT.left + PLOT.width / 2} y={H - 10} textAnchor="middle">{AXES[0].label}</text>
      <text className="axis" x={PLOT.left + PLOT.width} y={H - 10} textAnchor="end">{AXES[0].high} →</text>
      <g transform={`rotate(-90) translate(${-PLOT.top - PLOT.height} 14)`}>
        <text className="axis">← {AXES[1].low}</text>
        <text className="axis title" x={PLOT.height / 2} textAnchor="middle">{AXES[1].label}</text>
        <text className="axis" x={PLOT.height} textAnchor="end">{AXES[1].high} →</text>
      </g>
      <Field dots={dots}/>
      {parts.map(({ dot, color, weight }) => { const p = px(dot!); return <g key={color}>
        <line x1={marker.x} y1={marker.y} x2={p.x} y2={p.y} stroke={color} strokeWidth={.6 + 2.4 * weight} strokeLinecap="round" opacity=".75"/>
        <circle cx={p.x} cy={p.y} r="5.5" fill="none" stroke={color} strokeWidth="1.6"/>
      </g>; })}
      <circle className="marker" cx={marker.x} cy={marker.y} r="6"/>
      {tip && <text className="name tip" x={tip.x > W - 120 ? tip.x - 8 : tip.x + 8} y={tip.y < 22 ? tip.y + 16 : tip.y - 8}
        textAnchor={tip.x > W - 120 ? "end" : "start"}>{short(shown.name)}{twins ? ` +${twins} here` : ""}</text>}
    </svg>
    <figcaption>{dots.length} species on the map{library ? ` · ${library} from the Library` : " · built-ins only until the Library has trees"}</figcaption>
  </figure>;
}
