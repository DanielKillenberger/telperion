import { memo, useCallback, useDeferredValue, useMemo, useState, type PointerEvent } from "react";
import { PRESETS, type Family } from "telperion";
import { readRow, type Value } from "@telperion/render/rows";
import { blend, point, space, triangle, type Trait } from "./tree-space";
import "./explorer.css";

const letters = ["A", "B", "C"];
const colors = ["#d2f29a", "#87d6fc", "#ffb382"];

export function useExplorer(
  seed: number,
  initial?: { ids: [string, string, string]; weights: number[] },
  onCommit?: (mode: "push" | "replace") => void,
) {
  const [ids, setIds] = useState<string[]>(() => initial?.ids ? [...initial.ids] : ["oregon-white-oak", "norway-spruce", "silver-birch"]);
  const [weights, setWeights] = useState<number[]>(() => initial?.weights ? [...initial.weights] : [.5, .5]);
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
  }, []);
  const plane = useMemo(() => space(ids.slice(0, weights.length)), [ids, weights.length]);
  const params = useMemo(() => blend(plane, weights, seed), [plane, weights, seed]);
  return { ids, select, weights, move, restore, params, traits: plane.traits };
}

type Model = ReturnType<typeof useExplorer>;
type Position = Pick<Model, "weights" | "move">;

function percentages(weights: number[]) {
  const parts = weights.map(w => Math.round(w * 1000));
  parts[weights.indexOf(Math.max(...weights))] += 1000 - parts.reduce((a,b) => a + b);
  return parts.map((p, i) => letters[i] + " " + p / 10 + "%");
}

/** Hands the blend to an editor, its rows cited to the built-in presets at its corners and their weights. */
export function transfer({ ids, weights, params }: Pick<Model, "ids" | "weights" | "params">,
  edit: (params: Model["params"], source: string) => void) {
  edit(params, "Blended from " + percentages(weights).map((label, i) =>
    PRESETS.find(tree => tree.id === ids[i])!.name + label.slice(1)).join(" & "));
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
  const numbers = values.filter(v => typeof v === "number");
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
    {!traits.length && <p>These presets match. Pick another tree to compare traits.</p>}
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

export function Explorer({ model, take }: { model: Model; take(): void }) {
  const { ids, select, weights, move, params } = model;
  const three = weights.length === 3;
  return <div className="explorer">
    <h2>Tree-Space Blend</h2>
    <div className="line modes">
      <button aria-pressed={!three} onClick={() => { if (three) move([1 - point(weights).x, point(weights).x], "push"); }}>
        2-Tree Line</button>
      <button aria-pressed={three} onClick={() => { if (!three) move([weights[0] * 2/3, weights[1] * 2/3, 1/3], "push"); }}>3-Tree Triangle</button>
    </div>
    <div className={three ? "vertices three" : "vertices"}>
      {percentages(weights).map((label, i) => <div key={i} className="line">
        <button style={{color:colors[i]}} aria-label={"Snap to " + letters[i]}
          onClick={() => move(weights.map((_,j) => Number(i === j)), "push")}>{label}</button>
        <select aria-label={"Tree " + letters[i]} value={ids[i]}
          onChange={e => select(ids.map((id,j) => i === j ? e.target.value : id))}>
          {PRESETS.map(tree => <option key={tree.id} value={tree.id}>{tree.name}</option>)}
        </select>
      </div>)}
      {three ? <Pad weights={weights} move={move}/> :
        <input aria-label="Blend from A to B" aria-valuetext={percentages(weights).join(", ")}
          type="range" min="0" max="1" step=".001" value={weights[1]}
          onChange={e => move([1 - e.target.valueAsNumber, e.target.valueAsNumber])}/>}
    </div>
    <div className="line commit"><span>Fixed seed {params.seed}</span>
      <button className="accent" onClick={take}>Edit in Sculpt →</button>
    </div>
    <Inspector key={ids.slice(0,weights.length).join()} family={params.family} traits={model.traits}/>
  </div>;
}
