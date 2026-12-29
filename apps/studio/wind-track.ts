import type { SceneRow } from "@telperion/render";

export type Point = { time: number; strength: number };
type Target = { scene(): SceneRow; setScene(row: SceneRow): void };
export const PAST = 2000;
export const AHEAD = 6000;
const FADE = 200;

export function sample(line: Point[], time: number): number {
  const i = line.findIndex(p => p.time >= time);
  if (i < 0) return line[line.length - 1].strength;
  if (i === 0) return line[0].strength;
  const a = line[i - 1], b = line[i];
  return a.strength + (b.strength - a.strength) * (time - a.time) / (b.time - a.time);
}

// Moving back over part of a stroke replaces just that interval.
export function draw(points: Point[], previous: number, point: Point): Point[] {
  const lo = Math.min(previous, point.time), hi = Math.max(previous, point.time);
  return [...points.filter(p => p.time !== point.time && (p.time <= lo || p.time >= hi)), point]
    .sort((a, b) => a.time - b.time);
}

// Owned by Studio, so putting the sheet away leaves the wind blowing.
// Only the steady setting belongs to the scene Studio saves or shares.
export class WindTrack {
  private frame = 0;
  private line: Point[] = [];
  private playing: { stage: Target; steady: SceneRow } | null = null;
  stroke: Point[] = [];
  gustAt = -Infinity;
  changed?: () => void;

  scene(stage: Target) {
    return this.playing?.steady ?? stage.scene();
  }

  stop() {
    cancelAnimationFrame(this.frame);
    if (this.playing) this.playing.stage.setScene(this.playing.steady);
    this.playing = null;
    this.line = [];
    this.gustAt = -Infinity;
    this.changed?.();
  }

  strength(time: number, base: number) {
    return this.line.length ? sample(this.line, time) : base;
  }

  // The chart scrolls until the last change has left its history.
  get until() {
    return Math.max(this.gustAt + 3000, this.line.at(-1)?.time ?? -Infinity) + PAST;
  }

  gust() {
    this.gustAt = performance.now();
    this.changed?.();
  }

  play(stage: Target, steady: SceneRow, stroke?: Point[]) {
    cancelAnimationFrame(this.frame);
    const start = performance.now();
    const current = stage.scene().windStrength ?? 0;
    const base = steady.windStrength ?? 0;
    const history = this.line.filter(p => p.time < start);
    const first = history.findLastIndex(p => p.time <= start - PAST);
    this.line = [
      ...history.slice(Math.max(first, 0)),
      { time: start, strength: current },
      ...(stroke ?? []).map(p => ({ ...p, time: start + p.time })),
      { time: start + (stroke ? AHEAD : FADE), strength: base },
    ];
    if (stroke) this.stroke = stroke;
    this.playing = { stage, steady };
    const tick = () => {
      const now = performance.now();
      if (now >= this.line[this.line.length - 1].time) {
        stage.setScene(steady);
        this.playing = null;
      } else {
        stage.setScene({ ...steady, windStrength: sample(this.line, now) });
        this.frame = requestAnimationFrame(tick);
      }
    };
    this.frame = requestAnimationFrame(tick);
    this.changed?.();
  }
}
