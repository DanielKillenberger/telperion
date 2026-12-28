import { useState, type ReactNode } from "react";
import type { CutEvent, CutOutcome } from "@telperion/render/environment";
import { NumberBox } from "./dials";
import { SCENARIOS, SHAPES, fields, label, toppingOf, withField, type Scenario } from "./environment";
import type { EnvironmentSession } from "./environment-session";
import "./environment.css";

/* ------------------------------------------------------------------ *
 * OBSTACLES & PRUNING, INSIDE THE SCENE TAB
 *
 * The scene's second face beside Lighting: what stands in a tree's light
 * and what is cut from it, played on the tree itself. Everything here is
 * the editor's; the tree it shows is grown by the one cycle.
 * ------------------------------------------------------------------ */

/** Lighting or Obstacles & Pruning: the Scene tab's two faces. */
export function SceneSwitch({ env }: { env: EnvironmentSession }) {
  return <div className="segment scene-switch" role="group" aria-label="Scene section">
    <button aria-pressed={env.mode === "lighting"} onClick={() => env.setMode("lighting")}>Lighting</button>
    <button aria-pressed={env.mode === "environment"} onClick={() => env.setMode("environment")}>Obstacles &amp; Pruning</button>
  </div>;
}

/** Each card's scene in a few strokes: what stands or is cut, and the tree. */
const silhouettes: Record<Scenario["id"], { solid: string; tree: string }> = {
  alcove: { solid: "M8 27V7h14", tree: "M16 27v-6c0-5 2-7 7-9" },
  wall: { solid: "M25 27V6", tree: "M16 27V17m1-5a5 5 0 1 1-10 0a5 5 0 0 1 10 0" },
  overhang: { solid: "M4 9h16", tree: "M12 27v-8c0-4 4-6 11-7" },
  topped: { solid: "M10 17h12", tree: "M16 27V17m-2-2-2-5m4 5V8m2 7 2-5" },
};

const cutText = (cut: CutEvent) => {
  const plane = toppingOf(cut.region);
  return `Year ${cut.year} · ${plane ? `above ${plane.height.toFixed(2)} m` : "a branch"}`;
};

const took = ({ severed, removedSegments }: CutOutcome) =>
  severed === 0 && removedSegments === 0
    ? "Removes twigs and leaves"
    : `Severs ${severed.toLocaleString()} ${severed === 1 ? "axis" : "axes"}, removes ${removedSegments.toLocaleString()} segment${removedSegments === 1 ? "" : "s"}`;

const intoView = (note: HTMLElement | null) => note?.scrollIntoView({ block: "nearest" });

/** What went wrong or found nothing: beside the cut's own buttons while one is
 *  being made, else at the panel's head, and scrolled to in either place. */
function NoticeLine({ env }: { env: EnvironmentSession }) {
  if (!env.notice) return null;
  const { tone, text } = env.notice;
  return <p ref={intoView} role={tone === "error" ? "alert" : "status"} className={`env-notice ${tone}`}>
    {text}<button onClick={env.dismiss}>Dismiss</button></p>;
}

function Field({ name, unit, value, change, invalid }: {
  name: string; unit: string; value: number; change(value: number): boolean; invalid?: string;
}) {
  const [bad, setBad] = useState(false);
  const id = `env-${name.toLowerCase().replace(/\W+/g, "-")}`;
  return <label className="line env-field" htmlFor={id}>
    <span>{name}</span>
    <NumberBox id={id} value={value} change={(raw) => setBad(!change(Number(raw)))}/>
    <span className="unit">{unit}</span>
    {bad && <span role="alert" className="env-bad">{invalid ?? "Not a size this can take"}</span>}
  </label>;
}

