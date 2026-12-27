import { memo, useCallback, useDeferredValue, useEffect, useMemo, useState, useSyncExternalStore, type PointerEvent } from "react";
import type { Family } from "telperion";
import { loadModule } from "@telperion/render/module";
import type { GrowerParams } from "@telperion/render/params";
import { readRow, type Value } from "@telperion/render/rows";
import { library, type Species } from "./library-space";
import { colors, SpaceMap } from "./SpaceMap";
import { AXES, blend, choose, locate, point, spaceOf, triangle, type Spot, type Trait } from "./tree-space";
import "./explorer.css";

const letters = ["A", "B", "C"];
const fallback = ["oregon-white-oak", "norway-spruce", "silver-birch"];
type Status = "ready" | "loading" | "missing";
const UNRESOLVED: Record<Status, string> = { ready: "", loading: "Library tree (loading)", missing: "Unavailable Library tree" };
const NOTICE = {
  loading: "Loading a tree from the Library. The blend grows once it arrives.",
  missing: "A tree in this blend is not in the Library, so nothing is blended. Pick another tree.",
};
const NONE: Trait[] = [];

export function useExplorer(
  seed: number,
  initial?: { ids: [string, string, string]; weights: number[] },
  onCommit?: (mode: "push" | "replace") => void,
  loadAttempt = 0,
) {
  // The core blends, so a blend waits for the module the stage loads too. A
  // refused load is the stage's to say, and its next attempt is this one's.
  const [core, setCore] = useState(false);
  useEffect(() => { loadModule().then(() => setCore(true), () => {}); }, [loadAttempt]);
  const species = useSyncExternalStore(library.subscribe, library.snapshot, library.snapshot);
  const [ids, setIds] = useState<string[]>(() => initial?.ids ? [...initial.ids] : [...fallback]);
  const [weights, setWeights] = useState<number[]>(() => initial?.weights ? [...initial.weights] : [.5, .5]);
  // The map is a third way to choose the same three species and weights.
  // `pin` is where the person last pressed; before that the marker stands
  // where the tree on screen reads on the plane.
  const [mapping, setMapping] = useState(false);
  const [pin, setPin] = useState<Spot & { id?: string } | null>(null);
  const select = useCallback((next: string[]) => {
    onCommit?.("push");
    setIds(next);
  }, [onCommit]);
  const move = useCallback((next: number[], mode: "push" | "replace" = "replace") => {
    onCommit?.(mode);
    setWeights(next);
  }, [onCommit]);
  const restore = useCallback((nextIds: string[], nextWeights: number[]) => {
    setIds([...nextIds]);
    setWeights([...nextWeights]);
    setPin(null);
  }, []);
  // A corner whose species the store does not hold is unresolved, and nothing
  // is blended until every corner is the species asked for: no built-in is
  // grown in its place.
  const ready = useSyncExternalStore(library.subscribe, library.ready, library.ready);
  const byId = useMemo(() => new Map(species.map(s => [s.id, s])), [species]);
  const asked = ids.slice(0, weights.length);
  const absent = asked.some(id => !byId.has(id));
  const status: Status = !absent ? "ready" : ready ? "missing" : "loading";
  useEffect(() => status === "loading" ? library.follow() : undefined, [status]);
  const [a, b, c] = asked.map(id => byId.get(id)?.family);
  // Keyed on the families themselves: a species landing elsewhere regrows nothing.
  const plane = useMemo(() => absent ? null : spaceOf([a!, b!, ...(c ? [c] : [])]), [absent, a, b, c]);
  const params = useMemo(() => core && plane ? blend(plane, weights, seed) : null, [core, plane, weights, seed]);
  const dots = useMemo(() => species.map(s => ({ ...locate(s.family), id: s.id, name: s.name, library: s.library })), [species]);
  const spot = useMemo(() => pin ?? (params ? locate(params.family) : { x: .5, y: .5 }), [pin, params]);
  const chart = useCallback((on: boolean) => {
    onCommit?.("push");
    setMapping(on);
    setPin(null);
  }, [onCommit]);
  const place = useCallback((at: Spot, id?: string) => {
    const next = choose(dots, at, id);
    onCommit?.("replace");
    setIds(next.ids);
    setWeights(next.weights);
    setPin({ ...at, id });
  }, [dots, onCommit]);
  // The pin stays where it was pressed while species land or leave around
  // it, so what it stands for is read again whenever the dots change.
  useEffect(() => {
    if (!pin) return;
    const next = choose(dots, pin, pin.id);
    if (next.ids.join() === asked.join() && next.weights.every((w, i) => w === weights[i])) return;
    setIds(next.ids);
    setWeights(next.weights);
  }, [dots]);
  const named = asked.map(id => byId.get(id)?.name ?? UNRESOLVED[status]).join("\n");
  const names = useMemo(() => named.split("\n"), [named]);
  return { ids, select, weights, move, restore, params, traits: plane?.traits ?? NONE, species, names, status, mapping, chart, dots, spot, place };
}

type Model = ReturnType<typeof useExplorer>;
type Position = Pick<Model, "weights" | "move">;

