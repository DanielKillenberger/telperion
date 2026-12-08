import { StrictMode, useCallback, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import { loadModule } from "../src/browser/module";
import { presetById } from "../src/browser/presets";
import { WebForestRenderer } from "../src/browser/render/telperion_render.js";
import { wire } from "../src/browser/wire";
import {
  bindGroveInput,
  CAMERA_PRESETS,
  cameraFromPose,
  eyeOfCamera,
  flyStep,
  type CameraPresetId,
  type GroveCamera,
} from "./grove-camera";
import {
  EMPTY_STATS,
  GroveHud,
  type BuildProgress,
  type ForestFrameStats,
  type HudMetrics,
  type TierMode,
} from "./grove-hud";
import "./grove.css";

interface GroveTreeSpec {
  readonly presetId: string;
  readonly label: string;
  readonly defaultSeed: number;
  readonly pos: readonly [number, number, number];
  readonly yawDeg: number;
}

const GROVE_LAYOUT: readonly GroveTreeSpec[] = [
  { presetId: "oregon-white-oak", label: "Oregon white oak", defaultSeed: 11, pos: [-9, 0, 10], yawDeg: 25 },
  { presetId: "silver-birch", label: "Silver birch", defaultSeed: 22, pos: [10, 0, 6], yawDeg: 110 },
  { presetId: "european-beech", label: "European beech", defaultSeed: 33, pos: [-20, 0, -18], yawDeg: 195 },
  { presetId: "norway-spruce", label: "Norway spruce", defaultSeed: 44, pos: [16, 0, -24], yawDeg: 65 },
  { presetId: "oregon-white-oak", label: "Oregon white oak", defaultSeed: 55, pos: [1, 0, -40], yawDeg: 290 },
  { presetId: "european-beech", label: "European beech", defaultSeed: 66, pos: [-26, 0, -68], yawDeg: 145 },
  { presetId: "norway-spruce", label: "Norway spruce", defaultSeed: 77, pos: [22, 0, -96], yawDeg: 315 },
  { presetId: "silver-birch", label: "Silver birch", defaultSeed: 88, pos: [-4, 0, -118], yawDeg: 40 },
];

const MAX_PIXEL_RATIO = 1.5;

function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => resolve()));
}