function Obstacles({ env }: { env: EnvironmentSession }) {
  const chosen = env.environment.obstacles.find((o) => o.id === env.selected);
  return <>
    <h3 className="panel-kicker">Add obstacle</h3>
    <div className="env-shapes">{SHAPES.map((shape) =>
      <button key={shape} aria-pressed={env.adding === shape} onClick={() => env.add(env.adding === shape ? null : shape)}>
        {label(shape)}</button>)}</div>
    {env.adding && <p className="env-hint" role="status">Press the ground beside the tree to place the {env.adding}.
      <button onClick={() => env.drop(env.adding!)}>Place beside the tree</button></p>}
    {env.environment.obstacles.length > 0 && <ul className="env-list" aria-label="Obstacles">
      {env.environment.obstacles.map((o) => <li key={o.id}>
        <button aria-pressed={o.id === env.selected} onClick={() => env.select(o.id === env.selected ? null : o.id)}>
          {label(o.id)}<span>{o.kind}</span></button>
      </li>)}
    </ul>}
    {chosen && <fieldset className="env-inspector">
      <legend>{label(chosen.id)}</legend>
      {fields(chosen).map((field) => <Field key={`${chosen.id}-${field.key}`} name={field.label} unit={field.unit}
        value={field.value} invalid={field.size ? "Must be above zero" : "Not a number"}
        change={(value) => {
          const next = withField(chosen, field.key, value);
          if (next) env.change(next);
          return next !== null;
        }}/>)}
      <button onClick={() => env.remove(chosen.id)}>Delete {label(chosen.id).toLowerCase()}</button>
    </fieldset>}
    <div className="line env-toggles">
      <button aria-pressed={env.hidden} onClick={() => env.setHidden(!env.hidden)}>Hide guides</button>
      <button aria-pressed={env.compare} disabled={env.environment.obstacles.length === 0}
        onClick={() => env.setCompare(!env.compare)}>Compare open sky</button>
    </div>
  </>;
}

function CutForm({ env, age, busy }: { env: EnvironmentSession; age: number; busy: boolean }) {
  const draft = env.draft!;
  const plane = draft.plane && draft.region ? toppingOf(draft.region) : null;
  const outcome = draft.state === "tried" ? env.outcomes[draft.id] : null;
  const trying = draft.state === "trying";
  return <fieldset className="env-inspector">
    <legend>{draft.plane ? "Cut above a plane" : "Cut a branch"}</legend>
    <p className="env-hint" role="status">{draft.plane
      ? "Everything above the plane goes. Drag on the trunk to move it, or set its height."
      : draft.region ? "Everything this wood carries goes with it. A box that crosses several branches cuts each one."
        : "Press a branch or the trunk where the cut should go."}</p>
    <Field name="Year" unit="years" value={draft.year} invalid={`A whole year from 1 to ${age}`} change={(value) => {
      const whole = Number.isInteger(value) && value >= 1 && value <= age;
      if (whole) env.setCut({ year: value });
      return whole;
    }}/>
    {plane && <>
      <Field name="Cut height" unit="m" value={plane.height} invalid="Must be above zero" change={(value) => {
        const fine = Number.isFinite(value) && value > 0;
        if (fine) env.setCut({ height: value });
        return fine;
      }}/>
      <Field name="Tilt" unit="°" value={plane.tilt} invalid="Between -80° and 80°" change={(value) => {
        const fine = Number.isFinite(value) && Math.abs(value) <= 80;
        if (fine) env.setCut({ tilt: value });
        return fine;
      }}/>
    </>}
    <button aria-pressed={env.bare} onClick={env.toggleBare}>Bare view</button>
    {outcome && <p className="env-outcome" role="status">{took(outcome)}.</p>}
    <div className="line env-actions">
      <button disabled={!draft.region || trying || busy || draft.state === "tried"} onClick={() => env.tryCut(false)}>
        {trying && !draft.apply ? "Cutting…" : "Preview cut"}</button>
      <button className="accent" disabled={!draft.region || trying || busy} onClick={() => env.tryCut(true)}>
        {trying && draft.apply ? "Cutting…" : "Apply cut"}</button>
      <button onClick={env.endCut}>Cancel</button>
    </div>
    <NoticeLine env={env}/>
  </fieldset>;
}

function Pruning({ env, age, busy }: { env: EnvironmentSession; age: number; busy: boolean }) {
  const { cuts } = env.environment;
  const opened = env.expanded;
  return <>
    {env.draft ? <CutForm env={env} age={age} busy={busy}/> : <div className="line env-actions">
      <button onClick={() => env.startCut(false)}>Cut a branch</button>
      <button onClick={() => env.startCut(true)}>Cut above a plane</button>
    </div>}
    {cuts.length > 0 && !env.draft && <ul className="env-list" aria-label="Cuts">{cuts.map((cut) => {
      const beyond = cut.year > age;
      const outcome = env.outcomes[cut.id];
      const shown = env.at?.at === cut.year;
      return <li key={cut.id}>
        <button aria-expanded={opened === cut.id} onClick={() => env.expand(opened === cut.id ? null : cut.id)}>
          {cutText(cut)}<span>{beyond ? `after ${age}y` : outcome ? `${outcome.removedSegments.toLocaleString()} segments` : ""}</span>
        </button>
        {opened === cut.id && <div className="env-cut">
          {outcome && <p className="env-outcome">{took(outcome)}.</p>}
          {beyond && <p className="env-hint">The tree is {age} years old: this cut waits for year {cut.year}.</p>}
          <div className="line">
            <button disabled={beyond} aria-pressed={shown && env.at?.before === true} onClick={() => env.look(cut, true)}>Before</button>
            <button disabled={beyond} aria-pressed={shown && env.at?.before === false} onClick={() => env.look(cut, false)}>After</button>
            <button disabled={beyond || busy} onClick={() => env.replay(cut)}>Replay</button>
          </div>
          <div className="line">
            <button disabled={beyond} onClick={() => env.startCut(false, cut)}>Edit</button>
            <button onClick={() => env.removeCut(cut.id)}>Delete</button>
          </div>
        </div>}
      </li>;
    })}</ul>}
    {env.at && !env.draft && <p className="env-hint" role="status">Showing year {env.at.at}{env.at.before ? ", before its cut" : ""}.
      <button onClick={env.home}>Back to {age}y</button></p>}
    {cuts.length > 0 && !env.draft && <button className="env-wide" disabled={busy} onClick={env.growMore}>Grow 20 more years</button>}
  </>;
}

