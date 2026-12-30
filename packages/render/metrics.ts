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
  woodReady?: boolean;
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
