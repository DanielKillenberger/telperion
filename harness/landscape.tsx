import { StrictMode, useCallback, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import { presetById } from "../src/browser/presets";
import { wire } from "../src/browser/wire";
import { loadModule } from "../src/browser/module";
import { WebForestRenderer } from "../src/browser/render/telperion_render.js";
import {
  bindGroveInput,
  cameraFromPose,
  eyeOfCamera,
  flyStep,
  type GroveCamera,
} from "./grove-camera";
import {
  EMPTY_STATS,
  type ForestFrameStats,
  type HudMetrics,
} from "./grove-hud";
import {
  LandscapeHud,
  type LandscapeDensity,
  type LandscapeMood,
  type LandscapeProgress,
} from "./landscape-hud";
import { LandscapeWorkerPool, type Placement, type WaveMesh } from "./landscape-pool";
import {
  MOVE_KEYS,
  STAND_PRESET,
  type LandscapeTreeSpec,
  applyPose,
  clampAboveTerrain,
  loadValleyForest,
  sampleSplinePose,
  stepBlendPose,
  type ResumeBlend,
} from "./landscape-tour";
import "./landscape.css";

const DEFAULT_DENSITY: LandscapeDensity = 256;
const DEFAULT_MOOD: LandscapeMood = "golden";
const DEFAULT_DURATION_S = 26.0;
const MAX_PIXEL_RATIO = 1.25;
const MAX_CANVAS_PIXELS = 1920 * 1080;

function parseInitialParams(): { density: LandscapeDensity; bench: boolean } {
  const params = new URLSearchParams(window.location.search);
  const rawDensity = Number(params.get("density"));
  const density: LandscapeDensity =
    rawDensity === 64 || rawDensity === 256 || rawDensity === 512 || rawDensity === 1024
      ? rawDensity
      : DEFAULT_DENSITY;
  const bench = params.get("bench") === "1";
  return { density, bench };
}

/** Each worker advances its own sessions. Only the packer touches the
 * renderer, always in spec order, so completion order never changes ids. */
async function growValley(
  rendererReady: Promise<WebForestRenderer>,
  pool: LandscapeWorkerPool,
  count: LandscapeDensity,
  isCurrent: () => boolean,
  onProgress: (progress: LandscapeProgress | null) => void,
  specIds: Map<number, number>,
  initialLoad: boolean,
): Promise<boolean> {
  onProgress({ current: 0, total: count, label: "Planting the valley…" });
  specIds.clear();
  pool.clear();

  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(count)) as LandscapeTreeSpec[];
  const neighbors = JSON.parse(WebForestRenderer.landscapeNeighborsJson(count, 25, 8)) as number[][];
  const placements = specs.map<Placement>(({ x, y, z, yaw }) => [x, y, z, yaw]);
  const families = specs.map((spec) => {
    const family = presetById(STAND_PRESET[spec.stand].presetId);
    family.skeleton.seed = spec.seed;
    family.age = spec.age;
    return wire(family);
  });
  const lastYear = Math.max(...specs.map((tree) => tree.age));
  const years = [...[8, 13, 20, 30, 46].filter((year) => year < lastYear), lastYear];
  const locked = new Map<number, WaveMesh>();
  let crowns: WaveMesh["crown"][] = [];
  for (const [wave, year] of years.entries()) {
    const ready: (WaveMesh | undefined)[] = [];
    const nextCrowns: WaveMesh["crown"][] = [];
    // Queue a few jobs per owner so a frame on the main thread cannot
    // leave the workers idle, while bounding work left over after a reset.
    const lanes = pool.size * 4;
    const grow = async (lane: number) => {
      for (let id = lane; id < specs.length && isCurrent(); id += lanes) {
        // Only read the previous complete wave, including early-maturing trees.
        // The mature wood cutoff would strip the saplings' thin stems.
        const sapling = wave === 0 && year < specs[id].age;
        const mesh = locked.get(id) ?? await pool.advanceTreeCoarse(
          id, families[id], year, sapling ? 1 : 0.3, sapling ? 0 : 0.014,
          wave === 0 || !neighbors[id].length ? undefined : [
            placements[id], neighbors[id].map((j) => [placements[j], crowns[j]]),
          ],
        );
        ready[id] = mesh;
        if (year >= specs[id].age && year < lastYear) locked.set(id, mesh);
      }
    };
    const pack = async () => {
      const renderer = await rendererReady;
      if (!isCurrent()) return;
      if (wave === 0) {
        renderer.clear();
        renderer.loadLandscapeTerrain(count);
        renderer.clearUndergrowth();
        renderer.setCinemaGrade(true);
      }
      let id = 0;
      // A cold start can pack the waiting saplings before the very first
      // draw. Once the camera is live, share every frame with it.
      while (id < specs.length) {
        const beforeFirstDraw = initialLoad && wave === 0 && id === 0 && !!ready[0];
        if (!beforeFirstDraw) await new Promise(requestAnimationFrame);
        if (!isCurrent()) return;
        const deadline = beforeFirstDraw ? Infinity : performance.now() + 5;
        while (ready[id] && performance.now() < deadline) {
          const mesh = ready[id]!;
          const { x, y, z, yaw } = specs[id];
          renderer.stageGrowthTree(mesh.bytes, families[id], x, y, z, yaw);
          nextCrowns[id] = mesh.crown;
          ready[id++] = undefined;
        }
      }
      return renderer;
    };
    // Scatter grass and stones while the first cohort is already on screen.
    const jobs = Array.from({ length: lanes }, (_, i) => grow(i));
    if (wave === 1) {
      jobs.push(Promise.all([rendererReady, pool.growFloor(count)]).then(([renderer, bytes]) => {
        if (isCurrent()) renderer.setLandscapeFloorBytes(bytes);
      }));
    }
    const [renderer] = await Promise.all([pack(), ...jobs]);
    if (!renderer || !isCurrent()) return false;
    renderer.commitGrowthWave(specs.length);
    crowns = nextCrowns;
    performance.clearMarks(`valley-year-${year}`);
    performance.mark(`valley-year-${year}`);
    onProgress({
      current: wave + 1,
      total: years.length,
      wave: true,
      label: `Growing competing forest · Year ${year} / ${lastYear}`,
    });
  }
  crowns.forEach((_, id) => specIds.set(id, id));
  return true;
}

