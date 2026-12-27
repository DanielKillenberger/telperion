import { useEffect, useRef } from "react";
import type { FrameStats, SceneRow, TimingReport } from "@telperion/render";
import { SceneColorPicker } from "./ColorPicker";
import { groupSceneKeys } from "./color";
import { clearing } from "./explore/picture";
import { NumberBox } from "./dials";
import { describeTiming } from "@telperion/render/timing";

// Retained across tab unmounts in a live browser session (populated only in useEffect, never during SSR).
let sessionBaseline: SceneRow | null = null;
const sessionHdrIds = new Set<string>();

export interface LightingRig {
  readonly id: "daylight" | "overcast" | "backlight" | "low-sun" | "dusk";
  readonly label: string;
  readonly hint: string;
  readonly swatch: string;
  readonly patch: SceneRow;
}

export const LIGHTING_RIGS: readonly LightingRig[] = [
  {
    id: "daylight",
    label: "Daylight",
    hint: "Natural balanced daylight",
    swatch: "#fff5c6",
    patch: {
      sunAzimuth: 135,
      sunElevation: 30,
      sunRed: 3.064,
      sunGreen: 2.854,
      sunBlue: 2.374,
      skyZenithRed: 0.11,
      skyZenithGreen: 0.22,
      skyZenithBlue: 0.56,
      skyHorizonRed: 0.6,
      skyHorizonGreen: 0.7,
      skyHorizonBlue: 0.84,
      skyGlow: 0.6,
      volumetricFog: 0,
      volumetricHeight: 16,
      volumetricAnisotropy: 0.72,
    },
  },
  {
    id: "overcast",
    label: "Overcast",
    hint: "Soft diffuse sky showcasing volumetric crown depth and bark roughness",
    swatch: "#c7d3df",
    patch: {
      sunAzimuth: 135,
      sunElevation: 55,
      sunRed: 0.32,
      sunGreen: 0.34,
      sunBlue: 0.36,
      skyZenithRed: 0.46,
      skyZenithGreen: 0.5,
      skyZenithBlue: 0.56,
      skyHorizonRed: 0.74,
      skyHorizonGreen: 0.76,
      skyHorizonBlue: 0.8,
      skyGlow: 0.04,
      volumetricFog: 0,
      volumetricHeight: 16,
      volumetricAnisotropy: 0.72,
    },
  },
  {
    id: "backlight",
    label: "Backlight",
    hint: "Look through the crown toward the sun to see shafts of light between leaves",
    swatch: "#ffe19e",
    patch: {
      sunAzimuth: 305,
      sunElevation: 19,
      sunRed: 3.8,
      sunGreen: 3.4,
      sunBlue: 2.6,
      skyZenithRed: 0.1,
      skyZenithGreen: 0.21,
      skyZenithBlue: 0.54,
      skyHorizonRed: 0.68,
      skyHorizonGreen: 0.72,
      skyHorizonBlue: 0.82,
      skyGlow: 1.2,
      volumetricFog: 0.82,
      volumetricHeight: 16,
      volumetricAnisotropy: 0.72,
    },
  },
  {
    id: "low-sun",
    label: "Low sun",
    hint: "Golden light across the bark, with low beams and long dappled shadows",
    swatch: "#ffb85c",
    patch: {
      sunAzimuth: 52,
      sunElevation: 11,
      sunRed: 4.6,
      sunGreen: 2.45,
      sunBlue: 1.05,
      skyZenithRed: 0.09,
      skyZenithGreen: 0.17,
      skyZenithBlue: 0.44,
      skyHorizonRed: 0.82,
      skyHorizonGreen: 0.62,
      skyHorizonBlue: 0.44,
      skyGlow: 1.4,
      volumetricFog: 0.76,
      volumetricHeight: 16,
      volumetricAnisotropy: 0.72,
    },
  },
  { id: "dusk", label: "Dusk", hint: "The clearing at sunset", swatch: "#49727b", patch: clearing },
];

export function matchesLightingRig(scene: SceneRow | null, rig: LightingRig): boolean {
  if (!scene) return rig.id === "daylight";
  return Object.entries(rig.patch).every(
    ([k, v]) => typeof scene[k] === "number" && Math.abs(scene[k] - v) < 0.001,
  );
}

export function LightingRigSwitcher({
  scene,
  change,
  disabled = false,
}: {
  scene: SceneRow | null;
  change: (patch: SceneRow) => void;
  disabled?: boolean;
}) {
  return (
    <div className="glass lighting-rigs" role="group" aria-label="Lighting rig">
      {LIGHTING_RIGS.map((rig) => (
        <button
          key={rig.id}
          type="button"
          className={`rig-${rig.id}`}
          title={rig.hint}
          disabled={disabled || !scene}
          aria-pressed={matchesLightingRig(scene, rig)}
          onClick={() => change(rig.patch)}
        >
          <span className="rig-dot" style={{ background: rig.swatch }} aria-hidden="true" />
          {rig.label}
        </button>
      ))}
    </div>
  );
}

