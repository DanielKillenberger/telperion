import { useState, type Dispatch, type SetStateAction } from "react";
import { Changed } from "./changed";
import { TraitColorPicker } from "./ColorPicker";
import { groupColorControls, itemChanged, matchesItem, readTriple, type ColorTriple } from "./color";
import { changed, controls, reset, resetAll, type Control } from "@telperion/render/panel";
import type { GrowerParams } from "@telperion/render/params";
import { admit, readRow, slider, writeRow, type Value } from "@telperion/render/rows";
import { displayNumber, displayUnit } from "./units";
import { resetTree } from "./trees";

export interface Editor {
  params: GrowerParams;
  setParams: Dispatch<SetStateAction<GrowerParams>>;
}

// Keep a partial decimal or negative number local until the user commits it.
export function NumberBox({ value, change, unit, ...props }: {
  value?: number;
  unit?: string;
  id?: string;
  change: (raw: string) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const [focused, focus] = useState(false);
  const { factor, suffix } = displayUnit(unit, value);
  const scaled = value === undefined ? undefined : value * factor;
  const shown = scaled === undefined || focused || unit === undefined ? scaled : displayNumber(scaled);
  return <span className="quantity"><input {...props} onFocus={() => focus(true)} type="number" step="any"
    value={draft ?? shown ?? ""} placeholder="unset" title={suffix || unit}
    onChange={event => setDraft(event.target.value)}
    onKeyDown={event => {
      if (event.key === "Enter") event.currentTarget.blur();
      if (event.key === "Escape") setDraft(null);
    }}
    onBlur={event => {
      focus(false);
      if (draft !== null && !event.target.validity.badInput) change(draft === "" || factor === 1 ? draft : String(Number(draft) / factor));
      setDraft(null);
    }} />{suffix}</span>;
}

function Dial({ c, params, setParams, label = c.row.label, window, explanation, ends }: Editor & {
  c: Control;
  label?: string;
  window?: [number, number];
  explanation?: string;
  ends?: Ends;
}) {
  const p = c.row;
  const id = "gd-" + p.path;
  const heightHint = p.path === "/traits/form/heightScale" ? "height-potential-hint" : undefined;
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
  const { factor, suffix } = displayUnit(p.unit, numeric);
  const range = numeric === undefined ? null : slider(window ? { ...p, dial: { window, step: 1 } } : p, numeric);
  return <div className="dial">
    <div className="line">
      <label htmlFor={id}>{label}</label>
      {isChanged && <Changed label={label} onReset={onReset} />}
      {p.kind === "switch" ?
        <input id={id} type="checkbox" checked={value === true} onChange={event => onChange(event.target.checked)} /> :
        <NumberBox id={id} aria-describedby={heightHint} unit={p.unit} value={numeric} change={update} />}
    </div>
    {range && <input type="range" aria-label={label + " slider"} aria-describedby={heightHint}
      aria-valuetext={numeric === undefined ? undefined : displayNumber(numeric * factor) + " " + suffix}
      min={range.ends[0]} max={range.ends[1]} step={range.notch} value={numeric}
      onChange={event => update(event.target.value)} />}
    {range && ends && <div className="line ends"><span>{ends[0]}</span><span>{ends[1]}</span></div>}
    {heightHint && <p id={heightHint}>For a taller tree, try increasing Age.</p>}
    <details className="help">
      <summary>About {label.toLowerCase()}</summary>
      {explanation ?? p.meaning}
      {p.applies && <p>Inactive when {p.applies}</p>}
      <p>Recipe · {p.path}{p.unit !== "-" && " (" + p.unit + ")"}</p>
    </details>
  </div>;
}

export function Dials(editor: Editor) {
  const { params, setParams } = editor;
  const [filter, setFilter] = useState("");
  const groups = controls(params.preset).map(g => ({ ...g, items: groupColorControls(g.controls) }));
  const anyChanged = groups.some(g => g.controls.some(c => changed(c, params.family, params.preset)));
  const results = groups.map(g => ({ ...g, shown: g.items.filter(item => matchesItem(item, filter, shapeNames.get(item.id))) }));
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

/** What a slider's two ends stand for, in words. */
type Ends = [low: string, high: string];
type SculptRow =
  | [label: string, path: string, window?: [number, number], explanation?: string, ends?: Ends]
  | { kind: "color"; label: string; prefix: string };
const sculpt: Record<string, SculptRow[]> = {
  Branches: [
    ["Side buds", "/traits/form/branchReadiness", [0, 6],
      "Average side buds per flush. Each time a sunlit shoot grows, these buds can start new branches."],
    ["Branch droop", "/traits/form/twigDroopLo", [-2, 5],
      "Droop under weight. Higher values let young branches bend further down under their own weight."],
    ["Angle between buds", "/traits/form/phyllotaxisRad", undefined,
      "The turn around the stem from one bud to the next is called the divergence angle in phyllotaxis."],
  ],
  Crown: [
    ["Branch angle", "/traits/form/insertionRad", [0.1, 1.6]],
    ["Height potential", "/traits/form/heightScale", [5, 80]],
  ],
  Trunk: [
    ["Grown among neighbours", "/traits/form/neighbourCloseness", [0, 1], undefined, ["in the open", "in a dense wood"]],
    ["Height of the neighbours", "/traits/form/neighbourHeight", [0, 1], undefined, ["far below it", "as tall as the tree"]],
    ["New shoot radius", "/traits/form/primaryRadiusM", [0.001, 0.03]],
    ["Shoot bend", "/traits/form/wanderRadPerM", [0, 1]],
    ["Width at the roots", "/surface/flareRadius"],
  ],
  Bark: [
    ["Roughness", "/material/barkRoughness"],
    ["Furrows", "/material/furrowStrength"],
    ["Vertical ridges", "/surface/cambialFluting"],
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
    ["Flowers at leaf bases", "/bloom/axillaryShare"],
    ["Flowers per cluster", "/bloom/florets", [1, 15]],
    ["Stalk length", "/bloom/pedicel", [0, 0.06]],
    ["Cluster variety", "/bloom/spreadVariation"],
    ["Stalk branching", "/bloom/stalkBranching"],
    ["Bloom opening", "/bloom/open"],
    ["Old wood flowering", "/bloom/oldWoodFlowering"],
    ["Fruit set", "/bloom/fruitSet"],
    ["Time since flowering", "/bloom/seasonAdvance"],
    ["Fruit radius", "/bloom/ovaryExpansion"],
    ["Fruit length to width", "/bloom/axialExpansion"],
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

/** What the Shape panel calls a row or a color, so a search finds it by that name too:
 * the tree's own, and the supernatural one that takes its place there. */
export const shapeNames = new Map(Object.values(sculpt).flat()
  .map(entry => Array.isArray(entry) ? [entry[1], entry[0]] : [entry.prefix, entry.label])
  .flatMap(([path, label]) => [[path, label], ["/supernatural" + path, label]]));

export function Studio(editor: Editor) {
  const groups = controls(editor.params.preset);
  const rows = groups.flatMap(g => g.controls);
  const triples = groups.flatMap(g => groupColorControls(g.controls))
    .filter((item): item is ColorTriple => item.kind === "color");
  return <>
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
          const [label, path, window, explanation, ends] = entry;
          const override = "/supernatural" + path;
          const active = family.supernatural.enabled && readRow(family, override) !== undefined ? override : path;
          const c = rows.find(row => row.id === active)!;
          return <Dial key={active} {...editor} c={c} label={label} window={window} explanation={explanation} ends={ends} />;
        })}
      </details>)}
  </>;
}
