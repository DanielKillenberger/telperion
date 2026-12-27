import { InspectLod, useInspection } from "@telperion/render/inspect";

import type { BuildProgress, HudMetrics } from "@telperion/render/metrics";

export type LandscapeDensity = 8 | 64 | 256 | 512 | 1024;
export const LANDSCAPE_DENSITIES: readonly LandscapeDensity[] = [64, 256, 512, 1024];

// The first eight trees stand along the flight path. The other counts add woodland.
const PHONE_DENSITIES = [8, ...LANDSCAPE_DENSITIES] as const;

export function forestStart(requested: number, phone: boolean) {
  const choices = phone ? PHONE_DENSITIES : LANDSCAPE_DENSITIES;
  const density = choices.find(count => count === requested) ?? (phone ? PHONE_DENSITIES[0] : 256);
  return { density, workers: phone ? 2 : undefined };
}

export type LandscapeMood = "golden" | "mist" | "noon";
export const LANDSCAPE_MOODS: readonly { id: LandscapeMood; label: string; shortLabel: string }[] = [
  { id: "golden", label: "Warm sun", shortLabel: "Warm sun" },
  { id: "mist", label: "Morning Mist", shortLabel: "Mist" },
  { id: "noon", label: "Clear Noon", shortLabel: "Noon" },
];

export interface TourChapter {
  readonly id: string;
  readonly label: string;
  readonly timeS: number;
}

export const TOUR_CHAPTERS: readonly TourChapter[] = [
  { id: "aerial", label: "Valley View", timeS: 0 },
  { id: "descent", label: "Ridge Descent", timeS: 8 },
  { id: "creek", label: "Creekside", timeS: 16 },
  { id: "finale", label: "Crane Finale", timeS: 24 },
];

export interface LandscapeProgress extends BuildProgress {
  annual?: boolean;
}

interface LandscapeHudProps {
  inspection: ReturnType<typeof useInspection>;
  hud: HudMetrics;
  debug?: boolean;
  progress: LandscapeProgress | null;
  presented?: boolean;
  density: LandscapeDensity;
  phone?: boolean;
  mood: LandscapeMood;
  windField: boolean;
  onToggleWindField: () => void;
  onGust: () => void;
  windStrength: number;
  tourPlaying: boolean;
  tourTime: number;
  duration: number;
  hudHidden: boolean;
  onToggleTour: () => void;
  onSeekTour: (timeS: number) => void;
  onSelectDensity: (density: LandscapeDensity) => void;
  onSelectMood: (mood: LandscapeMood) => void;
  onWindChange: (value: number) => void;
  onToggleHud: () => void;
}

function activeChapterId(timeS: number): string {
  let active = TOUR_CHAPTERS[0].id;
  for (const ch of TOUR_CHAPTERS) {
    if (timeS >= ch.timeS - 0.1) active = ch.id;
  }
  return active;
}

function PlayIcon() {
  return (
    <svg width="13" height="13" viewBox="0 0 14 14" fill="currentColor" aria-hidden="true">
      <path d="M3.2 2.1a.7.7 0 0 1 1.06-.6l7.8 4.9a.7.7 0 0 1 0 1.2l-7.8 4.9a.7.7 0 0 1-1.06-.6V2.1Z" />
    </svg>
  );
}

function PauseIcon() {
  return (
    <svg width="13" height="13" viewBox="0 0 14 14" fill="currentColor" aria-hidden="true">
      <rect x="2.6" y="2" width="3.2" height="10" rx="1" />
      <rect x="8.2" y="2" width="3.2" height="10" rx="1" />
    </svg>
  );
}