function randomUniqueSeeds(count: number): number[] {
  const picked = new Set<number>();
  while (picked.size < count) {
    picked.add(Math.floor(Math.random() * 900_000) + 100);
  }
  return Array.from(picked);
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
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rendererRef = useRef<WebForestRenderer | null>(null);
  const cameraRef = useRef<GroveCamera>(cameraFromPose(CAMERA_PRESETS.establishing.pose));
  const keysRef = useRef<Set<string>>(new Set());
  const windRef = useRef<number>(0.35);
  const sunRef = useRef<number>(132);
  const tierRef = useRef<TierMode>("auto");
  const windTimeRef = useRef<number>(0);
  const buildTokenRef = useRef<number>(0);

  const [error, setError] = useState<string | null>(null);
  const [progress, setProgress] = useState<BuildProgress | null>({
    current: 0,
    total: GROVE_LAYOUT.length,
    label: "Initializing WebGPU…",
  });
  const [totalLeaves, setTotalLeaves] = useState<number>(0);
  const [activeCamera, setActiveCamera] = useState<CameraPresetId | null>("establishing");
  const [tierMode, setTierMode] = useState<TierMode>("auto");
  const [windStrength, setWindStrength] = useState<number>(0.35);
  const [sunAzimuth, setSunAzimuth] = useState<number>(132);
  const [hud, setHud] = useState<HudMetrics>({ fps: 0, frameMs: 0, stats: EMPTY_STATS });

  const syncCamera = useCallback((cam: GroveCamera) => {
    cameraRef.current = cam;
    const renderer = rendererRef.current;
    if (!renderer) return;
    const eye = eyeOfCamera(cam);
    renderer.setCamera(eye[0], eye[1], eye[2], cam.target[0], cam.target[1], cam.target[2]);
  }, []);

  const populateGrove = useCallback(async (seeds: readonly number[]) => {
    const renderer = rendererRef.current;
    if (!renderer) return;
    const token = ++buildTokenRef.current;
    renderer.clear();
    setTotalLeaves(0);
    let leavesSum = 0;

    for (let i = 0; i < GROVE_LAYOUT.length; i++) {
      const spec = GROVE_LAYOUT[i];
      setProgress({ current: i + 1, total: GROVE_LAYOUT.length, label: spec.label });
      await nextFrame();
      if (buildTokenRef.current !== token || rendererRef.current !== renderer) return;

      const family = presetById(spec.presetId);
      family.skeleton.seed = seeds[i];
      try {
        const added = JSON.parse(
          renderer.addTree(
            wire(family),
            spec.pos[0],
            spec.pos[1],
            spec.pos[2],
            (spec.yawDeg * Math.PI) / 180,
          ),
        ) as { leaves: number };
        leavesSum += added.leaves;
        setTotalLeaves(leavesSum);
      } catch (e) {
        setError(e instanceof Error ? e.message : String(e));
        setProgress(null);
        return;
      }
    }

    if (buildTokenRef.current === token) setProgress(null);
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    if (!("gpu" in navigator) || !(navigator as Navigator & { gpu?: unknown }).gpu) {
      setProgress(null);
      setError(
        "WebGPU is not available in this browser. Open this page in a recent Chromium, Chrome, or Edge browser with WebGPU enabled.",
      );
      return;
    }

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

    const start = async () => {
      try {
        await loadModule();
        if (disposed) return;
        resizeCanvas();
        const created = (await WebForestRenderer.create(canvas)) as WebForestRenderer;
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
        void populateGrove(GROVE_LAYOUT.map((s) => s.defaultSeed));

        let lastMs = performance.now();
        let lastPresentedMs = lastMs;
        let emaDt = 16.7;
        let lastHudMs = lastMs;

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
            const stats = JSON.parse(renderer.draw()) as ForestFrameStats;
            if (!stats.skipped) {
              const presentedDtMs = Math.max(0.1, now - lastPresentedMs);
              lastPresentedMs = now;
              emaDt = emaDt * 0.88 + presentedDtMs * 0.12;
            }
            if (now - lastHudMs >= 150) {
              lastHudMs = now;
              setHud({ fps: emaDt > 0 ? 1000 / emaDt : 0, frameMs: emaDt, stats });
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
      buildTokenRef.current += 1;
      cancelAnimationFrame(rafId);
      observer?.disconnect();
      if (renderer) {
        if (rendererRef.current === renderer) rendererRef.current = null;
        renderer.dispose();
        renderer.free();
      }
    };
  }, [populateGrove, syncCamera]);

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

  const selectCamera = (id: CameraPresetId) => {
    setActiveCamera(id);
    syncCamera(cameraFromPose(CAMERA_PRESETS[id].pose));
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

  return (
    <div className="grove-root">
      <canvas ref={canvasRef} className="grove-canvas" />

      {!error && (
        <GroveHud
          hud={hud}
          totalLeaves={totalLeaves}
          progress={progress}
          activeCamera={activeCamera}
          tierMode={tierMode}
          windStrength={windStrength}
          sunAzimuth={sunAzimuth}
          onSelectCamera={selectCamera}
          onSelectTier={selectTier}
          onWindChange={updateWind}
          onSunChange={updateSun}
          onNewSeeds={() => void populateGrove(randomUniqueSeeds(GROVE_LAYOUT.length))}
        />
      )}

      {error && (
        <div className="grove-error-backdrop">
          <div className="grove-glass grove-error-card">
            <h1 className="grove-error-title">Unable to start WebGPU Grove</h1>
            <p className="grove-error-body">{error}</p>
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
