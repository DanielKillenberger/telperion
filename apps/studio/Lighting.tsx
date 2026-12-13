import type { FrameStats, SceneRow, TimingReport } from "@telperion/render";
import { SceneColorPicker } from "./ColorPicker";
import { groupSceneKeys } from "./color";
import { NumberBox } from "./dials";
import { describeTiming } from "@telperion/render/timing";

const moods = {
  Daylight: [135, 30, 3.064, 2.854, 2.374, 0.6],
  "Golden Hour": [72, 12, 5.6, 2.6, 1.1, 1.5],
  Overcast: [135, 55, 0.8, 0.86, 0.94, 0.1],
  Backlit: [190, 22, 4, 3.8, 3.2, 1],
};

export function Lighting({ scene, change }: { scene: SceneRow; change: (patch: SceneRow) => void }) {
  const groups = new Map<string, string[]>();
  for (const key of Object.keys(scene)) {
    const group = key.match(/^(sun|sky|ground|wind)/)?.[0] ?? "Haze & shadows";
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group)!.push(key);
  }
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
    {Array.from(groups, ([title, keys]) => <details className="section" key={title}>
      <summary>{title}</summary>
      {groupSceneKeys(keys, scene).map(item => item.kind === "color"
        ? <SceneColorPicker key={item.id} triple={item} scene={scene} change={change} />
        : <label key={item.key} className="line dial">
          {item.key.replace(/[A-Z]/g, c => " " + c.toLowerCase())}
          <NumberBox value={scene[item.key]} change={raw => {
            if (raw && Number.isFinite(Number(raw))) change({ [item.key]: Number(raw) });
          }} />
        </label>)}
    </details>)}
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
