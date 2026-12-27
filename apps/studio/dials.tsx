import { useState, type Dispatch, type SetStateAction } from "react";
import { Changed } from "./changed";
import { TraitColorPicker } from "./ColorPicker";
import { groupColorControls, itemChanged, matchesItem, readTriple, type ColorTriple } from "./color";
import { changed, controls, reset, resetAll, type Control } from "@telperion/render/panel";
import type { GrowerParams } from "@telperion/render/params";
import { admit, readRow, slider, writeRow, type Value } from "@telperion/render/rows";
import { resetTree } from "./trees";

export interface Editor {
  params: GrowerParams;
  setParams: Dispatch<SetStateAction<GrowerParams>>;
}

// Keep a partial decimal or negative number local until the user commits it.
export function NumberBox({ value, change, ...props }: {
  value?: number;
  id?: string;
  change: (raw: string) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  return <input {...props} type="number" step="any" value={draft ?? value ?? ""} placeholder="unset"
    onChange={event => setDraft(event.target.value)}
    onKeyDown={event => {
      if (event.key === "Enter") event.currentTarget.blur();
      if (event.key === "Escape") setDraft(null);
    }}
    onBlur={event => {
      if (draft !== null && !event.target.validity.badInput) change(draft);
      setDraft(null);
    }} />;
}

function Dial({ c, params, setParams, label = c.row.label, window, ends }: Editor & {
  c: Control;
  label?: string;
  window?: [number, number];
  ends?: [low: string, high: string];
}) {
  const p = c.row;
  const id = "gd-" + p.path;
  const value = readRow(params.family, p.path);
  const isChanged = changed(c, params.family, params.preset);
  const onReset = () => setParams(prev => ({ ...prev, family: reset(c, prev.family, prev.preset) }));
  const onChange = (next: Value) => setParams(prev => ({ ...prev, family: writeRow(prev.family, p.path, next) }));
  const update = (raw: string) => {
    if (raw === "") {
      if (p.optional) onChange(undefined);
      return;
    }
    const number = admit(p, Number(raw));
    if (number !== null) onChange(number);
  };
  const numeric = typeof value === "number" ? value : undefined;
  const range = numeric === undefined ? null : slider(window ? { ...p, dial: { window, step: 1 } } : p, numeric);
  return <div className="dial">
    <div className="line">
      <label htmlFor={id}>{label}</label>
      {isChanged && <Changed label={label} onReset={onReset} />}
      {p.kind === "switch" ?
        <input id={id} type="checkbox" checked={value === true} onChange={event => onChange(event.target.checked)} /> :
        <NumberBox id={id} value={numeric} change={update} />}
    </div>
    {range && <input type="range" aria-label={label + " slider"}
      min={range.ends[0]} max={range.ends[1]} step={range.notch} value={numeric}
      onChange={event => update(event.target.value)} />}
    {range && ends && <div className="line ends"><span>{ends[0]}</span><span>{ends[1]}</span></div>}
    <details className="help">
      <summary>{p.unit === "-" || p.unit === "switch" ? "About this trait" : p.unit}</summary>
      {p.meaning}
      {p.applies && <p>Inactive when {p.applies}</p>}
      <p>{p.path}</p>
    </details>
  </div>;
}

export function Dials(editor: Editor) {
  const { params, setParams } = editor;
  const [filter, setFilter] = useState("");
  const groups = controls(params.preset).map(g => ({ ...g, items: groupColorControls(g.controls) }));
  const anyChanged = groups.some(g => g.controls.some(c => changed(c, params.family, params.preset)));
  const results = groups.map(g => ({ ...g, shown: g.items.filter(item => matchesItem(item, filter)) }));
  return <>
    <div className="line">
      <input type="search" placeholder="Search traits…" aria-label="Search traits"
        value={filter} onChange={event => setFilter(event.target.value)} />
      <button disabled={!anyChanged} onClick={() => setParams(resetTree)}>Reset tree</button>
    </div>
    {!results.some(g => g.shown.length) && <p>No matching traits.</p>}
    {results.map(({ group, title, controls: all, items, shown }) => {
      if (!shown.length) return null;
      const changes = all.filter(c => changed(c, params.family, params.preset));
      const changedCount = items.filter(item => itemChanged(item, params.family, params.preset)).length;
      const open = !!filter.trim();
      return <details className="section" key={group + open} open={open}>
        <summary>{title} <span>{changedCount ? changedCount + " changed" : shown.length}</span></summary>
        {group === "supernatural" && !params.family.supernatural.enabled && <p>Fantasy effects are off.</p>}
        {changes.length > 0 && <button
          onClick={() => setParams(prev => ({ ...prev, family: resetAll(changes, prev.family, prev.preset) }))}>
          Reset {title}
        </button>}
        {shown.map(item => item.kind === "color"
          ? <TraitColorPicker key={item.id} triple={item} {...editor} />
          : <Dial key={item.id} c={item} {...editor} />)}
      </details>;
    })}
  </>;
}

type SculptRow =
  | [label: string, path: string, window?: [number, number], ends?: [low: string, high: string]]
  | { kind: "color"; label: string; prefix: string };
const sculpt: Record<string, SculptRow[]> = {
  Crown: [
    ["Height potential", "/traits/form/heightScale", [5, 80]],
    ["Spread", "/traits/form/insertionRad", [0.1, 1.6]],
  ],
  Trunk: [
    ["Grown among neighbours", "/traits/form/neighbourCloseness", undefined, ["in the open", "in a dense wood"]],
    ["Stem thickness", "/traits/form/primaryRadiusM", [0.001, 0.03]],
    ["Gnarl", "/traits/form/wanderRadPerM", [0, 1]],
    ["Root flare", "/surface/flareRadius"],
  ],
  Branches: [
    ["Branch density", "/traits/form/branchReadiness", [0, 6]],
    ["Twig droop", "/traits/form/twigDroopLo", [-2, 5]],
    ["Branch twist", "/traits/form/phyllotaxisRad"],
  ],
  Bark: [
    ["Roughness", "/material/barkRoughness"],
    ["Furrows", "/material/furrowStrength"],
    ["Cambial fluting", "/surface/cambialFluting"],
    ["Spiral grain", "/surface/spiralGrain"],
  ],
  Leaves: [
    ["Leaf size", "/canopy/size", [0, 4]],
    { kind: "color", label: "Leaf color", prefix: "/material/leafFront" },
    ["Translucency", "/material/transmissionStrength"],
  ],
  Flowers: [
    ["Flowering", "/bloom/flowering"],
    ["Side bud flowering", "/bloom/lateralFlowering"],
    ["Axillary share", "/bloom/axillaryShare"],
    ["Flowers per cluster", "/bloom/florets", [1, 15]],
    ["Stalk length", "/bloom/pedicel", [0, 0.06]],
    ["Cluster variety", "/bloom/spreadVariation"],
    ["Stalk branching", "/bloom/stalkBranching"],
    ["Bloom opening", "/bloom/open"],
    ["Old wood flowering", "/bloom/oldWoodFlowering"],
    ["Fruit set", "/bloom/fruitSet"],
    ["Season advance", "/bloom/seasonAdvance"],
    ["Ovary expansion", "/bloom/ovaryExpansion"],
    ["Axial expansion", "/bloom/axialExpansion"],
    { kind: "color", label: "Ripe fruit", prefix: "/material/fruit" },
    ["Skin roughness", "/material/fruitRoughness"],
    ["Petal length", "/bloom/petalLength", [0.001, 0.08]],
  ],
  Fantasy: [
    ["Supernatural", "/supernatural/enabled"],
    ["Giant scale", "/supernatural/scale", [0.1, 5]],
    ["Mirror sheen", "/supernatural/backReflectance", [0, 1]],
    ["Shimmering edges", "/supernatural/marginReflectance", [0, 1]],
  ],
};

export function Studio(editor: Editor) {
  const groups = controls(editor.params.preset);
  const rows = groups.flatMap(g => g.controls);
  const triples = groups.flatMap(g => groupColorControls(g.controls))
    .filter((item): item is ColorTriple => item.kind === "color");
  return <>
    <h2>Quick sculpt</h2>
    {Object.entries(sculpt).map(([title, entries], i) =>
      <details key={title} className="section" open={i < 2}>
        <summary>{title}</summary>
        {title === "Flowers" && <p>Raise fruit set, then advance the season from bloom to ripening.</p>}
        {entries.map(entry => {
          const { family } = editor.params;
          if (!Array.isArray(entry)) {
            const override = triples.find(t => t.id === "/supernatural" + entry.prefix);
            const useOverride = family.supernatural.enabled && override !== undefined
              && readTriple(override, family).values !== undefined;
            const triple = useOverride ? override : triples.find(t => t.id === entry.prefix)!;
            return <TraitColorPicker key={triple.id} {...editor} triple={triple} label={entry.label} />;
          }
          const [label, path, window, ends] = entry;
          const override = "/supernatural" + path;
          const active = family.supernatural.enabled && readRow(family, override) !== undefined ? override : path;
          const c = rows.find(row => row.id === active)!;
          return <Dial key={active} {...editor} c={c} label={label} window={window} ends={ends} />;
        })}
      </details>)}
  </>;
}
