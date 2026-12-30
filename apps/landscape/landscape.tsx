import { sizeCanvas } from "@telperion/render/canvas";
import { phoneScreen, usePageActive, watchDevice } from "../site/page-active";
import { Header } from "../site/Header";
import { useInspection } from "@telperion/render/inspect";
import { Recovery, SafeStart, useHeavyVisit } from "../site/Recovery";
import { deviceLost, webGpuIssue } from "@telperion/render/webgpu";
import { StrictMode, useCallback, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";

import { growValley, growthMetrics } from "./landscape-growth";
import { loadModule } from "@telperion/render/module";
import { NearWind } from "@telperion/render/near-wind";
import { WebForestRenderer } from "@telperion/render/bindings";
import {
  bindGroveInput,
  cameraFromPose,
  eyeOfCamera,
  flyStep,
  type GroveCamera,
} from "@telperion/render/camera";
import {
  EMPTY_STATS,
  type ForestFrameStats,
  type HudMetrics,
} from "@telperion/render/metrics";
import {
  forestStart, LandscapeHud,
  type LandscapeDensity,
  type LandscapeMood,
  type LandscapeProgress,
} from "./landscape-hud";
import {
  discardMismatchedHeroes, HERO_LOOKAHEAD_S, heroRequestLimit, LandscapeWorkerPool,
  type HeroMesh, type PlacedTrees,
} from "./landscape-pool";
import {
  MOVE_KEYS,
  applyPose,
  clampAboveTerrain,
  loadValleyForest,
  sampleSplinePose,
  stepBlendPose,
  type ResumeBlend,
} from "./landscape-tour";
import { fetchGifts, type ValleyGift } from "./landscape-gifts";
import { GiftFinder } from "./landscape-finder";
import "./landscape.css";

const DEFAULT_MOOD: LandscapeMood = "golden";
const DEFAULT_DURATION_S = 26.0;
const MAX_PIXEL_RATIO = 1.25;
const MAX_CANVAS_PIXELS = 1920 * 1080;

function parseInitialParams() {
  const params = new URLSearchParams(window.location.search);
  const phone = phoneScreen();
  const forest = forestStart(Number(params.get("density")), phone);
  const creek = params.has("creek");
  const bench = !creek && params.get("bench") === "1";
  const raw = creek ? null : params.get("gift");
  const gift = raw && /^[0-9a-f-]{36}$/.test(raw) ? raw : null;
  return { ...forest, bench, gift, phone, creek };
}

interface BenchFrameSample {
  readonly t: number;
  readonly rafDtMs: number;
  readonly presentedDtMs: number;
  readonly jsTotalMs: number;
  readonly windMs: number;
  /** Of it, the near trees' sway: asking for poses and taking them. */
  readonly nearWindMs: number;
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
  const pageActive = usePageActive();
  const initialRef = useRef<ReturnType<typeof parseInitialParams> | null>(null);
  if (initialRef.current === null) {
    initialRef.current = parseInitialParams();
  }
  const { density: initialDensity, workers, phone, creek } = initialRef.current;
  const smallest = phone ? 8 : 64;
  const benchEnabled = initialRef.current.bench;
  const finderGift = initialRef.current.gift;
  // Begin beside the showcase trees. From above, the small stand is almost invisible.
  const opening = phone && !benchEnabled ? 12.5 : 0;
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rendererRef = useRef<WebForestRenderer | null>(null);
  const readyRef = useRef<boolean>(false);
  const [rendererReady, setRendererReady] = useState(false);

  const rafIdRef = useRef<number>(0);
  const observerRef = useRef<ResizeObserver | null>(null);
  const cameraRef = useRef<GroveCamera>(
    cameraFromPose({ position: [-132, 93, 218], target: [28, 56, -80] }),
  );
  const keysRef = useRef<Set<string>>(new Set());
  const sceneRowRef = useRef<Record<string, number>>({});
  const windRef = useRef<number>(0.44);
  const gustUntilRef = useRef(0);
  const windTimeRef = useRef<number>(0);
  const buildTokenRef = useRef<number>(0);
  const growthRef = useRef(growthMetrics());
  const loadingRef = useRef<boolean>(true);
  const tourPlayingRef = useRef(!creek && !matchMedia("(prefers-reduced-motion: reduce)").matches);
  const tourTimeRef = useRef(opening);
  const durationRef = useRef<number>(DEFAULT_DURATION_S);
  const resumeBlendRef = useRef<ResumeBlend | null>(null);
  const specIdsRef = useRef<PlacedTrees>(new Map());
  const inFlightRef = useRef<Set<number>>(new Set());
  const readyMeshesRef = useRef<Array<HeroMesh & { treeId: number }>>([]);
  const failedHeroesRef = useRef<Set<number>>(new Set());
  const poolRef = useRef<LandscapeWorkerPool | null>(null);
  const nearWindRef = useRef<NearWind | null>(null);

  // Planted gift trees, fetched once; a valley that cannot reach them grows without.
  const giftsRef = useRef<Promise<readonly ValleyGift[]> | null>(null);
  giftsRef.current ??= creek ? Promise.resolve([]) : fetchGifts(AbortSignal.timeout(4000), finderGift !== null);

  const [error, setError] = useState<string | null>(null);
  const [density, setDensity] = useState<LandscapeDensity>(initialDensity);
  const [mood, setMood] = useState<LandscapeMood>(DEFAULT_MOOD);
  const [windField, setWindField] = useState(true);
  const [windStrength, setWindStrength] = useState<number>(0.44);
  const [tourPlaying, setTourPlaying] = useState(tourPlayingRef.current);
  const [debug, setDebug] = useState(new URLSearchParams(location.search).get("debug") === "1");
  const inspection = useInspection(rendererRef, rendererReady && debug);
  const [tourTime, setTourTime] = useState(opening);
  const [duration, setDuration] = useState<number>(DEFAULT_DURATION_S);
  const [hudHidden, setHudHidden] = useState<boolean>(false);
  const [presented, setPresented] = useState(false);
  const [progress, setProgress] = useState<LandscapeProgress | null>({
    current: 0,
    total: initialDensity,
    label: "Preparing the valley…",
  });
  const [hud, setHud] = useState<HudMetrics>({
    fps: 0,
    frameMs: 0,
    gpuMb: 0,
    stats: EMPTY_STATS,
  });

  const teardown = useCallback(() => {
    readyRef.current = false;
    setRendererReady(false);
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
    nearWindRef.current?.dispose();
    nearWindRef.current = null;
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
      console.error(message);
      setError(message);
    },
    [teardown],
  );

  const syncCamera = useCallback((cam: GroveCamera) => {
    if (!readyRef.current || !rendererRef.current) return;
    const safe = clampAboveTerrain(cam);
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
      growthRef.current = growthMetrics();
      inFlightRef.current.clear();
      readyMeshesRef.current.length = 0;
      failedHeroesRef.current.clear();
      const isCurrent = () => buildTokenRef.current === token && poolRef.current === pool;
      const report = (p: LandscapeProgress | null) => {
        if (isCurrent()) setProgress(p);
      };
      try {
        const args = [pool, count, isCurrent, report, specIdsRef.current] as const;
        const gifts = giftsRef.current!;
        const done = creek
          ? await (await import("./creek")).growCreek(Promise.resolve(renderer), pool, isCurrent,
              specIdsRef.current, growthRef.current, current => report({
                label: "Growing the wood", current, total: 100,
              }))
          : benchEnabled
            ? await loadValleyForest(await renderer, ...args, gifts)
            : await growValley(Promise.resolve(renderer), ...args, growthRef.current, creating !== undefined, gifts);
        if (done && isCurrent()) loadingRef.current = false;
      } catch (e) {
        if (isCurrent()) {
          failFatal(e instanceof Error ? e.message : String(e));
        }
      }
    },
    [benchEnabled, creek, failFatal],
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
    // An in-place turn changes the aim even when the eye is still on the spline.
    resumeBlendRef.current = { from: { position: eye, target }, elapsed: 0 };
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
    if (!canvas || !pageActive || error) return;
    let disposed = false;
    let stopWatching: (() => void) | undefined;

    const resizeCanvas = () => {
      sizeCanvas(canvas, MAX_PIXEL_RATIO, creek ? 2560 * 1440 : MAX_CANVAS_PIXELS);
      if (readyRef.current) rendererRef.current?.resize(canvas.width, canvas.height);
    };

    const start = async () => {
      try {
        const [, bank] = await Promise.all([loadModule(), creek ? import("./creek") : undefined]);
        if (bank) performance.mark("creek-module");
        if (disposed) return;
        const len = WebForestRenderer.landscapeDuration();
        durationRef.current = len;
        setDuration(len);

        poolRef.current = new LandscapeWorkerPool(workers);
        resizeCanvas();
        const creating = WebForestRenderer.create(canvas) as Promise<WebForestRenderer>;
        // Start the floor and first saplings while WebGPU compiles pipelines.
        if (!benchEnabled) void populateValley(density, creating);
        const created = await creating;
        if (disposed || !poolRef.current) {
          created.dispose();
          created.free();
          return;
        }
        rendererRef.current = created;
        if (bank) performance.mark("creek-device");
        stopWatching = watchDevice(canvas, () => failFatal("the GPU device was lost"));
        const nearWind = new NearWind(created, (err) => failFatal(err.message));
        nearWindRef.current = nearWind;
        readyRef.current = true;
        setRendererReady(true);
        // Request at 110 normalized px, start the detail glide at 121, full at 275.
        created.setTierPolicy(16, 220, 150, 0.3, 0.08);
        created.enableSmoothTransitions();
        if (bank) {
          const pose = bank.creekPose(canvas.height > canvas.width);
          cameraRef.current = cameraFromPose(pose);
          created.setScene(JSON.stringify(bank.creekLight));
          created.setWindField(true);
          applyPose(created, pose);
        } else if (Object.keys(sceneRowRef.current).length) {
          created.setScene(JSON.stringify(sceneRowRef.current));
          created.setWindField(windField);
          syncCamera(cameraRef.current);
        } else {
          applyMood(DEFAULT_MOOD);
          const initialPose = sampleSplinePose(opening);
          cameraRef.current = cameraFromPose(initialPose);
          applyPose(created, initialPose);
        }

        const observer = new ResizeObserver(resizeCanvas);
        observerRef.current = observer;
        observer.observe(canvas);
        const loadStartMs = performance.now();
        let loadDurationMs = 0;
        let loadRecorded = false;
        const benchFrames: BenchFrameSample[] = [];
        if (benchEnabled) void populateValley(density);

        let lastMs = performance.now();
        let lastPresentedMs = lastMs;
        let emaDt = 16.7;
        let lastHudMs = lastMs;
        let lastGpuMb = 0;
        let prevEye = eyeOfCamera(cameraRef.current);
        let smoothVel: [number, number, number] = [0, 0, 0];
        let totalFrames = 0;
        let skippedFrames = 0;
        // One pose of the near trees a picture, not one a tick.
        let askedWind = false;
        let settledSince = 0;
        let entering = creek;
        let heroUploads = 0;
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
            if (!entering && MOVE_KEYS.some((k) => keysRef.current.has(k))) {
              pauseForFreeFly();
              const moved = flyStep(cameraRef.current, keysRef.current, dtSec, "look");
              if (moved !== cameraRef.current) syncCamera(moved);
            } else if (tourPlayingRef.current && (!(benchEnabled || phone) || !loadingRef.current)) {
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
            if (windRef.current > 0 || Math.fround(windTimeRef.current) < gustUntilRef.current) {
              windTimeRef.current += dtSec;
              active.setWindTime(windTimeRef.current);
            }
            const tAsk0 = performance.now();
            if (!askedWind) askedWind = nearWind.ask();
            const askedAt = performance.now(), answersMs = nearWind.takeMs();
            const nearWindMs = askedAt - tAsk0 + answersMs;
            const windMs = askedAt - tWind0 + answersMs;

            // Only the head of a refined mesh is read here; the renderer
            // hands the rest to the card within its frame budget.
            let decodeMs = 0;
            let uploadedThisFrame = false;
            const ready = readyMeshesRef.current;
            discardMismatchedHeroes(ready, specIdsRef.current);
            const speed = Math.hypot(...smoothVel);
            const nextMesh = ready.shift();
            if (nextMesh) {
              const tDec0 = performance.now();
              active.submitHeroMeshBytes(nextMesh.treeId, nextMesh.bytes);
              decodeMs = performance.now() - tDec0;
              heroUploads += 1;
              uploadedThisFrame = true;
            }

            const tWanted0 = performance.now();
            const maxInFlight = heroRequestLimit(loadingRef.current, pool.size, ready.length);
            if (
              (!loadingRef.current || (!benchEnabled && specIdsRef.current.size > 0)) &&
              inFlightRef.current.size < maxInFlight
            ) {
              const currentWanted = Array.from(active.wantedHeroes());
              // Look 0.8 s ahead along the tour spline or free-fly velocity so
              // workers finish refining trees before they enter the visible ramp.
              let aheadWanted: number[] = [];
              if (tourPlayingRef.current) {
                const aheadPose = sampleSplinePose(
                  (tourTimeRef.current + HERO_LOOKAHEAD_S) % durationRef.current,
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
                if (speed > 0.5) {
                  const lead = Math.min(25, speed * HERO_LOOKAHEAD_S) / speed;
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
                const specId = specIdsRef.current.get(treeId)?.id;
                if (specId === undefined) continue;
                if (!pool.admits(specId)) break; // the most pressing goes first
                inFlightRef.current.add(treeId);
                void pool
                  .refineHero(specId)
                  .then((mesh) => {
                    if (
                      readyRef.current &&
                      buildTokenRef.current === token &&
                      rendererRef.current === active
                    ) {
                      readyMeshesRef.current.push({ treeId, ...mesh });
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

            const hadPending = active.hasPendingHeroes();
            const tDraw0 = performance.now();
            const stats = JSON.parse(active.draw()) as ForestFrameStats;
            const drawCpuMs = performance.now() - tDraw0;
            totalFrames += 1;
            let presentedDtMs = 0;
            if (stats.skipped) {
              skippedFrames += 1;
            } else {
              // Growing can report progress before WebGPU has drawn even the ground.
              if (!creek && totalFrames - skippedFrames === 1) setPresented(true);
              if (entering && !loadingRef.current) {
                const busy = hadPending || inFlightRef.current.size || ready.length ||
                  active.wantedHeroes().length;
                // Let the final near meshes finish their 0.6 second detail glide.
                settledSince = busy ? 0 : settledSince || now;
                if (settledSince && now - settledSince >= 600) {
                  entering = false;
                  performance.mark("creek-ready");
                  setPresented(true);
                }
              }
              askedWind = false;
              growthRef.current.growthStepsPresented = growthRef.current.growthStepsApplied;
              presentedDtMs = Math.max(0.1, now - lastPresentedMs);
              lastPresentedMs = now;
              emaDt = emaDt * 0.88 + presentedDtMs * 0.12;
              recentRafMs.push(presentedDtMs);
              if (recentRafMs.length > 180) recentRafMs.shift();
            }
            let hudMs = 0;
            if (loadingRef.current && !benchEnabled) lastGpuMb = active.gpuBytes() / (1024 * 1024);
            if (now - lastHudMs >= 100) {
              const tHud0 = performance.now();
              lastHudMs = now;
              lastGpuMb = active.gpuBytes() / (1024 * 1024);
              setHud({ fps: emaDt > 0 ? 1000 / emaDt : 0, frameMs: emaDt, gpuMb: lastGpuMb, stats });
              if (tourPlayingRef.current) setTourTime(tourTimeRef.current);
              hudMs = performance.now() - tHud0;
            }
            const jsTotalMs = performance.now() - tickStartMs + answersMs;
            if (benchEnabled && !loadingRef.current) {
              benchFrames.push({
                t: tourTimeRef.current,
                rafDtMs,
                presentedDtMs,
                jsTotalMs,
                windMs,
                nearWindMs,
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
                // For a scenario that turns the camera or plants by itself.
                renderer: active, pool, placed: specIdsRef.current, nearWind,
              };
            }
            (window as unknown as { __landscapeMetrics?: Record<string, unknown> }).__landscapeMetrics =
              {
                ...growthRef.current,
                gpuMb: lastGpuMb,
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
      stopWatching?.();
      setPresented(false);
    };
  }, [applyMood, failFatal, pauseForFreeFly, populateValley, syncCamera, teardown, workers, phone, creek, pageActive, error]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || (creek && !presented)) return;
    return bindGroveInput(
      canvas,
      () => cameraRef.current,
      (next) => {
        if (!readyRef.current || !rendererRef.current) return;
        pauseForFreeFly();
        syncCamera(next);
      },
      keysRef.current,
      "look",
    );
  }, [pauseForFreeFly, syncCamera, creek, presented]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (e.code === "Backquote" && !e.repeat) {
        inspection.setFrozen(false);
        inspection.setMode("off");
        rendererRef.current?.setLodFrozen(false);
        rendererRef.current?.setDiagnosticMode("off");
        setDebug(on => !on);
      }
      if (e.code === "KeyH" && tag !== "INPUT" && tag !== "TEXTAREA" && tag !== "SELECT") {
        e.preventDefault();
        setHudHidden((prev) => !prev);
      } else if (
        !creek && e.code === "Space" &&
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
  }, [creek, toggleTour, inspection.setFrozen, inspection.setMode]);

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
    // Settle without rewinding through earlier gusts.
    if (value === 0) rendererRef.current.setWindTime(windTimeRef.current);
  };

  const eyeNow = useCallback(() => eyeOfCamera(cameraRef.current), []);
  useHeavyVisit("valley", pageActive && !error);
  if (error && deviceLost(error)) return <Recovery place="valley" lost start={() => location.reload()}/>;
  const issue = webGpuIssue(error);
  if (issue) return <><Header current="Landscape"/>
    <main className="ls-root"><div className="valley-wait" data-no-webgpu role="status">
      <div><h1>Telperion Valley</h1><p>This is a still view. Walking through the valley needs WebGPU.</p></div>
    </div></main></>;

  return (
    <><Header current="Landscape">
      {finderGift && <a href={"/tree/gift/" + encodeURIComponent(finderGift)}>Gift tree</a>}
    </Header><div className="ls-root">
      <canvas ref={canvasRef} className="ls-canvas" data-walkable={creek && presented || undefined} />
      {creek && !error && !presented && (
        <div className="valley-wait" role="status">
          <div><h1>By the creek</h1>
            <p>{progress && progress.total === 100 ? progress.current < 100
              ? `Growing the wood · ${progress.current}%` : "Finishing the nearest trees…" : "Preparing the creek…"}</p>
          </div>
        </div>
      )}

      {!creek && !error && (
        <LandscapeHud
          debug={debug} inspection={inspection}
          hud={hud}
          progress={progress} presented={presented}
          density={density} phone={phone}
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
          windField={windField}
          onToggleWindField={() => {
            const renderer = rendererRef.current;
            if (!renderer) return;
            renderer.setWindField(!windField);
            if (windField) gustUntilRef.current = 0;
            setWindField(!windField);
          }}
          onGust={() => {
            const renderer = rendererRef.current;
            if (!renderer) return;
            const [x, , z] = cameraRef.current.target;
            renderer.addWindEmitter(x, z, 80, 2);
            // The renderer timestamps a pulse in f32 seconds.
            gustUntilRef.current = Math.fround(windTimeRef.current) + 3;
            setWindField(true);
          }}
          onWindChange={updateWind}
          onToggleHud={() => setHudHidden((prev) => !prev)}
        />
      )}

      {/* The finder reads the clearings from the render module, so it waits for it. */}
      {!error && finderGift && rendererReady && (
        <GiftFinder gifts={giftsRef.current!} giftId={finderGift} eye={eyeNow}
          onGo={(pose) => {
            pauseForFreeFly();
            setHudHidden(true);
            syncCamera(cameraFromPose(pose));
          }} />
      )}

      {error && (
        <div className="ls-error-backdrop" role="alert">
          <div className="ls-glass ls-error-card">
            <h1 className="ls-error-title">The valley could not open</h1>
            <p className="ls-error-body">{phone
              ? "Try growing the valley again." : "Try a smaller forest or reload the page."}</p>
            <a href={`/landscape?density=${smallest}`}>Grow {smallest} trees</a>
          </div>
        </div>
      )}
    </div></>
  );
}

flushSync(() => createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <SafeStart place="valley"><LandscapeViewer /></SafeStart>
  </StrictMode>,
));