export function LandscapeHud(props: LandscapeHudProps) {
  const {
    hud,
    progress, presented = true,
    density,
    mood,
    windField,
    onToggleWindField,
    onGust,
    windStrength,
    tourPlaying,
    tourTime,
    duration,
    hudHidden,
    onToggleTour,
    onSeekTour,
    onSelectDensity,
    onSelectMood,
    onWindChange,
    onToggleHud,
  } = props;

  if (hudHidden) {
    return (
      <div className="ls-top-bar ls-top-bar-collapsed">
        <button
          type="button"
          className="ls-glass ls-cinema-restore"
          onClick={onToggleHud}
          title="Show HUD (H)"
        >
          <span>Show HUD</span>
          <kbd className="ls-kbd">H</kbd>
        </button>
      </div>
    );
  }

  const chapter = activeChapterId(tourTime);

  return (
    <>
      {props.debug && <header className="ls-top-bar">
        <div className="ls-glass ls-telemetry" aria-label="Live renderer telemetry">
          <span className="ls-metric">
            <span className="ls-metric-strong">{Math.round(hud.fps)} FPS</span>
            <span className="ls-metric-dim ls-desktop-only">{hud.frameMs.toFixed(1)} ms</span>
          </span>

          <span className="ls-sep" />

          <span className="ls-metric">
            <span className="ls-metric-strong">{hud.stats.drawCalls}</span>
            <span className="ls-metric-dim">draws</span>
          </span>

          <span className="ls-sep" />

          <span className="ls-tiers" title="Trees by LOD tier: Hero / Mid / Far / Culled">
            <span className="ls-badge ls-badge-h">H {hud.stats.hero}</span>
            <span className="ls-badge ls-badge-m">M {hud.stats.mid}</span>
            <span className="ls-badge ls-badge-f">F {hud.stats.far}</span>
            <span className="ls-badge ls-badge-c">C {hud.stats.culled}</span>
          </span>

          <span className="ls-sep ls-desktop-only" />

          <span
            className="ls-metric ls-desktop-only"
            title="Resident GPU buffer VRAM across terrain, arenas, tables, and Hero pool"
          >
            <span className="ls-metric-strong">{hud.gpuMb.toFixed(1)}</span>
            <span className="ls-metric-dim">MB VRAM</span>
          </span>

          <span className="ls-sep" />

          <span className="ls-metric" title="Cinematic fly-through time">
            <span className="ls-metric-strong">{tourTime.toFixed(1)}</span>
            <span className="ls-metric-dim">/ {duration.toFixed(1)}s</span>
          </span>
        </div>

        <nav className="ls-glass ls-actions" aria-label="Views and display">
          <button
            type="button"
            className="ls-btn ls-hide-btn"
            onClick={onToggleHud}
            title="Hide HUD for borderless cinema (H)"
          >
            <span>Hide</span>
            <kbd className="ls-kbd ls-desktop-only">H</kbd>
          </button>
        </nav>
      </header>}

      <div className="valley-wait" role="status" aria-hidden={presented}>
        <div><h1>Telperion Valley</h1><p>{!presented && (progress?.label || "Preparing the valley…")}</p></div>
      </div>
      {progress && progress.current > 0 && (
        <div
          className={`ls-glass ls-status${progress.current === progress.total ? " ls-status-done" : ""}`}
          role="status"
          aria-live="polite"
        >
          <div className="ls-status-row">
            <span className="ls-status-text">
              {progress.current === 0 || progress.annual
                ? progress.label
                : `Growing ${progress.current} / ${progress.total} unique trees…`}
            </span>
            {progress.current > 0 && (
              <span className="ls-status-pct">
                {Math.floor((progress.current / progress.total) * 100)}%
              </span>
            )}
          </div>
          <div className="ls-bar">
            <div
              className="ls-bar-fill"
              style={{ width: `${(progress.current / Math.max(1, progress.total)) * 100}%` }}
            />
          </div>
        </div>
      )}

      <section inert={progress?.current === 0} className="ls-dock-shell" aria-label="Landscape controls">
        <div className="ls-glass ls-dock">
          <div className="ls-transport">
            <button
              type="button"
              className={`ls-play-btn ${tourPlaying ? "ls-play-btn-playing" : "ls-play-btn-paused"}`}
              onClick={onToggleTour}
              aria-pressed={tourPlaying}
            >
              {tourPlaying ? <PauseIcon /> : <PlayIcon />}
              <span>{tourPlaying ? "Free look" : "Play tour"}</span>

            </button>

          </div>
          <select className="ls-light" aria-label="Light" value={mood} onChange={e => onSelectMood(e.target.value as LandscapeMood)}>
            {LANDSCAPE_MOODS.map(m => <option value={m.id} key={m.id}>{m.label}</option>)}
          </select>

          <div className="ls-controls-row ls-wind">
            <label className="ls-slider">
              <span className="ls-slider-label">Wind</span>
              <input
                type="range"
                min={0}
                max={1}
                step={0.01}
                value={windStrength}
                onChange={(e) => onWindChange(Number(e.target.value))}
              />
              <span className="ls-slider-val">{Math.round(windStrength * 100)}%</span>
            </label>
            {props.debug && <><button type="button" className={windField ? "ls-btn ls-btn-active" : "ls-btn"}
              aria-pressed={windField} onClick={onToggleWindField}>Wind field</button>
            <button type="button" className="ls-btn" onClick={onGust}>Send gust</button></>}
          </div>

          <button className="ls-btn ls-options" popoverTarget="valley-options">More</button>
          <div id="valley-options" className="ls-glass" popover="auto">
            <label className="ls-small-wind ls-slider">Wind
              <input type="range" min={0} max={1} step={0.01} value={windStrength}
                onChange={e => onWindChange(Number(e.target.value))}/>
              {Math.round(windStrength * 100)}%
            </label>
            <strong>Tour stops</strong>
              <div className="ls-scrubber-track">
                <input
                  type="range"
                  className="ls-scrubber"
                  aria-label="Fly-through timeline"
                  min={0}
                  max={duration}
                  step={0.05}
                  value={tourTime}
                  onChange={(e) => onSeekTour(Number(e.target.value))}
                />
              </div>

              <div className="ls-chapters" role="group" aria-label="Fly-through chapters">
                {TOUR_CHAPTERS.map((ch) => (
                  <button
                    key={ch.id}
                    type="button"
                    className={`ls-chapter ${chapter === ch.id ? "ls-chapter-active" : ""}`}
                    onClick={() => onSeekTour(ch.timeS)}
                  >
                    <span>{ch.label}</span>
                    <span className="ls-chapter-time">{ch.timeS}s</span>
                  </button>
                ))}
              </div>
            {props.phone && <p className="ls-memory">More trees need more memory.</p>}
            <div className="ls-controls-row">
            <div className="ls-group" role="group" aria-label="Forest density">
              <span className="ls-group-label">Trees</span>
              {(props.phone ? PHONE_DENSITIES : LANDSCAPE_DENSITIES).map((count) => (
                <button
                  key={count}
                  type="button"
                  className={`ls-btn ${density === count ? "ls-btn-active" : ""}`}
                  onClick={() => onSelectDensity(count)}
                >
                  {count}
                </button>
              ))}
            </div>

            <button type="button" className="ls-btn ls-regrow" onClick={() => onSelectDensity(density)}>
              Regrow
            </button>
            </div>
          </div>
          {props.debug && <InspectLod {...props.inspection}/>}
          {props.debug && <div className="ls-hint ls-desktop-only">
            <span className={`ls-mode-dot ${tourPlaying ? "ls-mode-tour" : "ls-mode-free"}`} />
            {tourPlaying
              ? "Cinematic Tour · Drag, scroll, or press WASD to take free-fly control"
              : "Free-Fly · Drag look · Right-drag or Shift+drag pan · Scroll dolly · WASD + QE fly"}
          </div>}
        </div>
      </section>
    </>
  );
}
