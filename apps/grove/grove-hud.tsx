import {
  FOREST_SCALES,
  type CameraPreset,
  type CameraPresetId,
  type ForestScale,
} from "./grove-camera";

export type TierMode = "auto" | "hero" | "mid" | "far";

export const TIER_MODES: readonly { id: TierMode; label: string }[] = [
  { id: "auto", label: "Auto Tiered" },
  { id: "hero", label: "All Hero" },
  { id: "mid", label: "All Mid" },
  { id: "far", label: "All Far" },
];

export interface ForestFrameStats {
  drawCalls: number;
  triangles: number;
  foliageInstances: number;
  hero: number;
  mid: number;
  far: number;
  culled: number;
  shadowCached: boolean;
  skipped?: boolean;
}

export interface HudMetrics {
  fps: number;
  frameMs: number;
  gpuMb: number;
  stats: ForestFrameStats;
}

export const EMPTY_STATS: ForestFrameStats = {
  drawCalls: 0,
  triangles: 0,
  foliageInstances: 0,
  hero: 0,
  mid: 0,
  far: 0,
  culled: 0,
  shadowCached: false,
};

export interface BuildProgress {
  current: number;
  total: number;
  label: string;
}

interface GroveHudProps {
  hud: HudMetrics;
  totalLeaves: number;
  progress: BuildProgress | null;
  forestScale: ForestScale;
  cameraPresets: Record<CameraPresetId, CameraPreset>;
  activeCamera: CameraPresetId | null;
  tierMode: TierMode;
  windStrength: number;
  sunAzimuth: number;
  onSelectScale: (scale: ForestScale) => void;
  onSelectCamera: (id: CameraPresetId) => void;
  onSelectTier: (mode: TierMode) => void;
  onWindChange: (value: number) => void;
  onSunChange: (value: number) => void;
  onNewSeeds: () => void;
}

function formatCompact(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(2)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(n);
}

export function GroveHud(props: GroveHudProps) {
  const {
    hud,
    totalLeaves,
    progress,
    forestScale,
    cameraPresets,
    activeCamera,
    tierMode,
    windStrength,
    sunAzimuth,
    onSelectScale,
    onSelectCamera,
    onSelectTier,
    onWindChange,
    onSunChange,
    onNewSeeds,
  } = props;

  return (
    <>
      <div className="grove-glass grove-stats">
        <span className="grove-metric">
          <span className="grove-metric-strong">{Math.round(hud.fps)} FPS</span>
          <span className="grove-metric-dim">{hud.frameMs.toFixed(1)} ms</span>
        </span>

        <span className="grove-divider" />

        <span className="grove-tiers" title="Trees by LOD tier: Hero / Mid / Far / Culled">
          <span className="grove-badge grove-badge-h">H {hud.stats.hero}</span>
          <span className="grove-badge grove-badge-m">M {hud.stats.mid}</span>
          <span className="grove-badge grove-badge-f">F {hud.stats.far}</span>
          <span className="grove-badge grove-badge-c">C {hud.stats.culled}</span>
        </span>

        <span className="grove-divider" />

        <span className="grove-metric">
          <span className="grove-metric-strong">{formatCompact(hud.stats.foliageInstances)}</span>
          <span className="grove-metric-dim">/ {formatCompact(totalLeaves)} leaves</span>
        </span>

        <span className="grove-metric">
          <span className="grove-metric-strong">{hud.stats.drawCalls}</span>
          <span className="grove-metric-dim">draws</span>
        </span>

        <span className="grove-metric" title="Resident GPU buffer VRAM across arenas, tables, and Hero pool">
          <span className="grove-metric-strong">{hud.gpuMb.toFixed(1)}</span>
          <span className="grove-metric-dim">MB VRAM</span>
        </span>

        <span
          className={`grove-pill ${
            hud.stats.shadowCached ? "grove-pill-cached" : "grove-pill-live"
          }`}
        >
          {hud.stats.shadowCached ? "Shadow cached" : "Shadow updated"}
        </span>
      </div>

      {progress && (
        <div className="grove-glass grove-status">
          <div className="grove-status-text">
            {progress.current === 0
              ? progress.label
              : progress.total > 8
                ? `Generating ${progress.current} / ${progress.total} unique trees…`
                : `Growing tree ${progress.current}/${progress.total} (${progress.label})…`}
          </div>
          <div className="grove-bar">
            <div
              className="grove-bar-fill"
              style={{ width: `${(progress.current / progress.total) * 100}%` }}
            />
          </div>
        </div>
      )}

      <div className="grove-glass grove-controls">
        <div className="grove-row">
          <div className="grove-group" role="group" aria-label="Forest tree count">
            <span className="grove-group-label">Trees</span>
            {FOREST_SCALES.map((scale) => (
              <button
                key={scale}
                type="button"
                className={`grove-btn ${forestScale === scale ? "grove-btn-active" : ""}`}
                onClick={() => onSelectScale(scale)}
              >
                {scale}
              </button>
            ))}
          </div>

          <div className="grove-group" role="group" aria-label="Camera presets">
            {(Object.keys(cameraPresets) as CameraPresetId[]).map((id) => (
              <button
                key={id}
                type="button"
                className={`grove-btn ${activeCamera === id ? "grove-btn-active" : ""}`}
                onClick={() => onSelectCamera(id)}
              >
                {cameraPresets[id].label}
              </button>
            ))}
          </div>

          <div className="grove-group" role="group" aria-label="LOD tier mode">
            {TIER_MODES.map((m) => (
              <button
                key={m.id}
                type="button"
                className={`grove-btn ${tierMode === m.id ? "grove-btn-active" : ""}`}
                onClick={() => onSelectTier(m.id)}
              >
                {m.label}
              </button>
            ))}
          </div>
        </div>

        <div className="grove-row">
          <label className="grove-slider">
            <span>Wind</span>
            <input
              type="range"
              min={0}
              max={1}
              step={0.01}
              value={windStrength}
              onChange={(e) => onWindChange(Number(e.target.value))}
            />
            <span className="grove-slider-val">{windStrength.toFixed(2)}</span>
          </label>

          <label className="grove-slider">
            <span>Sun</span>
            <input
              type="range"
              min={0}
              max={360}
              step={1}
              value={sunAzimuth}
              onChange={(e) => onSunChange(Number(e.target.value))}
            />
            <span className="grove-slider-val">{Math.round(sunAzimuth)}°</span>
          </label>

          <button
            type="button"
            className="grove-btn grove-btn-action"
            onClick={onNewSeeds}
          >
            New Seeds
          </button>
        </div>

        <div className="grove-hint">
          Drag to orbit · Right-drag or Shift+drag to pan · Scroll to zoom · WASD + QE to fly
        </div>
      </div>
    </>
  );
}
