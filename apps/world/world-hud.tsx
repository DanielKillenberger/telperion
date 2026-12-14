import { PRESETS } from "telperion/presets";
import { studioLink } from "./bridge";
import { tools, type Tool } from "./view";
import type { World } from "./world";

const icons: Record<Tool, string> = {
  Fell: "M4 21 17 4M10 6l4-4 8 7-5 6-3-6z",
  Plant: "M12 22V12Q4 13 3 5q9-1 9 7 0-10 10-10-1 10-10 10M5 22q7-6 14 0",
  Prune: "M8 16 20 3M16 16 4 3M9 18a3 3 0 1 0-6 0 3 3 0 0 0 6 0M21 18a3 3 0 1 0-6 0 3 3 0 0 0 6 0",
  Walk: "M7 12V5a1.5 1.5 0 0 1 3 0v6-8a1.5 1.5 0 0 1 3 0v8-6a1.5 1.5 0 0 1 3 0v7-4a1.5 1.5 0 0 1 3 0v7a7 7 0 0 1-12 5l-5-8q0-3 5 0",
  Inspect: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v6M12 7v.5",
};

function Card({ world: w, index }: { world: World; index: number }) {
  const { stand: s } = w;
  const { id, age } = s.placed.get(index)!;
  const { params, name } = s.trees[id];
  const height = w.renderer.treeDiagnostics()[2 * index];
  const link = studioLink({ ...params, family: { ...params.family, age } });
  return (
    <article className="glass">
      <button aria-label="Close" className="close" onClick={() => w.choose("Inspect")}>
        ×
      </button>
      <strong>{name}</strong>
      <p>
        Seed {params.seed} · {age} yr · {height.toFixed(1)} m
      </p>
      <p>
        Estimated light {Math.round(100 * s.light(id))}% · {s.growth.crown(id)?.leaf_area.toFixed(1)} m²
        leaves
      </p>
      <a href={link}>Open in Tree Studio</a>
      <button disabled={w.exporting} onClick={() => void w.download(index)}>
        {w.exporting ? "Exporting…" : "Export GLB"}
      </button>
      <small>Studio and GLB use the seed and traits, without forest competition or cuts.</small>
    </article>
  );
}

export function Hud({ world: w }: { world: World }) {
  const { stand: s, view: v } = w;
  return (
    <>
      <header>
        <nav className="glass">
          <a href="./index.html">Tree Studio</a>
          <strong>Living Forest</strong>
        </nav>
        <div className="weather glass">
          <select aria-label="Season" value={w.season} onChange={(e) => w.mood(e.target.value)}>
            {["Spring", "Summer", "Autumn", "Winter"].map((x) => (
              <option key={x}>{x}</option>
            ))}
          </select>
          <select aria-label="Wind" value={w.wind} onChange={(e) => w.mood(w.season, e.target.value)}>
            {["Calm", "Breeze", "Storm"].map((x) => (
              <option key={x}>{x}</option>
            ))}
          </select>
          <select
            aria-label="X-Ray"
            value={v.xray}
            onChange={(e) => {
              v.xray = e.target.value;
              w.update();
            }}
          >
            <option value="Off">X-Ray</option>
            <option>Light / Shade</option>
            <option>LOD Tiers</option>
            <option>Capsules</option>
          </select>
          <button onClick={() => w.demo()} disabled={!s.settled}>
            ▷ Demo
          </button>
        </div>
        <aside>
          <strong>{s.placed.size - s.fallen.size} unique trees</strong>
          <span>0 clones · 0 billboards</span>
          <span>
            Year {s.year} · {w.manual ? "Manual frame" : w.fps + " FPS"}
          </span>
        </aside>
      </header>
      <footer>
        {w.selected !== undefined && <Card world={w} index={w.selected} />}
        {v.tool === "Plant" && (
          <label className="glass">
            Plant
            <select
              value={w.species}
              onChange={(e) => {
                w.species = e.target.value;
                w.update();
              }}
            >
              {PRESETS.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
              <option value="studio">My Studio Tree</option>
            </select>
          </label>
        )}
        {w.message ? (
          <output>{w.message}</output>
        ) : v.xray !== "Off" ? (
          <output>
            {v.xray === "LOD Tiers"
              ? "Coral · Hero   /   Gold · Mid   /   Blue · Far"
              : v.xray === "Capsules"
                ? "Contact spheres · Fell or walk"
                : "Gold · Sun   /   Mint · Partial   /   Violet · Shade"}
          </output>
        ) : v.tool === "Walk" ? (
          <output>WASD or drag up to walk · Brush branches</output>
        ) : v.tool === "Fell" ? (
          <output>Tap to fell downhill · Drag to aim</output>
        ) : v.tool === "Prune" ? (
          <output>Tap a tree to top its crown</output>
        ) : null}
        <div className="tools glass">
          {tools.map((tool, i) => (
            <button
              key={tool}
              title={tool + " (" + (i + 1) + ")"}
              aria-pressed={tool === v.tool}
              onClick={() => w.choose(tool)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d={icons[tool]} />
              </svg>
              {tool}
            </button>
          ))}
        </div>
        <div className="time glass">
          <button
            className="play"
            onClick={() => {
              if (s.playing) s.pause();
              else s.play();
              w.update();
            }}
          >
            {s.playing ? "Pause" : "Play"}
          </button>
          {[1, 5, 10].map((n) => (
            <button key={n} disabled={!s.settled || s.playing} onClick={() => s.advance(n)}>
              +{n} yr
            </button>
          ))}
          <button onClick={() => w.reset(s.density)}>Reset</button>
          <select aria-label="Density" value={s.density} onChange={(e) => w.reset(Number(e.target.value))}>
            {[64, 256, 512, 1024].map((n) => (
              <option key={n} value={n}>
                {n.toLocaleString("en-US")}
              </option>
            ))}
          </select>
        </div>
      </footer>
    </>
  );
}