interface BenchFrameSample {
  readonly t: number;
  readonly rafDtMs: number;
  readonly presentedDtMs: number;
  readonly jsTotalMs: number;
  readonly windMs: number;
  readonly decodeMs: number;
  readonly wantedMs: number;
  readonly drawCpuMs: number;
  readonly hudMs: number;
  readonly skipped: boolean;
  readonly uploaded: boolean;
  readonly hadPending: boolean;
  readonly heroTrees: number;
  readonly midTrees: number;
  readonly farTrees: number;
  readonly culledTrees: number;
  readonly draws: number;
  readonly triangles: number;
  readonly foliageInstances: number;
  readonly gpuMb: number;
  readonly shadowCached: boolean;
  readonly inFlightWorkers: number;
  readonly readyQueue: number;
}

function LandscapeViewer() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rendererRef = useRef<WebForestRenderer | null>(null);
  const readyRef = useRef<boolean>(false);
  const rafIdRef = useRef<number>(0);
  const observerRef = useRef<ResizeObserver | null>(null);
  const cameraRef = useRef<GroveCamera>(
    cameraFromPose({ position: [-132, 93, 218], target: [28, 56, -80] }),
  );
  const keysRef = useRef<Set<string>>(new Set());
  const sceneRowRef = useRef<Record<string, number>>({});
  const windRef = useRef<number>(0.44);
  const windTimeRef = useRef<number>(0);
  const buildTokenRef = useRef<number>(0);
  const loadingRef = useRef<boolean>(true);
  const tourPlayingRef = useRef<boolean>(true);
  const tourTimeRef = useRef<number>(0);
  const durationRef = useRef<number>(DEFAULT_DURATION_S);
  const resumeBlendRef = useRef<ResumeBlend | null>(null);
  const specIdsRef = useRef<Map<number, number>>(new Map());
  const inFlightRef = useRef<Set<number>>(new Set());
  const readyMeshesRef = useRef<Array<{ treeId: number; bytes: Uint8Array }>>([]);
  const failedHeroesRef = useRef<Set<number>>(new Set());
  const poolRef = useRef<LandscapeWorkerPool | null>(null);

  const initialRef = useRef<{ density: LandscapeDensity; bench: boolean } | null>(null);
  if (initialRef.current === null) {
    initialRef.current = parseInitialParams();
  }
  const initialDensity = initialRef.current.density;
  const benchEnabled = initialRef.current.bench;

  const [error, setError] = useState<string | null>(null);
  const [density, setDensity] = useState<LandscapeDensity>(initialDensity);
  const [mood, setMood] = useState<LandscapeMood>(DEFAULT_MOOD);
  const [windStrength, setWindStrength] = useState<number>(0.44);
  const [tourPlaying, setTourPlaying] = useState<boolean>(true);
  const [tourTime, setTourTime] = useState<number>(0);
  const [duration, setDuration] = useState<number>(DEFAULT_DURATION_S);
  const [hudHidden, setHudHidden] = useState<boolean>(false);
  const [progress, setProgress] = useState<LandscapeProgress | null>({
    current: 0,
    total: initialDensity,
    label: "Initializing WebGPU valley…",
  });
  const [hud, setHud] = useState<HudMetrics>({
    fps: 0,
    frameMs: 0,
    gpuMb: 0,
    stats: EMPTY_STATS,
  });

  const teardown = useCallback(() => {
    readyRef.current = false;
    loadingRef.current = false;
    buildTokenRef.current += 1;
    if (rafIdRef.current !== 0) {
      cancelAnimationFrame(rafIdRef.current);
      rafIdRef.current = 0;
    }
    if (observerRef.current) {
      observerRef.current.disconnect();
      observerRef.current = null;
    }
    inFlightRef.current.clear();
    readyMeshesRef.current.length = 0;
    failedHeroesRef.current.clear();
    specIdsRef.current.clear();
    if (poolRef.current) {
      poolRef.current.dispose();
      poolRef.current = null;
    }
    const active = rendererRef.current;
    if (active) {
      rendererRef.current = null;
      try {
        active.dispose();
      } catch {
        // Best-effort cleanup on fatal error or unmount.
      }
      try {
        active.free();
      } catch {
        // Best-effort cleanup on fatal error or unmount.
      }
    }
  }, []);

  const failFatal = useCallback(
    (message: string) => {
      teardown();
      setProgress(null);
      setError(message);
    },
    [teardown],
  );

  const syncCamera = useCallback((cam: GroveCamera, liftTarget = false) => {
    if (!readyRef.current || !rendererRef.current) return;
    const safe = clampAboveTerrain(cam, liftTarget);
    cameraRef.current = safe;
    applyPose(rendererRef.current, { position: eyeOfCamera(safe), target: safe.target });
  }, []);

  const applyMood = useCallback((nextMood: LandscapeMood) => {
    const renderer = rendererRef.current;
    if (!readyRef.current || !renderer) return;
    const row = JSON.parse(WebForestRenderer.landscapeMoodJson(nextMood)) as Record<string, number>;
    sceneRowRef.current = row;
    const nextWind = typeof row.windStrength === "number" ? row.windStrength : 0.44;
    windRef.current = nextWind;
    setMood(nextMood);
    setWindStrength(nextWind);
    renderer.setScene(JSON.stringify(row));
  }, []);

  const populateValley = useCallback(
    async (count: LandscapeDensity, creating?: Promise<WebForestRenderer>) => {
      const renderer = creating ?? rendererRef.current;
      const pool = poolRef.current;
      if (!renderer || !pool) return;
      const token = ++buildTokenRef.current;
      loadingRef.current = true;
      inFlightRef.current.clear();
      readyMeshesRef.current.length = 0;
      failedHeroesRef.current.clear();
      const isCurrent = () => buildTokenRef.current === token && poolRef.current === pool;
      const report = (p: LandscapeProgress | null) => {
        if (isCurrent()) setProgress(p);
      };
      try {
        const args = [pool, count, isCurrent, report, specIdsRef.current] as const;
        const done = benchEnabled
          ? await loadValleyForest(await renderer, ...args)
          : await growValley(Promise.resolve(renderer), ...args, creating !== undefined);
        if (done && isCurrent()) loadingRef.current = false;
      } catch (e) {
        if (isCurrent()) {
          failFatal(e instanceof Error ? e.message : String(e));
        }
      }
    },
    [benchEnabled, failFatal],
  );

  const pauseForFreeFly = useCallback(() => {
    if (tourPlayingRef.current) {
      tourPlayingRef.current = false;
      resumeBlendRef.current = null;
      setTourPlaying(false);
    }
  }, []);

  const toggleTour = useCallback(() => {
    if (!readyRef.current || !rendererRef.current) return;
    const next = !tourPlayingRef.current;
    tourPlayingRef.current = next;
    setTourPlaying(next);
    if (!next) {
      resumeBlendRef.current = null;
      return;
    }
    const eye = eyeOfCamera(cameraRef.current);
    const target = cameraRef.current.target;
    const spline = sampleSplinePose(tourTimeRef.current);
    const dist = Math.hypot(
      eye[0] - spline.position[0],
      eye[1] - spline.position[1],
      eye[2] - spline.position[2],
    );
    resumeBlendRef.current = dist > 0.25 ? { from: { position: eye, target }, elapsed: 0 } : null;
  }, []);

  const seekTour = useCallback((timeS: number) => {
    if (!readyRef.current || !rendererRef.current) return;
    const clamped = Math.min(durationRef.current, Math.max(0, timeS));
    tourTimeRef.current = clamped;
    resumeBlendRef.current = null;
    setTourTime(clamped);
    const pose = sampleSplinePose(clamped);
    cameraRef.current = cameraFromPose(pose);
    applyPose(rendererRef.current, pose);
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

    const resizeCanvas = () => {
      const ratio = Math.min(window.devicePixelRatio || 1, MAX_PIXEL_RATIO);
      let w = Math.max(1, Math.round((canvas.clientWidth || 1) * ratio));
      let h = Math.max(1, Math.round((canvas.clientHeight || 1) * ratio));
      const pixels = w * h;
      if (pixels > MAX_CANVAS_PIXELS) {
        const scale = Math.sqrt(MAX_CANVAS_PIXELS / pixels);
        w = Math.max(1, Math.round(w * scale));
        h = Math.max(1, Math.round(h * scale));
      }
      if (canvas.width !== w) canvas.width = w;
      if (canvas.height !== h) canvas.height = h;
      if (readyRef.current && rendererRef.current) {
        rendererRef.current.resize(w, h);
      }
    };

    const start = async () => {
      try {
        await loadModule();
        if (disposed) return;
        const len = WebForestRenderer.landscapeDuration();
        durationRef.current = len;
        setDuration(len);

        poolRef.current = new LandscapeWorkerPool();
        resizeCanvas();
        const creating = WebForestRenderer.create(canvas) as Promise<WebForestRenderer>;
        // Grow saplings while WebGPU compiles the scene pipelines.
        if (!benchEnabled) void populateValley(initialDensity, creating);
        const created = await creating;
        if (disposed || !poolRef.current) {
          created.dispose();
          created.free();
          return;
        }
        rendererRef.current = created;
        readyRef.current = true;
        created.setTierPolicy(16, 380, 150, 0.3, 0.08);
        created.enableSmoothTransitions();
        applyMood(DEFAULT_MOOD);

        const initialPose = sampleSplinePose(0);
        cameraRef.current = cameraFromPose(initialPose);
        applyPose(created, initialPose);

        const observer = new ResizeObserver(resizeCanvas);
        observerRef.current = observer;
        observer.observe(canvas);
        const loadStartMs = performance.now();
        let loadDurationMs = 0;
        let loadRecorded = false;
        const benchFrames: BenchFrameSample[] = [];
        if (benchEnabled) void populateValley(initialDensity);

        let lastMs = performance.now();
        let lastPresentedMs = lastMs;
        let emaDt = 16.7;
        let lastHudMs = lastMs;
        let lastGpuMb = 0;
        let prevEye = eyeOfCamera(cameraRef.current);
        let smoothVel: [number, number, number] = [0, 0, 0];
        let totalFrames = 0;
        let skippedFrames = 0;
        let heroUploads = 0;
        let lastUploadMs = 0;
        const recentRafMs: number[] = [];

        const tick = (now: number) => {
          const active = rendererRef.current;
          const pool = poolRef.current;
          if (disposed || !readyRef.current || !active || !pool) return;
          const tickStartMs = performance.now();
          const rafDtMs = Math.max(0.1, now - lastMs);
          const dtSec = Math.min(rafDtMs * 0.001, 0.1);
          lastMs = now;
          if (!loadingRef.current && !loadRecorded) {
            loadRecorded = true;
            loadDurationMs = now - loadStartMs;
            lastPresentedMs = now;
          }

          try {
            if (MOVE_KEYS.some((k) => keysRef.current.has(k))) {
              pauseForFreeFly();
              const moved = flyStep(cameraRef.current, keysRef.current, dtSec);
              if (moved !== cameraRef.current) syncCamera(moved, true);
            } else if (tourPlayingRef.current && (!benchEnabled || !loadingRef.current)) {
              tourTimeRef.current = (tourTimeRef.current + dtSec) % durationRef.current;
              const targetPose = sampleSplinePose(tourTimeRef.current);
              let activePose = targetPose;
              if (resumeBlendRef.current) {
                const stepped = stepBlendPose(resumeBlendRef.current, targetPose, dtSec);
                activePose = stepped.pose;
                if (stepped.done) resumeBlendRef.current = null;
              }
              cameraRef.current = cameraFromPose(activePose);
              applyPose(active, activePose);
            }

            const curEye = eyeOfCamera(cameraRef.current);
            const invDt = 1 / Math.max(dtSec, 1e-3);
            smoothVel = [
              smoothVel[0] * 0.7 + (curEye[0] - prevEye[0]) * invDt * 0.3,
              smoothVel[1] * 0.7 + (curEye[1] - prevEye[1]) * invDt * 0.3,
              smoothVel[2] * 0.7 + (curEye[2] - prevEye[2]) * invDt * 0.3,
            ];
            prevEye = curEye;

            const tWind0 = performance.now();
            if (windRef.current > 0) {
              windTimeRef.current += dtSec;
              active.setWindTime(windTimeRef.current);
            }
            const windMs = performance.now() - tWind0;

            // Drain at most ONE refined mesh decode with a 120 ms cooldown
            // between uploads so back-to-back WASM decodes never stack into a
            // multi-frame main-thread hiccup.
            let decodeMs = 0;
            let uploadedThisFrame = false;
            if (
              !loadingRef.current &&
              readyMeshesRef.current.length > 0 &&
              !active.hasPendingHeroes() &&
              now - lastUploadMs >= 120
            ) {
              const nextMesh = readyMeshesRef.current.shift();
              if (nextMesh) {
                const tDec0 = performance.now();
                active.submitHeroMeshBytes(nextMesh.treeId, nextMesh.bytes);
                decodeMs = performance.now() - tDec0;
                heroUploads += 1;
                lastUploadMs = now;
                uploadedThisFrame = true;
              }
            }

            const tWanted0 = performance.now();
            const maxInFlight = Math.max(2, pool.size);
            if (
              !loadingRef.current &&
              inFlightRef.current.size < maxInFlight &&
              readyMeshesRef.current.length < maxInFlight
            ) {
              const currentWanted = Array.from(active.wantedHeroes());
              // Look 0.8 s ahead along the tour spline or free-fly velocity so
              // workers finish refining trees before they enter the visible ramp.
              let aheadWanted: number[] = [];
              if (tourPlayingRef.current) {
                const aheadPose = sampleSplinePose(
                  (tourTimeRef.current + 0.8) % durationRef.current,
                );
                aheadWanted = Array.from(
                  active.wantedHeroesAt(
                    aheadPose.position[0],
                    aheadPose.position[1],
                    aheadPose.position[2],
                    aheadPose.target[0],
                    aheadPose.target[1],
                    aheadPose.target[2],
                  ),
                );
              } else {
                const speed = Math.hypot(smoothVel[0], smoothVel[1], smoothVel[2]);
                if (speed > 0.5) {
                  const lead = Math.min(25, speed * 0.8) / speed;
                  const dx = smoothVel[0] * lead;
                  const dy = smoothVel[1] * lead;
                  const dz = smoothVel[2] * lead;
                  const tgt = cameraRef.current.target;
                  aheadWanted = Array.from(
                    active.wantedHeroesAt(
                      curEye[0] + dx,
                      curEye[1] + dy,
                      curEye[2] + dz,
                      tgt[0] + dx,
                      tgt[1] + dy,
                      tgt[2] + dz,
                    ),
                  );
                }
              }
              const wanted: number[] = [];
              const seen = new Set<number>();
              for (const id of currentWanted) {
                if (!seen.has(id)) {
                  seen.add(id);
                  wanted.push(id);
                }
              }
              for (const id of aheadWanted) {
                if (!seen.has(id)) {
                  seen.add(id);
                  wanted.push(id);
                }
              }
              const token = buildTokenRef.current;
              for (const treeId of wanted) {
                if (inFlightRef.current.size >= maxInFlight) break;
                if (
                  inFlightRef.current.has(treeId) ||
                  failedHeroesRef.current.has(treeId) ||
                  readyMeshesRef.current.some((m) => m.treeId === treeId)
                ) {
                  continue;
                }
                const specId = specIdsRef.current.get(treeId);
                if (specId === undefined) continue;
                inFlightRef.current.add(treeId);
                void pool
                  .refineHero(specId)
                  .then((bytes) => {
                    if (
                      readyRef.current &&
                      buildTokenRef.current === token &&
                      rendererRef.current === active
                    ) {
                      readyMeshesRef.current.push({ treeId, bytes });
                    }
                  })
                  .catch((err: unknown) => {
                    if (
                      !readyRef.current ||
                      buildTokenRef.current !== token ||
                      rendererRef.current !== active
                    ) {
                      return;
                    }
                    failedHeroesRef.current.add(treeId);
                    const msg = err instanceof Error ? err.message : String(err);
                    failFatal(`Hero refinement failed for tree ${treeId}: ${msg}`);
                  })
                  .finally(() => {
                    if (buildTokenRef.current === token) {
                      inFlightRef.current.delete(treeId);
                    }
                  });
              }
            }
            const wantedMs = performance.now() - tWanted0;

            const hadPending = !loadingRef.current && active.hasPendingHeroes();
            const tDraw0 = performance.now();
            const stats = JSON.parse(active.draw()) as ForestFrameStats;
            const drawCpuMs = performance.now() - tDraw0;
            totalFrames += 1;
            let presentedDtMs = 0;
            if (stats.skipped) {
              skippedFrames += 1;
            } else {
              presentedDtMs = Math.max(0.1, now - lastPresentedMs);
              lastPresentedMs = now;
              emaDt = emaDt * 0.88 + presentedDtMs * 0.12;
              recentRafMs.push(presentedDtMs);
              if (recentRafMs.length > 180) recentRafMs.shift();
            }
            let hudMs = 0;
            if (now - lastHudMs >= 100) {
              const tHud0 = performance.now();
              lastHudMs = now;
              lastGpuMb = active.gpuBytes() / (1024 * 1024);
              setHud({ fps: emaDt > 0 ? 1000 / emaDt : 0, frameMs: emaDt, gpuMb: lastGpuMb, stats });
              if (tourPlayingRef.current) setTourTime(tourTimeRef.current);
              hudMs = performance.now() - tHud0;
            }
            const jsTotalMs = performance.now() - tickStartMs;
            if (benchEnabled && !loadingRef.current) {
              benchFrames.push({
                t: tourTimeRef.current,
                rafDtMs,
                presentedDtMs,
                jsTotalMs,
                windMs,
                decodeMs,
                wantedMs,
                drawCpuMs,
                hudMs,
                skipped: Boolean(stats.skipped),
                uploaded: uploadedThisFrame,
                hadPending,
                heroTrees: stats.hero,
                midTrees: stats.mid,
                farTrees: stats.far,
                culledTrees: stats.culled,
                draws: stats.drawCalls,
                triangles: stats.triangles,
                foliageInstances: stats.foliageInstances,
                gpuMb: lastGpuMb,
                shadowCached: Boolean(stats.shadowCached),
                inFlightWorkers: inFlightRef.current.size,
                readyQueue: readyMeshesRef.current.length,
              });
              (window as unknown as { __landscapeBench?: Record<string, unknown> }).__landscapeBench = {
                density: initialDensity,
                width: canvas.width,
                height: canvas.height,
                loadMs: loadDurationMs,
                durationS: durationRef.current,
                frames: benchFrames,
              };
            }
            (window as unknown as { __landscapeMetrics?: Record<string, unknown> }).__landscapeMetrics =
              {
                ready: readyRef.current,
                loading: loadingRef.current,
                tourPlaying: tourPlayingRef.current,
                tourTime: tourTimeRef.current,
                inFlight: inFlightRef.current.size,
                heroUploads,
                totalFrames,
                skippedFrames,
                emaMs: emaDt,
                recentRafMs: recentRafMs.slice(),
                stats,
              };
          } catch (e) {
            failFatal(e instanceof Error ? e.message : String(e));
            return;
          }
          rafIdRef.current = requestAnimationFrame(tick);
        };
        rafIdRef.current = requestAnimationFrame(tick);
      } catch (e) {
        if (!disposed) {
          failFatal(e instanceof Error ? e.message : String(e));
        }
      }
    };

    void start();
    return () => {
      disposed = true;
      teardown();
    };
  }, [applyMood, failFatal, pauseForFreeFly, populateValley, syncCamera, teardown]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    return bindGroveInput(
      canvas,
      () => cameraRef.current,
      (next) => {
        if (!readyRef.current || !rendererRef.current) return;
        pauseForFreeFly();
        syncCamera(next, false);
      },
      keysRef.current,
    );
  }, [pauseForFreeFly, syncCamera]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (e.code === "KeyH" && tag !== "INPUT" && tag !== "TEXTAREA" && tag !== "SELECT") {
        e.preventDefault();
        setHudHidden((prev) => !prev);
      } else if (
        e.code === "Space" &&
        tag !== "BUTTON" &&
        tag !== "A" &&
        tag !== "INPUT" &&
        tag !== "TEXTAREA" &&
        tag !== "SELECT"
      ) {
        if (!readyRef.current || !rendererRef.current) return;
        e.preventDefault();
        toggleTour();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [toggleTour]);

  const selectDensity = (next: LandscapeDensity) => {
    if (!readyRef.current || !rendererRef.current) return;
    setDensity(next);
    void populateValley(next);
  };

  const updateWind = (value: number) => {
    if (!readyRef.current || !rendererRef.current) return;
    setWindStrength(value);
    windRef.current = value;
    const nextRow = { ...sceneRowRef.current, windStrength: value };
    sceneRowRef.current = nextRow;
    rendererRef.current.setScene(JSON.stringify(nextRow));
    if (value === 0) {
      windTimeRef.current = 0;
      rendererRef.current.setWindTime(0);
    }
  };

  return (
    <div className="ls-root">
      <canvas ref={canvasRef} className="ls-canvas" />

      {!error && (
        <LandscapeHud
          hud={hud}
          progress={progress}
          density={density}
          mood={mood}
          windStrength={windStrength}
          tourPlaying={tourPlaying}
          tourTime={tourTime}
          duration={duration}
          hudHidden={hudHidden}
          onToggleTour={toggleTour}
          onSeekTour={seekTour}
          onSelectDensity={selectDensity}
          onSelectMood={applyMood}
          onWindChange={updateWind}
          onToggleHud={() => setHudHidden((prev) => !prev)}
        />
      )}

      {error && (
        <div className="ls-error-backdrop" role="alert">
          <div className="ls-glass ls-error-card">
            <h1 className="ls-error-title">Unable to start WebGPU Valley Landscape</h1>
            <p className="ls-error-body">{error}</p>
          </div>
        </div>
      )}
    </div>
  );
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <LandscapeViewer />
  </StrictMode>,
);
