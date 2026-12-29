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

  // A change to the light must reach both the next wind frame and the
  // scene restored at the end, without replacing the current strength.
  apply(stage: Target, patch: SceneRow) {
    const steady = { ...this.scene(stage), ...patch };
    if (this.playing && patch.windStrength === undefined) {
      stage.setScene({ ...steady, windStrength: stage.scene().windStrength });
      this.playing.steady = steady;
    } else {
      stage.setScene(steady);
      if (patch.windStrength !== undefined) this.stop(false);
    }
    return steady;
  }

  stop(restore = true) {
    cancelAnimationFrame(this.frame);
    if (restore && this.playing) this.playing.stage.setScene(this.playing.steady);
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

  play(stage: Target, steady: SceneRow, stroke?: Point[] | "replay") {
    cancelAnimationFrame(this.frame);
    const start = performance.now();
    const current = stage.scene().windStrength ?? 0;
    const base = steady.windStrength ?? 0;
    if (Array.isArray(stroke)) {
      this.stroke = [{ time: 0, strength: current }, ...stroke, { time: AHEAD, strength: base }];
    }
    // Join the saved curve at either end, leaving its six seconds intact.
    const curve = stroke ? this.stroke : [];
    const lead = curve.length && curve[0].strength !== current ? FADE : 0;
    const history = this.line.filter(p => p.time < start);
    const first = history.findLastIndex(p => p.time <= start - PAST);
    this.line = [
      ...history.slice(Math.max(first, 0)),
      ...(!curve.length || lead ? [{ time: start, strength: current }] : []),
      ...curve.map(p => ({ ...p, time: start + lead + p.time })),
    ];
    if (!curve.length || curve.at(-1)?.strength !== base) {
      this.line.push({ time: this.line[this.line.length - 1].time + FADE, strength: base });
    }
    const playing = this.playing = { stage, steady };
    const tick = () => {
      const now = performance.now();
      if (now >= this.line[this.line.length - 1].time) {
        stage.setScene(playing.steady);
        this.playing = null;
      } else {
        stage.setScene({ ...playing.steady, windStrength: sample(this.line, now) });
        this.frame = requestAnimationFrame(tick);
      }
    };
    this.frame = requestAnimationFrame(tick);
    this.changed?.();
  }
}
