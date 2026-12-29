import { useState, type CSSProperties } from "react";
import type { Point, WindTrack } from "./wind-track";
import type { SceneRow, View } from "@telperion/render";
import { normalizeAge, normalizeSeed } from "@telperion/render/params";

const paths = {
  mix: "M15 12a6.5 6.5 0 1 0-13 0 6.5 6.5 0 1 0 13 0Zm7 0a6.5 6.5 0 1 0-13 0 6.5 6.5 0 1 0 13 0Z",
  leaf: "M4 20 16 8M6 18C0 6 14 6 21 3c-1 11-2 18-15 15ZM10 14v-4m3 1h4",
  grow: "M12 21v-7C12 5 17 4 22 4c0 7-4 10-10 10Zm0 2C5 16 2 13 2 8c6 0 10 3 10 8ZM6 21h12",
  replay: "M3 4v6h6M3 10a9 9 0 1 1 2 8",
  play: "M6 4v16l14-8Z",
  pause: "M7 4v16M17 4v16",
  back: "M11 5l-7 7 7 7M4 12h16",
  dice: "M3 6q0-3 3-3h12q3 0 3 3v12q0 3-3 3H6q-3 0-3-3ZM7 7h.5m4.25 5h.5m4.25 5h.5",
  frame: "M9 4H4v5m0 6v5h5m6 0h5v-5m0-6V4h-5M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
  panel: "M3 5h18v14H3Zm11 0v14",
  wind: "M3 8h9a3 3 0 1 0-3-3M2 12h17a2 2 0 1 0-2-2M4 16h10a2.5 2.5 0 1 1-2.5 2.5",
  link: "M10 6l2-2a5.65 5.65 0 0 1 8 8l-3 3M7 9l-3 3a5.65 5.65 0 0 0 8 8l2-2M8 16l8-8",
  capsule: "M7 8a5 5 0 0 1 10 0v8a5 5 0 0 1-10 0Zm0 1h10M7 15h10",
  download: "M12 4v11m0 0-4-4m4 4 4-4M4 17v2a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-2",
  check: "M5 13l4 4L19 7",
  eye: "M2 12q10-14 20 0-10 14-20 0m7 0a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
  hide: "M2 12q10-14 20 0-10 14-20 0m7 0a3 3 0 1 0 6 0 3 3 0 1 0-6 0M4 20 20 4",
  menu: "M4 6h16M4 12h16M4 18h16",
  close: "M6 6l12 12M18 6 6 18",
  sun: "M8 12a4 4 0 1 0 8 0 4 4 0 1 0-8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.4 1.4m11.2 11.2L19 19M5 19l1.4-1.4M17.6 6.4 19 5",
  before: "M15 5l-7 7 7 7",
  after: "M9 5l7 7-7 7",
  closer: "M4 11a7 7 0 1 0 14 0 7 7 0 1 0-14 0m12 5 5 5M11 8v6m-3-3h6",
  keep: "M6 3h12v18l-6-5-6 5Z",
  turn: "M12 21v-7m0 0q0-6-7-7m3-3-3 3 3 3M12 14q0-6 7-6m-3-3 3 3-3 3",
  sides: "M4 4h6v16H4ZM14 4h6v16h-6Z",
  like: "M4 4h6v6H4ZM14 4h6v6h-6ZM4 14h6v6H4ZM14 14h6v6h-6Z",
  far: "M5 19 19 5m0 0h-8m8 0v8",
  flag: "M5 21V4m0 0h14l-4 5 4 5H5",
  edit: "M4 7h9m5 0h2M4 17h3m5 0h8M13 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0M7 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
};

export function Icon({ name }: { name: keyof typeof paths }) {
  return <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true" fill="none"
    stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d={paths[name]} />
  </svg>;
}

// The first 79 years get four times as much travel per year. Retain the
// expanded end while focused so pointer and keyboard edits can reverse.
export const position = (age: number) => age <= 80 ? (age - 1) * 4 : 316 + age - 80;
export const years = (x: number) => x <= 316 ? 1 + Math.round(x / 4) : 80 + x - 316;

/** A year the dial marks: a cut scheduled into the tree's life. */
export interface Mark { year: number; label: string; open(): void }

type SetAge = (age: number, mode?: "push" | "replace") => void;

/** The age as a number to type, with its words. */
export function AgeNumber({ age, onChange }: { age: number; onChange: SetAge }) {
  const [draft, setDraft] = useState<string | null>(null);
  const invalid = draft !== null && normalizeAge(draft) === null;
  return <>
    <label htmlFor="years">Age</label>
    <input type="text" id="years" style={{ "--digits": String(draft ?? age).length } as CSSProperties} inputMode="numeric" aria-invalid={invalid}
      value={draft ?? age} onFocus={e => e.target.select()} onChange={e => setDraft(e.target.value)}
      onKeyDown={e => {
        if (e.key === "Enter") e.currentTarget.blur();
        if (e.key === "Escape") setDraft(null);
      }}
      onBlur={() => {
        const next = normalizeAge(draft ?? "");
        setDraft(null);
        if (next !== null && next !== age) onChange(next, "push");
      }} />
    <span>{invalid ? "Use 1+" : "years"}</span>
  </>;
}