export function Environment({ env, age, busy }: { env: EnvironmentSession; age: number; busy: boolean }) {
  const pruning = env.face === "pruning";
  const loaded = SCENARIOS.find((s) => s.environment === env.environment);
  return <div className="env">
    <div className="line env-head">
      <h2>Obstacles &amp; Pruning</h2>
      <button disabled={!env.undo} onClick={() => env.undo?.()} aria-label="Undo scene edit">Undo</button>
      <button disabled={!env.redo} onClick={() => env.redo?.()} aria-label="Redo scene edit">Redo</button>
    </div>
    <p className="section-note env-note" title="Shoots turn away from an obstacle&apos;s shade; nothing stops wood growing through it.">Obstacles block light, not wood.</p>
    {!(pruning && env.draft) && <NoticeLine env={env}/>}
    <h3 className="panel-kicker">Try a scene</h3>
    <div className="cards env-scenes">{SCENARIOS.map((scenario) =>
      <button key={scenario.id} title={scenario.watch} aria-pressed={loaded === scenario} onClick={() => env.load(scenario)}>
        <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M3 27h26"/>
          <path className="solid" d={silhouettes[scenario.id].solid}/><path className="tree" d={silhouettes[scenario.id].tree}/></svg>
        {scenario.title}<small>{scenario.ages}</small>
      </button>)}</div>
    {loaded && <p className="env-hint">{loaded.watch}
      {env.mine && <button onClick={env.mine}>Use on my tree</button>}</p>}
    <div className="segment env-face" role="group" aria-label="Scene tools">
      <button aria-pressed={!pruning} disabled={env.draft !== null} onClick={() => env.setFace("obstacles")}>
        Obstacles{env.environment.obstacles.length ? ` · ${env.environment.obstacles.length}` : ""}</button>
      <button aria-pressed={pruning} onClick={() => { env.add(null); env.setFace("pruning"); }}>
        Pruning{env.environment.cuts.length ? ` · ${env.environment.cuts.length}` : ""}</button>
    </div>
    {pruning ? <Pruning env={env} age={age} busy={busy}/> : <Obstacles env={env}/>}
    <div className="env-foot">
      <button disabled={env.open} onClick={env.clear}>Clear environment</button>
      {!env.open && <p className="env-hint">Share links and published trees carry the tree only, not this scene.</p>}
    </div>
  </div>;
}

/** What the canvas is doing for the editor, beside the tree: the tool in
 *  hand with its way out, or the state the tree is shown in. */
export function EnvironmentBar({ env, age, expand }: { env: EnvironmentSession; age: number; expand: (() => void) | null }) {
  let text: ReactNode = null;
  let done: (() => void) | null = null;
  if (env.adding) [text, done] = [`Press the ground to place the ${env.adding}`, () => env.add(null)];
  else if (env.draft) {
    text = env.draft.state === "trying" ? "Cutting…" : env.draft.plane ? "Drag on the trunk to set the cut's height"
      : env.draft.region ? "Cut chosen: preview or apply it" : "Press a branch to choose the cut";
    done = env.endCut;
  } else if (env.compare) [text, done] = ["Open sky comparison", () => env.setCompare(false)];
  else if (env.at) [text, done] = [`Year ${env.at.at}${env.at.before ? ", before its cut" : ""} of ${age}`, env.home];
  if (!text) return null;
  const placing = !!(env.adding || env.draft);
  return <div className="glass env-bar" role="status" data-placing={placing || undefined}>
    <span>{text}</span>
    {expand && placing && <button onClick={expand}>Edit</button>}
    {done && <button className="accent" onClick={done}>Done</button>}
  </div>;
}
