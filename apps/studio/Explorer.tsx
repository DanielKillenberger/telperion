import { memo, useDeferredValue, useEffect, useState } from "react";
import type { Family } from "telperion";
import type { GrowerParams } from "@telperion/render/params";
import { readRow, type Value } from "@telperion/render/rows";
import { library } from "./library-space";
import { colors, SpaceMap } from "./SpaceMap";
import { AXES, locate, type Trait } from "./tree-space";
import { MixDialog, type Choice } from "./MixChooser";
import { MixSteps, usePictures, type Capture } from "./MixSteps";
import { portion } from "./mixing";
import type { Model } from "./use-mix";
import "./explorer.css";

function percentages(weights: number[]) {
  const parts = weights.map(w => Math.round(w * 1000));
  parts[weights.indexOf(Math.max(...weights))] += 1000 - parts.reduce((a,b) => a + b);
  return parts.map(p => p / 10 + "%");
}

/** A blend in words: each of its trees and its share. */
export const mixture = ({ names, weights }: Pick<Model, "names" | "weights">) =>
  percentages(weights).map((label, i) => names[i] + " " + label).join(" & ");

/** Hands the blend to an editor, its rows cited to the species at its corners and their weights. */
export function transfer({ params, ...mix }: Pick<Model, "names" | "weights"> & { params: GrowerParams },
  edit: (params: GrowerParams, source: string) => boolean | void) {
  const source = "Blended from " + mixture(mix);
  return edit({ ...params, blend: source }, source);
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

type Comparison = { names: string[]; traits: Trait[]; family: Family };

function Inspector({ traits, family, names }: Comparison) {
  // Changing the comparison remounts this component. Only movement
  // within the same set of axes can defer the indicator updates.
  return <Rows names={names} family={useDeferredValue(family)} traits={traits}/>;
}

const Rows = memo(function Rows({ traits, family, names }: Comparison) {
  const [selected, highlight] = useState("");
  return <section className="inspector" aria-label="Parameter differences">
    <div className="line"><strong>{traits.length} differing {traits.length === 1 ? "trait" : "traits"}</strong><span>Change from {names[0]}</span></div>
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
          <strong>{values.map((v,i) => names[i] + " " + format(v)).join("  ·  ")} {row.unit}</strong>
          {row.meaning}<code>{row.path}</code>
        </span>}
      </button>;
    })}
  </section>;
});

/** What the map's point is made of, and where the tree it grows reads on both axes. */
function Reading({ names, weights, params }: Pick<Model, "names" | "weights"> & { params: GrowerParams }) {
  const shares = percentages(weights).map((label, i) => ({ name: names[i], share: label, color: colors[i], weight: weights[i] }))
    .filter(part => part.weight > .0005);
  const at = locate(params.family);
  return <div className="reading-line" role="status">
    <p>{shares.length === 1 ? <strong style={{ color: colors[0] }}>{shares[0].name}</strong> :
      shares.map(part => <span key={part.name + part.color} style={{ color: part.color }}>{part.name} {part.share}</span>)}</p>
    <p className="axes">{AXES.map((axis, i) =>
      <span key={axis.label}>{axis.label} <b>{Math.round((i ? at.y : at.x) * 100)}%</b></span>)}</p>
  </div>;
}


export function Compare({ model, close }: { model: Model; close(): void }) {
  useEffect(() => library.follow(), []);
  const { dots, spot, ids, weights, place, names, params, plane } = model;
  const corners = model.trees.map(tree => tree ? locate(tree.family) : undefined);
  return <MixDialog title="Compare in detail" close={close}>
    <div className="mix-results comparison">
      <h3>Space map</h3>
      <SpaceMap dots={dots} spot={spot} ids={ids} corners={corners} weights={weights} place={place}/>
      {params && plane && <>
        <Reading names={names} weights={weights} params={params}/>
        <details>
          <summary>{plane.traits.length} differing traits</summary>
          <Inspector key={ids.join()} family={params.family} names={names} traits={plane.traits}/>
        </details>
      </>}
    </div>
  </MixDialog>;
}

interface Props { model: Model; ready: boolean; capture?: Capture; choose(choice: Choice): void }

function Ingredients({ model, ready, capture, choose }: Props) {
  const { ids, weights, move, params, trees, names } = model;
  const three = weights.length === 3;
  const { pictures, named } = usePictures(model, ready, capture);
  const pick = (i: number) => {
    const family = trees[i === 0 ? 1 : 0]?.family ?? model.species[0].family;
    choose({ title: "Replace " + names[i],
      family, exclude: ids, pick: tree => model.change(i, tree) });
  };
  const slider = (i: number) => <input type="range" min="0" max="1" step=".001"
    aria-label={three ? names[i] + " share" : "Mix " + names.join(" and ")} aria-valuetext={mixture(model)}
    value={weights[i]} onChange={event => move(portion(weights, i, event.target.valueAsNumber))}/>;
  return <div className={three ? "ingredients trio" : "ingredients"}>
    {percentages(weights).map((share,i) => <div key={i} className="ingredient">
      <label>
        <button onClick={() => pick(i)} aria-label={"Replace " + names[i] + ", " + share}>
          {pictures[i] ? <img src={pictures[i]} alt=""/> : "…"}
        </button>
        <span>{names[i]}</span>
        <b className="mix-share">{share}</b>
      </label>
      {three && slider(i)}
    </div>)}
    {!three && params && <>
      <MixSteps named={named} pictures={pictures} value={weights[1]}
        names={names} move={second => move([1-second,second])}/>
      {slider(1)}
    </>}
  </div>;
}

export function Explorer({ model, ready, capture, choose }: Props) {
  const { ids, weights, status, params, seed } = model;
  const three = weights.length === 3;
  const [compare, more] = useState(false);
  return <div className="explorer">
    <Ingredients key={ids.join() + ":" + seed + status} model={model} ready={ready} capture={capture} choose={choose}/>
    {status === "loading" && <p role="status">Loading the trees…</p>}
    {status === "missing" && <p className="unresolved" role="alert">A tree in this mix is unavailable. Choose a replacement above.</p>}
    <nav className="mix-actions">
      {three ? <button onClick={() => model.change(2)}>− Remove third tree</button> :
        <button disabled={!model.plane} onClick={() => choose({
          title: "Add a third tree", family: params?.family ?? model.plane!.base, exclude: ids, pick: tree => model.change(2, tree),
        })}>+ Add a third tree</button>}
      <button onClick={() => more(true)}>Compare in detail</button>
    </nav>
    {compare && <Compare model={model} close={() => more(false)}/>}
  </div>;
}