export function AgeSlider({ age, onChange, marks = [] }: { age: number; onChange: SetAge; marks?: Mark[] }) {
  const [focusedEnd, setFocusedEnd] = useState<number | null>(null);
  const end = Math.max(300, age, focusedEnd ?? 0);
  return <div className="age-track">
    <input id="gd-age" aria-label="Age slider" aria-valuetext={age + " years"} type="range"
      onFocus={() => setFocusedEnd(end)}
      onBlur={() => setFocusedEnd(null)}
      min={0} max={position(end)} step={1} value={position(age)}
      onKeyDown={event => {
        if (!event.key.startsWith("Arrow")) return;
        event.preventDefault();
        const older = event.key === "ArrowUp" || event.key === "ArrowRight";
        onChange(Math.max(1, Math.min(end, age + (older ? 1 : -1))), "replace");
      }}
      onChange={e => onChange(years(e.target.valueAsNumber), "replace")} />
    {marks.map((mark, i) => <button key={i} className="age-mark" aria-label={mark.label} title={mark.label} onClick={mark.open}
      style={{ "--at": position(Math.min(mark.year, end)) / position(end) } as CSSProperties}/>)}
  </div>;
}

export function StepBack({ age, onChange }: { age: number; onChange: SetAge }) {
  return <button disabled={age <= 1} title="Step back one year" onClick={() => onChange(age - 1, "push")}>−1y</button>;
}

export function StepForward({ age, onChange }: { age: number; onChange: SetAge }) {
  return <button title="Step forward one year" onClick={() => onChange(age + 1, "push")}>+1y</button>;
}

export function Milestones({ age, onChange }: { age: number; onChange: SetAge }) {
  return <>{[10,40,80,150,250].map(n =>
    <button key={n} aria-pressed={age === n} onClick={() => onChange(n, "push")}>{n}y</button>)}</>;
}

export function AgeDial({ age, onChange, marks }: { age: number; onChange: SetAge; marks?: Mark[] }) {
  return <div className="age">
    <div className="line">
      <StepBack age={age} onChange={onChange}/>
      <AgeNumber age={age} onChange={onChange}/>
      <StepForward age={age} onChange={onChange}/>
    </div>
    <AgeSlider age={age} onChange={onChange} marks={marks}/>
    <div className="milestones line"><Milestones age={age} onChange={onChange}/></div>
  </div>;
}

/** What the stage controls hold, under the tree on a wide screen and in a
 *  phone's sheets (`Phone.tsx`). */
export interface StageControls {
  age: number;
  setAge(age: number, mode?: "push" | "replace"): void;
  seed: string;
  setSeed(text: string): void;
  commitSeed?: () => void;
  reroll(): void;
  view: View;
  setView(view: View): void;
  frame(): void;
  scene: SceneRow | null;
  wind(value: number): void;
  track: WindTrack;
  gust(): void;
  blow(points: Point[] | "replay"): void;
  busy: boolean;
  continuing: boolean;
  canContinue: boolean;
  toggleGrowth(): void;
  play(mode: "grow" | "year"): void;
  progress: string | null;
  marks?: Mark[];
}

export function GrowOn(p: StageControls) {
  return <button className="accent continue-growth" disabled={!p.continuing && (p.busy || !p.canContinue)}
    onClick={p.toggleGrowth}>
    <Icon name={p.continuing ? "pause" : "grow"}/>{p.continuing ? "Pause" : "Grow from here"}
  </button>;
}

export function Replays(p: StageControls) {
  return <>
    <button title="Replay from year 1 to the selected age" disabled={p.busy} onClick={() => p.play("grow")}><Icon name="replay"/>Grow In</button>
    <button disabled={p.busy} onClick={() => p.play("year")}><Icon name="play"/>Play Year</button>
  </>;
}

export function WindSlider(p: StageControls) {
  const wind = Math.round((p.scene?.windStrength ?? 0) * 100);
  return <label className="line"><Icon name="wind"/>Wind
    <input type="range" min={0} max={100} disabled={!p.scene} value={wind}
      onChange={event => p.wind(event.target.valueAsNumber / 100)} />
    <span>{wind}%</span>
  </label>;
}

export function SeedLine(p: StageControls) {
  return <div className="line">
    <label htmlFor="gd-seed">Seed</label>
    <input id="gd-seed" type="text" inputMode="numeric" value={p.seed} aria-invalid={normalizeSeed(p.seed) === null}
      onChange={e => p.setSeed(e.target.value)}
      onBlur={() => p.commitSeed?.()}
      onKeyDown={e => { if (e.key === "Enter") { p.commitSeed?.(); e.currentTarget.blur(); } }} />
    <button onClick={p.reroll}><Icon name="dice"/>Reroll</button>
  </div>;
}

export function ViewSegment(p: StageControls) {
  return <div className="segment" role="group" aria-label="Tree view">
    {(["whole", "bare", "leaf"] as const).map(v =>
      <button key={v} aria-pressed={v === p.view} onClick={() => p.setView(v)}>{v}</button>)}
  </div>;
}

export function Reframe(p: StageControls) {
  return <button onClick={p.frame}><Icon name="frame"/>Reframe</button>;
}

export function Dock(p: StageControls) {
  return <section className="dock glass" aria-label="Stage controls">
    <AgeDial age={p.age} onChange={p.setAge} marks={p.marks} />
    <div className="motion">
      <GrowOn {...p}/>
      <div className="line"><Replays {...p}/></div>
      <WindSlider {...p}/>
    </div>
    <div className="specimen">
      <SeedLine {...p}/>
      <div className="line">
        <select aria-label="view" value={p.view} onChange={event => p.setView(event.target.value as View)}>
          <option value="whole">Whole</option><option value="bare">Bare</option><option value="leaf">Leaf</option>
        </select>
        <ViewSegment {...p}/>
        <Reframe {...p}/>
      </div>
    </div>
    {p.progress && <span role="status" className="progress glass">{p.progress}</span>}
  </section>;
}
