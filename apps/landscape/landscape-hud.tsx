import { InspectLod, useInspection } from "@telperion/render/inspect";
import type { CSSProperties } from "react";

import type { BuildProgress, HudMetrics } from "@telperion/render/metrics";

export type LandscapeDensity = 64 | 256 | 512 | 1024;
export const LANDSCAPE_DENSITIES: readonly LandscapeDensity[] = [64, 256, 512, 1024];

export type LandscapeMood = "golden" | "mist" | "noon";
export const LANDSCAPE_MOODS: readonly { id: LandscapeMood; label: string; shortLabel: string }[] = [
  { id: "golden", label: "Golden Hour", shortLabel: "Golden" },
  { id: "mist", label: "Morning Mist", shortLabel: "Mist" },
  { id: "noon", label: "Clear Noon", shortLabel: "Noon" },
];

export interface TourChapter {
  readonly id: string;
  readonly label: string;
  readonly timeS: number;
}

export const TOUR_CHAPTERS: readonly TourChapter[] = [
  { id: "aerial", label: "Wide Aerial", timeS: 0 },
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
  progress: LandscapeProgress | null;
  density: LandscapeDensity;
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
    progress,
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
  const pct = duration > 0 ? Math.min(100, Math.max(0, (tourTime / duration) * 100)) : 0;
  const scrubberStyle = { "--ls-pct": `${pct.toFixed(2)}%` } as CSSProperties;

  return (
    <>
      <header className="ls-top-bar">
        <nav className="ls-glass ls-breadcrumbs" aria-label="Breadcrumb">
          <a className="ls-crumb-link" href="/">
            Studio
          </a>
          <span className="ls-crumb-sep" aria-hidden="true">
            ›
          </span>
          <span className="ls-crumb-current" aria-current="page">
            Landscape
          </span>
        </nav>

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
          <a className="ls-link" href="/grove">
            Grove
          </a>
          <a className="ls-link" href="/">
            Hero
          </a>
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
      </header>

      {progress && (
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

      <section className="ls-dock-shell" aria-label="Landscape controls">
        <div className="ls-glass ls-dock">
          <div className="ls-transport">
            <button
              type="button"
              className={`ls-play-btn ${tourPlaying ? "ls-play-btn-playing" : "ls-play-btn-paused"}`}
              onClick={onToggleTour}
              aria-pressed={tourPlaying}
            >
              {tourPlaying ? <PauseIcon /> : <PlayIcon />}
              <span>{tourPlaying ? "Pause" : "Play Tour"}</span>
              <kbd className="ls-kbd ls-desktop-only">Space</kbd>
            </button>

            <div className="ls-scrubber-col">
              <div className="ls-scrubber-track">
                <input
                  type="range"
                  className="ls-scrubber"
                  aria-label="Fly-through timeline"
                  min={0}
                  max={duration}
                  step={0.05}
                  value={tourTime}
                  style={scrubberStyle}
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
            </div>
          </div>

          <div className="ls-controls-row">
            <div className="ls-group" role="group" aria-label="Atmosphere mood">
              <span className="ls-group-label ls-desktop-only">Mood</span>
              {LANDSCAPE_MOODS.map((m) => (
                <button
                  key={m.id}
                  type="button"
                  className={`ls-btn ${mood === m.id ? "ls-btn-active" : ""}`}
                  onClick={() => onSelectMood(m.id)}
                >
                  <span className="ls-desktop-only">{m.label}</span>
                  <span className="ls-mobile-only">{m.shortLabel}</span>
                </button>
              ))}
            </div>

            <div className="ls-group" role="group" aria-label="Forest density">
              <span className="ls-group-label">Trees</span>
              {LANDSCAPE_DENSITIES.map((count) => (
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
              <span className="ls-slider-val">{windStrength.toFixed(2)}</span>
            </label>
            <button type="button" className={windField ? "ls-btn ls-btn-active" : "ls-btn"}
              aria-pressed={windField} onClick={onToggleWindField}>Wind field</button>
            <button type="button" className="ls-btn" onClick={onGust}>Send gust</button>
          </div>

          <InspectLod {...props.inspection}/>
          <div className="ls-hint ls-desktop-only">
            <span className={`ls-mode-dot ${tourPlaying ? "ls-mode-tour" : "ls-mode-free"}`} />
            {tourPlaying
              ? "Cinematic Tour · Drag, scroll, or press WASD to take free-fly control"
              : "Free-Fly · Drag look · Right-drag or Shift+drag pan · Scroll dolly · WASD + QE fly"}
          </div>
        </div>
      </section>
    </>
  );
}