function percentages(weights: number[]) {
  const parts = weights.map(w => Math.round(w * 1000));
  parts[weights.indexOf(Math.max(...weights))] += 1000 - parts.reduce((a,b) => a + b);
  return parts.map((p, i) => letters[i] + " " + p / 10 + "%");
}

/** A blend in words: each of its trees and its share. */
export const mixture = ({ names, weights }: Pick<Model, "names" | "weights">) =>
  percentages(weights).map((label, i) => names[i] + label.slice(1)).join(" & ");

/** Hands the blend to an editor, its rows cited to the species at its corners and their weights. */
export function transfer({ params, ...mix }: Pick<Model, "names" | "weights"> & { params: GrowerParams },
  edit: (params: GrowerParams, source: string) => void) {
  const source = "Blended from " + mixture(mix);
  edit({ ...params, blend: source }, source);
}

export function Weights({ weights }: Pick<Model, "weights">) {
  return <div className="weights glass">{percentages(weights).map((label, i) =>
    <span key={i} style={{color: colors[i]}}>{label}</span>)}</div>;
}

function Pad({ weights, move }: Position) {
  const { x, y } = point(weights);
  const drag = (event: PointerEvent<SVGSVGElement>) => {
    const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(event.currentTarget.getScreenCTM()!.inverse());
    move(triangle(p.x / 160, 1 - p.y / 138.56));
  };
  return <svg className="simplex" viewBox="-16 -16 192 172" tabIndex={0} role="application"
    aria-label={"Triangle. Use arrow keys to move. " + percentages(weights).join(", ")}
    onPointerDown={event => { event.currentTarget.setPointerCapture(event.pointerId); drag(event); }}
    onPointerMove={event => { if (event.currentTarget.hasPointerCapture(event.pointerId)) drag(event); }}
    onKeyDown={event => {
      const dx = Number(event.key === "ArrowRight") - Number(event.key === "ArrowLeft");
      const dy = Number(event.key === "ArrowUp") - Number(event.key === "ArrowDown");
      if (dx || dy) {
        event.preventDefault();
        move(triangle(x + dx * .02, y + dy * .02));
      }
    }}>
    <defs>
      <linearGradient id="base"><stop stopColor={colors[0]}/><stop offset="1" stopColor={colors[1]}/></linearGradient>
      <linearGradient id="peak" x2="0" y2="1"><stop stopColor={colors[2]}/><stop offset="1" stopColor={colors[2]} stopOpacity="0"/></linearGradient>
    </defs>
    <path d="M0 138.56 80 0 160 138.56Z" fill="url(#base)" opacity=".66"/>
    <path d="M0 138.56 80 0 160 138.56Z" fill="url(#peak)" stroke="#fff9"/>
    {[0,120,240].map(angle => <path key={angle} transform={`rotate(${angle} 80 92.376)`}
      d="M20 103.92h120M40 69.28h80M60 34.64h40" stroke="#16201840"/>)}
    {letters.map((letter,i) => <g key={letter} transform={`translate(${[0,160,80][i]} ${i === 2 ? 0 : 138.56})`}>
      <circle r="12" fill="#14221f" stroke={colors[i]}/>
      <text y="5" textAnchor="middle" fill={colors[i]} fontSize="15">{letter}</text>
    </g>)}
    <circle cx={x * 160} cy={(1-y)*138.56} r="8" fill="#16221b" stroke="white" strokeWidth="3"/>
  </svg>;
}

const format = (v: Value) => v === undefined ? "Auto" : typeof v === "boolean" ? v ? "On" : "Off" :
  String(Number(v.toPrecision(5)));

function delta(value: Value, a: Value) {
  if (value === a) return "±0";
  if (typeof value !== "number" || typeof a !== "number") return "from " + format(a);
  return (value > a ? "+" : "−") + format(Math.abs(value - a));
}

function Track({ values, value }: { values: Value[]; value: Value }) {
  // A blend may leave its corners' range: a height of 0 stands for the tree's own.
  const numbers = [...values, value].filter(v => typeof v === "number");
  const min = Math.min(...numbers), max = Math.max(...numbers);
  const start = values.includes(undefined) ? 25 : 0;
  const at = (v: Value) => {
    if (typeof v !== "number") return v ? 100 : 0;
    return max === min ? 100 : start + (100 - start) * (v - min) / (max - min);
  };
  return <span className="trait-track" aria-hidden="true">
    {values.map((v,i) => <i key={i} style={{ left: at(v) + "%", background: colors[i],
      top: -5 + 5 * i }}/>)}
    <b style={{ left: at(value) + "%" }}/>
  </span>;
}

type Comparison = { traits: Trait[]; family: Family };

function Inspector({ traits, family }: Comparison) {
  // Changing the comparison remounts this component. Only movement
  // within the same set of axes can defer the indicator updates.
  return <Rows family={useDeferredValue(family)} traits={traits}/>;
}

