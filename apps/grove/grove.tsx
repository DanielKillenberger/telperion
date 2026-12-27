import { plainError, WebGpuCard, webGpuIssue } from "@telperion/render/webgpu";
import { StrictMode, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import { loadModule } from "@telperion/render/module";
import { presetById } from "telperion/presets";
import { WebForestRenderer } from "@telperion/render/bindings";
import { wire } from "telperion/internal/wire";
import {
  bindGroveInput,
  cameraFromPose,
  eyeOfCamera,
  flyStep,
  type GroveCamera,
  type Vec3,
} from "@telperion/render/camera";
import {
  EMPTY_STATS,
  type BuildProgress,
  type ForestFrameStats,
  type HudMetrics,
} from "@telperion/render/metrics";
import { LandscapeWorkerPool } from "../landscape/landscape-pool";
import { GroveForest, type GroveTree } from "./grove-forest";
import { cameraPresetsForScale, type CameraPresetId, type ForestScale } from "./grove-camera";
import { GroveHud, type TierMode } from "./grove-hud";
import "./grove.css";

interface GroveTreeSpec {
  readonly presetId: string;
  readonly label: string;
  readonly seed: number;
  readonly ageScale: number;
  readonly pos: Vec3;
  readonly yawDeg: number;
}

interface ForestLayout {
  readonly trees: readonly GroveTreeSpec[];
  readonly halfExtent: number;
  readonly heroFocus: Vec3;
}

const SPECIES_POOL: readonly { presetId: string; label: string }[] = [
  { presetId: "oregon-white-oak", label: "Oregon white oak" },
  { presetId: "silver-birch", label: "Silver birch" },
  { presetId: "european-beech", label: "European beech" },
  { presetId: "norway-spruce", label: "Norway spruce" },
];

const CLASSIC_GROVE: readonly Omit<GroveTreeSpec, "ageScale">[] = [
  { presetId: "oregon-white-oak", label: "Oregon white oak", seed: 11, pos: [-9, 0, 10], yawDeg: 25 },
  { presetId: "silver-birch", label: "Silver birch", seed: 22, pos: [10, 0, 6], yawDeg: 110 },
  { presetId: "european-beech", label: "European beech", seed: 33, pos: [-20, 0, -18], yawDeg: 195 },
  { presetId: "norway-spruce", label: "Norway spruce", seed: 44, pos: [16, 0, -24], yawDeg: 65 },
  { presetId: "oregon-white-oak", label: "Oregon white oak", seed: 55, pos: [1, 0, -40], yawDeg: 290 },
  { presetId: "european-beech", label: "European beech", seed: 66, pos: [-26, 0, -68], yawDeg: 145 },
  { presetId: "norway-spruce", label: "Norway spruce", seed: 77, pos: [22, 0, -96], yawDeg: 315 },
  { presetId: "silver-birch", label: "Silver birch", seed: 88, pos: [-4, 0, -118], yawDeg: 40 },
];

const MAX_PIXEL_RATIO = 1.5;
const GRID_SPACING_M = 15.5;

function mulberry32(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function buildForestLayout(scale: ForestScale, seedEpoch: number): ForestLayout {
  if (scale === 8) {
    const rng = mulberry32(seedEpoch === 0 ? 1 : seedEpoch * 7919 + 17);
    const trees: GroveTreeSpec[] = CLASSIC_GROVE.map((spec) => ({
      ...spec,
      seed: seedEpoch === 0 ? spec.seed : Math.floor(rng() * 900_000) + 100,
      ageScale: 1.0,
    }));
    return { trees, halfExtent: 60, heroFocus: trees[0].pos };
  }

  const side = Math.round(Math.sqrt(scale));
  const halfExtent = ((side - 1) * GRID_SPACING_M) * 0.5;
  const rng = mulberry32((scale * 2654435761 + seedEpoch * 1597334677 + 1337) >>> 0);
  const specs: GroveTreeSpec[] = [];
  const usedSeeds = new Set<number>();

  const nextSeed = (): number => {
    let candidate = Math.floor(rng() * 900_000) + 100;
    while (usedSeeds.has(candidate)) candidate = ((candidate + 1) % 900_000) + 100;
    usedSeeds.add(candidate);
    return candidate;
  };

  for (let row = 0; row < side; row++) {
    for (let col = 0; col < side; col++) {
      const idx = row * side + col;
      const gx = col * GRID_SPACING_M - halfExtent;
      const gz = halfExtent - row * GRID_SPACING_M;
      const jx = (rng() - 0.5) * 8.4;
      const jz = (rng() - 0.5) * 8.4;
      const species = SPECIES_POOL[(idx + Math.floor(rng() * SPECIES_POOL.length)) % SPECIES_POOL.length];
      specs.push({
        presetId: species.presetId,
        label: species.label,
        seed: nextSeed(),
        ageScale: 0.7 + rng() * 0.32,
        pos: [gx + jx, 0, gz + jz],
        yawDeg: rng() * 360,
      });
    }
  }

  // Pick the front-center tree as a full-grown foreground Oregon white oak for Hero Close-up.
  let heroIdx = 0;
  let bestScore = Infinity;
  for (let i = 0; i < specs.length; i++) {
    const [x, , z] = specs[i].pos;
    const score = Math.abs(x) * 1.4 + Math.abs(z - halfExtent);
    if (score < bestScore) {
      bestScore = score;
      heroIdx = i;
    }
  }
  const hero = specs[heroIdx];
  const heroOak: GroveTreeSpec = {
    ...hero,
    presetId: "oregon-white-oak",
    label: "Oregon white oak",
    ageScale: 1.0,
  };
  specs[heroIdx] = heroOak;

  // Order front-to-back so the establishing view fills in from foreground to horizon.
  specs.sort((a, b) => b.pos[2] - a.pos[2] || Math.abs(a.pos[0]) - Math.abs(b.pos[0]));
  return { trees: specs, halfExtent, heroFocus: heroOak.pos };
}

/** The rows a tree of the layout grows from, and where it stands. */
function groveTree(spec: GroveTreeSpec): GroveTree {
  const family = presetById(spec.presetId);
  family.skeleton.seed = spec.seed;
  if (spec.ageScale !== 1.0) family.age = Math.max(10, Math.round(family.age * spec.ageScale));
  const [x, y, z] = spec.pos;
  return {
    family: wire(family), age: family.age, label: spec.label,
    placement: [x, y, z, (spec.yawDeg * Math.PI) / 180],
  };
}

function sceneJson(sunAzimuth: number, windStrength: number): string {
  return JSON.stringify({
    sunAzimuth,
    sunElevation: 32,
    windStrength,
    windDirection: 35,
    windGust: 0.7,
  });
}

function GroveViewer() {
  const initialLayout = useMemo(() => buildForestLayout(8, 0), []);
  const initialPresets = useMemo(
    () => cameraPresetsForScale(8, initialLayout.halfExtent, initialLayout.heroFocus),
    [initialLayout],
  );

  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rendererRef = useRef<WebForestRenderer | null>(null);
  const cameraRef = useRef<GroveCamera>(cameraFromPose(initialPresets.establishing.pose));
  const keysRef = useRef<Set<string>>(new Set());
  const windRef = useRef<number>(0.35);
  const sunRef = useRef<number>(132);
  const tierRef = useRef<TierMode>("auto");
  const windTimeRef = useRef<number>(0);
  const poolRef = useRef<LandscapeWorkerPool | null>(null);
  const forestRef = useRef<GroveForest | null>(null);
  const seedEpochRef = useRef<number>(0);

  const [error, setError] = useState<string | null>(null);
  const [forestScale, setForestScale] = useState<ForestScale>(8);
  const [cameraPresets, setCameraPresets] = useState(initialPresets);
  const [progress, setProgress] = useState<BuildProgress | null>({
    current: 0,
    total: 8,
    label: "Initializing WebGPU…",
  });
  const [totalLeaves, setTotalLeaves] = useState<number>(0);
  const [activeCamera, setActiveCamera] = useState<CameraPresetId | null>("establishing");
  const [tierMode, setTierMode] = useState<TierMode>("auto");
  const [windStrength, setWindStrength] = useState<number>(0.35);
  const [sunAzimuth, setSunAzimuth] = useState<number>(132);
  const [hud, setHud] = useState<HudMetrics>({
    fps: 0,
    frameMs: 0,
    gpuMb: 0,
    stats: EMPTY_STATS,
  });

  const syncCamera = useCallback((cam: GroveCamera) => {
    cameraRef.current = cam;
    const renderer = rendererRef.current;
    if (!renderer) return;
    const eye = eyeOfCamera(cam);
    renderer.setCamera(eye[0], eye[1], eye[2], cam.target[0], cam.target[1], cam.target[2]);
  }, []);

  /** Grows a forest in the workers and shows each tree as it arrives, in
   * `creating` where the renderer is still starting. */
  const populateForest = useCallback(
    async (scale: ForestScale, seedEpoch: number, resetCamera: boolean, creating?: Promise<WebForestRenderer>) => {
      const renderer = creating ?? rendererRef.current;
      const pool = poolRef.current;
      if (!renderer || !pool) return;
      forestRef.current?.stop();
      const layout = buildForestLayout(scale, seedEpoch);
      const presets = cameraPresetsForScale(scale, layout.halfExtent, layout.heroFocus);
      setCameraPresets(presets);
      if (resetCamera) {
        setActiveCamera("establishing");
        syncCamera(cameraFromPose(presets.establishing.pose));
      }

      rendererRef.current?.clear();
      setTotalLeaves(0);
      const total = layout.trees.length;
      if (!creating) setProgress({ current: 0, total, label: `Growing ${total} trees…` });
      const forest = new GroveForest(pool, layout.trees.map(groveTree));
      forestRef.current = forest;
      let current = 0;
      let bears = 0;
      try {
        await forest.plant(Promise.resolve(renderer), ({ label }, leaves) => {
          current += 1;
          setTotalLeaves(bears += leaves);
          setProgress({ current, total, label });
        });
        if (forestRef.current === forest) setProgress(null);
      } catch (e) {
        if (forestRef.current !== forest) return;
        setError(e instanceof Error ? e.message : String(e));
        setProgress(null);
      }
    },
    [syncCamera],
  );

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    let disposed = false;
    let rafId = 0;
    let observer: ResizeObserver | null = null;
    let renderer: WebForestRenderer | null = null;

    const resizeCanvas = () => {
      const ratio = Math.min(window.devicePixelRatio || 1, MAX_PIXEL_RATIO);
      const w = Math.max(1, Math.round((canvas.clientWidth || 1) * ratio));
      const h = Math.max(1, Math.round((canvas.clientHeight || 1) * ratio));
      if (canvas.width !== w) canvas.width = w;
      if (canvas.height !== h) canvas.height = h;
      renderer?.resize(w, h);
    };

    const pool = new LandscapeWorkerPool();
    poolRef.current = pool;

    const start = async () => {
      const creating = loadModule().then(() => {
        if (disposed) throw Error("The page is closed.");
        resizeCanvas();
        return WebForestRenderer.create(canvas) as Promise<WebForestRenderer>;
      });
      void populateForest(8, 0, true, creating);
      try {
        const created = await creating;
        if (disposed) {
          created.dispose();
          created.free();
          return;
        }
        renderer = created;
        rendererRef.current = created;
        created.setScene(sceneJson(sunRef.current, windRef.current));
        created.setTierMode(tierRef.current);
        syncCamera(cameraRef.current);

        observer = new ResizeObserver(resizeCanvas);
        observer.observe(canvas);

        let lastMs = performance.now();
        let lastPresentedMs = lastMs;
        let emaDt = 16.7;
        let lastHudMs = lastMs;

        const fail = (reason: unknown) => setError(reason instanceof Error ? reason.message : String(reason));

        const tick = (now: number) => {
          if (disposed || !renderer) return;
          const rawDtMs = Math.max(0.1, now - lastMs);
          lastMs = now;
          const dtSec = Math.min(rawDtMs * 0.001, 0.1);

          if (keysRef.current.size > 0) {
            const moved = flyStep(cameraRef.current, keysRef.current, dtSec);
            if (moved !== cameraRef.current) {
              setActiveCamera(null);
              syncCamera(moved);
            }
          }
          if (windRef.current > 0) {
            windTimeRef.current += dtSec;
            renderer.setWindTime(windTimeRef.current);
          }

          try {
            forestRef.current?.refine(renderer, fail);
            const stats = JSON.parse(renderer.draw()) as ForestFrameStats;
            if (!stats.skipped) {
              const presentedDtMs = Math.max(0.1, now - lastPresentedMs);
              lastPresentedMs = now;
              emaDt = emaDt * 0.88 + presentedDtMs * 0.12;
            }
            if (now - lastHudMs >= 150) {
              lastHudMs = now;
              const gpuMb = renderer.gpuBytes() / (1024 * 1024);
              setHud({ fps: emaDt > 0 ? 1000 / emaDt : 0, frameMs: emaDt, gpuMb, stats });
            }
          } catch (e) {
            setError(e instanceof Error ? e.message : String(e));
            return;
          }
          rafId = requestAnimationFrame(tick);
        };
        rafId = requestAnimationFrame(tick);
      } catch (e) {
        if (!disposed) {
          setProgress(null);
          setError(e instanceof Error ? e.message : String(e));
        }
      }
    };

    void start();
    return () => {
      disposed = true;
      forestRef.current?.stop();
      forestRef.current = null;
      pool.dispose();
      if (poolRef.current === pool) poolRef.current = null;
      cancelAnimationFrame(rafId);
      observer?.disconnect();
      if (renderer) {
        if (rendererRef.current === renderer) rendererRef.current = null;
        renderer.dispose();
        renderer.free();
      }
    };
  }, [populateForest, syncCamera]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    return bindGroveInput(
      canvas,
      () => cameraRef.current,
      (next) => {
        setActiveCamera(null);
        syncCamera(next);
      },
      keysRef.current,
    );
  }, [syncCamera]);

  const selectScale = (scale: ForestScale) => {
    setForestScale(scale);
    void populateForest(scale, seedEpochRef.current, true);
  };

  const selectCamera = (id: CameraPresetId) => {
    setActiveCamera(id);
    syncCamera(cameraFromPose(cameraPresets[id].pose));
  };

  const selectTier = (mode: TierMode) => {
    setTierMode(mode);
    tierRef.current = mode;
    rendererRef.current?.setTierMode(mode);
  };

  const updateWind = (value: number) => {
    setWindStrength(value);
    windRef.current = value;
    rendererRef.current?.setScene(sceneJson(sunRef.current, value));
    if (value === 0) {
      windTimeRef.current = 0;
      rendererRef.current?.setWindTime(0);
    }
  };

  const updateSun = (value: number) => {
    setSunAzimuth(value);
    sunRef.current = value;
    rendererRef.current?.setScene(sceneJson(value, windRef.current));
  };

  const reseedForest = () => {
    seedEpochRef.current += 1;
    void populateForest(forestScale, seedEpochRef.current, false);
  };

  const issue = webGpuIssue(error);
  if (issue) return <WebGpuCard issue={issue}/>;

  return (
    <div className="grove-root">
      <canvas ref={canvasRef} className="grove-canvas" />

      {!error && (
        <GroveHud
          hud={hud}
          totalLeaves={totalLeaves}
          progress={progress}
          forestScale={forestScale}
          cameraPresets={cameraPresets}
          activeCamera={activeCamera}
          tierMode={tierMode}
          windStrength={windStrength}
          sunAzimuth={sunAzimuth}
          onSelectScale={selectScale}
          onSelectCamera={selectCamera}
          onSelectTier={selectTier}
          onWindChange={updateWind}
          onSunChange={updateSun}
          onNewSeeds={reseedForest}
        />
      )}

      {error && (
        <div className="grove-error-backdrop">
          <div className="grove-glass grove-error-card">
            <h1 className="grove-error-title">Unable to start WebGPU Grove</h1>
            <p className="grove-error-body">{plainError(error)}</p>
          </div>
        </div>
      )}
    </div>
  );
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <GroveViewer />
  </StrictMode>,
);