const fogParameters = {
  volumetricFog: ["Fog density", 0, 1, 0.01],
  volumetricHeight: ["Fog height (m)", 0.5, 200, 0.5],
  volumetricAnisotropy: ["Forward scattering", 0, 0.95, 0.01],
} as const;

export function Lighting({
  scene,
  change,
  defaults,
  wind,
}: {
  scene: SceneRow;
  change: (patch: SceneRow) => void;
  wind?: { enabled: boolean; toggle(): void; gust(): void };
  defaults?: SceneRow;
}) {
  const initialRef = useRef<SceneRow>(scene);
  const baseline = defaults ?? sessionBaseline ?? initialRef.current;
  const hdrIdsRef = useRef<Set<string>>(new Set(sessionHdrIds));
  const groups = new Map<string, string[]>();
  for (const key of Object.keys(scene)) {
    if (key in fogParameters) continue;
    const group = key.match(/^(sun|sky|ground|wind)/)?.[0] ?? "Haze & shadows";
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group)!.push(key);
  }
  const grouped = Array.from(groups, ([title, keys]) => {
    const items = groupSceneKeys(keys, scene, hdrIdsRef.current);
    for (const item of items) {
      if (item.kind === "color" && item.hdr) hdrIdsRef.current.add(item.id);
    }
    return [title, items] as const;
  });
  useEffect(() => {
    if (!defaults && !sessionBaseline) sessionBaseline = { ...initialRef.current };
    for (const id of hdrIdsRef.current) sessionHdrIds.add(id);
  }, [defaults, scene]);
  return <>
    <h2>Lighting rig</h2>
    <div className="cards moods">{LIGHTING_RIGS.map((rig) => (
      <button
        key={rig.id}
        type="button"
        title={rig.hint}
        onClick={() => change(rig.patch)}
        aria-pressed={matchesLightingRig(scene, rig)}
      >
        {rig.label}
      </button>
    ))}</div>
    {["sunAzimuth", "sunElevation"].map((key,i) =>
      <label className="dial" key={key}>
        {i ? "Sun elevation" : "Sun direction"} <span>{scene[key]}°</span>
        <input type="range" min={0} max={i ? 90 : 360} value={scene[key]}
          onChange={event => change({ [key]: event.target.valueAsNumber })}/>
      </label>)}
    <details className="section">
      <summary>Volumetric sunlight</summary>
      {Object.entries(fogParameters).map(([key, [label, min, max, step]]) =>
        <label className="dial" key={key}>
          {label} <span>{scene[key]}</span>
          <input type="range" min={min} max={max} step={step} value={scene[key]}
            onChange={event => change({ [key]: event.target.valueAsNumber })}/>
        </label>)}
    </details>
    {grouped.map(([title, items]) => (
      <details className="section" key={title}>
        <summary>{title}</summary>
        {title === "wind" && wind && <div className="line">
          <button type="button" aria-pressed={wind.enabled} onClick={wind.toggle}>Wind field</button>
          <button type="button" onClick={wind.gust}>Send gust</button>
        </div>}
        {items.map(item => item.kind === "color"
          ? <SceneColorPicker key={item.id} triple={item} scene={scene} baseline={baseline} change={change} />
          : <label key={item.key} className="line dial">
            {item.key.replace(/[A-Z]/g, c => " " + c.toLowerCase())}
            <NumberBox value={scene[item.key]} change={raw => {
              if (raw && Number.isFinite(Number(raw))) change({ [item.key]: Number(raw) });
            }} />
          </label>)}
      </details>
    ))}
  </>;
}

export function Telemetry({ stats, timing, measuring, run }: {
  stats: FrameStats | null;
  timing: TimingReport | null;
  measuring: boolean;
  run(): void;
}) {
  return <details className="section">
    <summary>GPU &amp; frame telemetry</summary>
    {stats && <p className="gd-note">{stats.drawCalls.toLocaleString()} scene draws, {stats.triangles.toLocaleString()} tris drawn, {stats.instances.toLocaleString()} instances drawn</p>}
    <button disabled={!stats || measuring} onClick={run}>{measuring ? "Timing…" : "Run GPU Timing"}</button>
    {measuring && <p>Keep this window at the same size.</p>}
    {timing && <p>{describeTiming(timing)}</p>}
  </details>;
}