const Rows = memo(function Rows({ traits, family }: Comparison) {
  const [selected, highlight] = useState("");
  return <section className="inspector" aria-label="Parameter differences">
    <div className="line"><strong>{traits.length} differing {traits.length === 1 ? "trait" : "traits"}</strong><span>Value · Δ from A</span></div>
    {!traits.length && <p>These trees match. Pick another tree to compare traits.</p>}
    {traits.map(({ row, values }) => {
      const value = readRow(family, row.path);
      const active = selected === row.path;
      return <button key={row.path} aria-expanded={active} title={row.meaning}
        onClick={() => highlight(active ? "" : row.path)}>
        <span className="trait-name">{row.label} <small>{row.group}</small></span>
        <span className="reading">{format(value)}<small>{delta(value, values[0])}</small></span>
        <Track values={values} value={value}/>
        {active && <span className="trait-info">
          <strong>{values.map((v,i) => letters[i] + " " + format(v)).join("  ·  ")} {row.unit}</strong>
          {row.meaning}<code>{row.path}</code>
        </span>}
      </button>;
    })}
  </section>;
});

function Options({ species, id, status }: { species: readonly Species[]; id: string; status: Model["status"] }) {
  const shelves = [["Built-in", species.filter(s => !s.library)], ["Library", species.filter(s => s.library)]] as const;
  return <>
    {!species.some(s => s.id === id) && <option value={id}>{UNRESOLVED[status]}</option>}
    {shelves.map(([label, trees]) => !!trees.length && <optgroup key={label} label={label}>
      {trees.map(tree => <option key={tree.id} value={tree.id}>{tree.name}</option>)}
    </optgroup>)}
  </>;
}

/** What the map's point is made of, and where the tree it grows reads on both axes. */
function Reading({ names, weights, params }: Pick<Model, "names" | "weights"> & { params: GrowerParams }) {
  const shares = percentages(weights).map((label, i) => ({ name: names[i], share: label.slice(2), color: colors[i], weight: weights[i] }))
    .filter(part => part.weight > .0005);
  const at = locate(params.family);
  return <div className="reading-line" role="status">
    <p>{shares.length === 1 ? <strong style={{ color: colors[0] }}>{shares[0].name}</strong> :
      shares.map(part => <span key={part.name + part.color} style={{ color: part.color }}>{part.name} {part.share}</span>)}</p>
    <p className="axes">{AXES.map((axis, i) =>
      <span key={axis.label}>{axis.label} <b>{Math.round((i ? at.y : at.x) * 100)}%</b></span>)}</p>
  </div>;
}

export function Explorer({ model, take }: { model: Model; take(): void }) {
  const { ids, select, weights, move, params, species, status, mapping, chart } = model;
  const three = weights.length === 3;
  // The Library is read, and watched for new species, only while this panel is open.
  useEffect(() => library.follow(), []);
  const line = () => { if (three) move([1 - point(weights).x, point(weights).x], "push"); };
  return <div className={mapping ? "explorer mapping" : "explorer"}>
    <h2>Tree-Space Blend</h2>
    <div className="line modes">
      <button aria-pressed={!mapping && !three} onClick={() => { if (mapping) chart(false); line(); }}>2-Tree Line</button>
      <button aria-pressed={!mapping && three} onClick={() => {
        if (mapping) chart(false);
        if (!three) move([weights[0] * 2/3, weights[1] * 2/3, 1/3], "push");
      }}>3-Tree Triangle</button>
      <button aria-pressed={mapping} onClick={() => { if (!mapping) chart(true); }}>Space Map</button>
    </div>
    {mapping ? <>
      <SpaceMap dots={model.dots} spot={model.spot} ids={ids.slice(0, weights.length)} weights={weights} place={model.place}/>
      {params && <Reading names={model.names} weights={weights} params={params}/>}
    </> : <div className={three ? "vertices three" : "vertices"}>
      {percentages(weights).map((label, i) => <div key={i} className="line">
        <button style={{color:colors[i]}} aria-label={"Snap to " + letters[i]}
          onClick={() => move(weights.map((_,j) => Number(i === j)), "push")}>{label}</button>
        <select aria-label={"Tree " + letters[i]} value={ids[i]}
          onChange={e => select(ids.map((id,j) => i === j ? e.target.value : id))}>
          <Options species={species} id={ids[i]} status={status}/>
        </select>
      </div>)}
      {three ? <Pad weights={weights} move={move}/> :
        <input aria-label="Blend from A to B" aria-valuetext={percentages(weights).join(", ")}
          type="range" min="0" max="1" step=".001" value={weights[1]}
          onChange={e => move([1 - e.target.valueAsNumber, e.target.valueAsNumber])}/>}
    </div>}
    {status !== "ready" && <p className="unresolved" role={status === "missing" ? "alert" : "status"}>{NOTICE[status]}</p>}
    {params && <>
      <div className="line commit"><span>Fixed seed {params.seed}</span>
        <button className="accent" onClick={take}>Edit in Studio →</button>
      </div>
      <Inspector key={ids.slice(0,weights.length).join()} family={params.family} traits={model.traits}/>
    </>}
  </div>;
}
