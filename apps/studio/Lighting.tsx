import { useEffect, useRef } from "react";
import type { FrameStats, SceneRow, TimingReport } from "@telperion/render";
import { SceneColorPicker } from "./ColorPicker";
import { groupSceneKeys } from "./color";
import { NumberBox } from "./dials";
import { describeTiming } from "@telperion/render/timing";

// Retained across tab unmounts in a live browser session (populated only in useEffect, never during SSR).
let sessionBaseline: SceneRow | null = null;
const sessionHdrIds = new Set<string>();

const moods = {
  Daylight: [135, 30, 3.064, 2.854, 2.374, 0.6],
  "Golden Hour": [72, 12, 5.6, 2.6, 1.1, 1.5],
  Overcast: [135, 55, 0.8, 0.86, 0.94, 0.1],
  Backlit: [190, 22, 4, 3.8, 3.2, 1],
};

export function Lighting({
  scene,
  change,
  defaults,
}: {
  scene: SceneRow;
  change: (patch: SceneRow) => void;
  defaults?: SceneRow;
}) {
  const initialRef = useRef<SceneRow>(scene);
  const baseline = defaults ?? sessionBaseline ?? initialRef.current;
  const hdrIdsRef = useRef<Set<string>>(new Set(sessionHdrIds));
  const groups = new Map<string, string[]>();
  for (const key of Object.keys(scene)) {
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
    <h2>Lighting mood</h2>
    <div className="cards moods">{Object.entries(moods).map(([title, values]) => {
      const [sunAzimuth, sunElevation, sunRed, sunGreen, sunBlue, skyGlow] = values;
      const patch = { sunAzimuth, sunElevation, sunRed, sunGreen, sunBlue, skyGlow };
      return <button key={title} onClick={() => change(patch)}
        aria-pressed={Object.entries(patch).every(([k,v]) => Math.abs(scene[k]-v) < 0.0001)}>{title}</button>;
    })}</div>
    {["sunAzimuth", "sunElevation"].map((key,i) =>
      <label className="dial" key={key}>
        {i ? "Sun elevation" : "Sun direction"} <span>{scene[key]}°</span>
        <input type="range" min={0} max={i ? 90 : 360} value={scene[key]}
          onChange={event => change({ [key]: event.target.valueAsNumber })}/>
      </label>)}
    {grouped.map(([title, items]) => (
      <details className="section" key={title}>
        <summary>{title}</summary>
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
