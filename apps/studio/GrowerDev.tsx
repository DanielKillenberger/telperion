"use client";

/* ------------------------------------------------------------------ *
 * THE THING THE OWNER STEERS FROM
 *
 * A canvas and a panel, and it ships before the generator is any good
 * on purpose: steering starts at the first ugly tree, not at the
 * hundredth commit. The owner is the only judge of the look, and this
 * is what they judge from.
 *
 * Everything visual belongs to the stage, and the stage is the Rust
 * renderer now. This component owns the params, the panel, and the
 * lifecycle of the stage on the canvas - nothing else. Seed and every
 * slider regenerate in place; there is no reload and no route change
 * anywhere in the loop.
 * ------------------------------------------------------------------ */

import { deviceLost, WebGpuCard, webGpuIssue } from "@telperion/render/webgpu";
import { InspectLod, useInspection } from "@telperion/render/inspect";
import { useMemo, useCallback, useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";

import { presetById, type TreePreset } from "telperion";
import { wire } from "telperion/internal/wire";
import type { FrameStats, SceneRow, Submitted, TimingReport, View } from "@telperion/render";

import { Fit } from "./Fit";
import { useFit } from "./fit/session";
import { useDraft } from "./fit/draft";
import { FIND } from "../../library/claim";
import { difference, showing, type Opened } from "@telperion/render/look";
import { Trees, useLook } from "./LookControls";
import { Dials, Studio } from "./dials";
import { presetToParams, toFamily } from "@telperion/render/family";
import {
  OPENING_PARAMS,
  type GrowerParams,
  normalizeSeed,
  randomSeed,
} from "@telperion/render/params";
import { LimbPoke, PokeModes, pushState, useLimbPoke } from "./LimbPoke";
import { SheetHead, usePhone } from "./Phone";
import { PhoneStudio } from "./PhoneStudio";
import { CollidersControl, useColliders } from "./CollidersControl";
import { ExportDialog } from "./ExportDialog";
import { ExportWorkerClient, type SpecimenSnapshot } from "./export-client";
import { createStage, type Stage } from "@telperion/render/rust-stage";
import { type Held, type Job, type Kind, type Scene, LAST_YEAR, release, stageRun } from "./grow-in";
import { createMorphCoalescer } from "./grow-worker-run";
import { GrowthWorkerClient } from "./growth-client";
import { latestBuild } from "@telperion/render/latest-build";
import { Lighting, LightingRigSwitcher, Telemetry } from "./Lighting";
import { LightCycle, PairBar, PairTop, useTwoTrees } from "./TwoTrees";
import { cycleOf, presetOf } from "./two-trees";
import { Explorer, mixture, transfer } from "./Explorer";
import { HEAVY_CROWN } from "./MixSteps";
import { useExplorer } from "./use-mix";
import { ingredient } from "./mixing";
import { MixChooser, type Choice } from "./MixChooser";
import type { Species } from "./library-space";
import { photograph } from "./explore/edits";
import { Screens } from "./explore/Screens";
import { findOf, isUnnamed, sameKind, standing, type Find } from "./explore/finds";
import { sizeOf } from "./explore/sources";
import { Opening } from "./explore/Opening";
import { initialVisit, useLastWork, rememberPicture } from "./resume";
import { routeOf, useExplore } from "./explore/session";
import { clearing } from "./explore/picture";
import { Recovery, useHeavyVisit } from "../site/Recovery";
import { phoneScreen, usePageActive, watchDevice } from "../site/page-active";
import { Header, ReadingLinks } from "../site/Header";
import { WindTrack } from "./wind-track";
import { Icon, type StageControls } from "./Dock";
import { Environment, EnvironmentBar, SceneSwitch } from "./EnvironmentPanel";
import { summary } from "./environment";
import { isOpen, OPEN_SKY } from "@telperion/render/environment";
import { useEnvironment, type EnvironmentSession } from "./environment-session";
import { changed, controls } from "@telperion/render/panel";
import { humanCheck } from "./HumanCheck";
import { unchanged } from "./add-tree";
import { ReportDialog } from "./ReportDialog";
import { LibraryCard, LibraryDialog, type Hold, type LibraryMode } from "./Library";
import { entryOf, libraryTree, sourceTree } from "./trees";
import { focusCarving, plantedTree, portraitFor, remoteKey, showCarving, type RemoteTree } from "./planted-tree";
import { Breadcrumbs, ShareButton } from "./Breadcrumbs";
import {
  STUDIO_TABS,
  applyBaselineRouteOverrides,
  buildBreadcrumbs,
  createHistorySync,
  decodeRoute,
  documentTitleForRoute,
  encodeRoute,
  routeFromStudioState,
  type BreadcrumbAction,
  type HistoryMode,
  type HistorySync,
  type StudioTab,
  type StudioRoute,
  type TreeRoute,
} from "./router";
import "./grower-dev.css";
import "./export.css";
import "./phone.css";
import "./explore/explore.css";
import "./workspace.css";
import "./mixing.css";

/** A build this cheap, in milliseconds, runs on every notch of a dial;
 *  a dearer one waits `BUILD_SETTLE_MS` after the last notch. About
 *  five frames. Branch generations down to fixed twig anatomy can
 *  take seconds, so the measured last build decides the schedule.
 *  Another tree is a choice, not a notch, and is built at once. */
const BUILD_LIVE_MS = 80;
const BUILD_SETTLE_MS = 250;

/** The release and the commit this page was built from. */
declare const __TELPERION_BUILD__: string;

export const tabs = STUDIO_TABS;

const tabCues: Record<typeof tabs[number], string> = {
  Trees: "Built-in species, community library, and saved looks",
  Blend: "Morph between 2 or 3 species in continuous tree space",
  Sculpt: "Curated controls for shape, bark, leaves, and fantasy",
  "All Traits": "Search and fine-tune every engine parameter",
  "AI Fit": "Fit a tree from research notes and reference photos",
  Scene: "Lighting, obstacles and pruning, and GPU diagnostics",
};

export function GrowerDev() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const stageRef = useRef<Stage | null>(null);
  const envRef = useRef<EnvironmentSession | null>(null);
  const buildsRef = useRef<ReturnType<typeof latestBuild<Job<GrowerParams>, Submitted & { buildMs: number }>> | null>(null);
  /* The year a grow-in or a played year has drawn, while it runs. */
  const [growing, setGrowing] = useState<string | null>(null);

  const [initialLink] = useState(initialVisit);
  const [poster, setPoster] = useState(initialLink.picture);
  /* The first address as one tree or one blend, whose view it may set. */
  const first = initialLink.route.mode === "tree" || initialLink.route.mode === "blend" ? initialLink.route : null;
  const pageActive = usePageActive();
  const [ready, setReady] = useState(false);
  const [preparing, setPreparing] = useState(false);
  /* Trees can be asked for. They grow while the stage is still coming. */
  const [growable, setGrowable] = useState(false);
  const [buildError, setBuildError] = useState<string | null>(null);
  // Restore the entire last successful request after a refusal.
  const [drawn, setDrawn] = useState<GrowerParams | null>(null);
  const [working, setWorking] = useState<GrowerParams | null>(null);
  const [tab, setTab] = useState<StudioTab>(() =>
    initialLink.route.mode === "blend" ? "Blend" : initialLink.route.mode === "tree" ? initialLink.route.tab : "Trees",
  );
  const [mobile, setMobile] = useState(() => matchMedia("(max-width: 960px)").matches);
  const [open, setOpen] = useState(() =>
    !first?.panelHidden && tab !== "Trees" && tab !== "Blend",
  );
  const initialRemote = remoteKey(initialLink.route);
  /* A library tree a link asks for, until it stands and its address is its own; or a gift. */
  const [remoteId, setRemoteId] = useState(initialRemote);
  const [lookName, setLookName] = useState<string | null>(() =>
    initialLink.route.mode === "tree" ? initialLink.route.look : null,
  );
  const [lookSpecies, setLookSpecies] = useState<string | null>(() =>
    initialLink.route.mode === "tree" ? initialLink.route.lookSpecies : null,
  );
  const [lookExplicitSeed, setLookExplicitSeed] = useState<number | null>(() =>
    initialLink.route.mode === "tree" && initialLink.route.look && initialLink.hasExplicitSeed
      ? initialLink.route.seed
      : null,
  );
  const remoteBaselineRef = useRef<(RemoteTree & { id: string }) | null>(null);
  const pendingRemoteRequestRef = useRef<{
    id: string;
    route: TreeRoute;
    explicit: { seed: boolean; age: boolean };
  } | null>(
    initialLink.route.mode === "tree" && initialRemote
      ? {
          id: initialRemote,
          route: initialLink.route,
          explicit: { seed: initialLink.hasExplicitSeed, age: initialLink.hasExplicitAge },
        }
      : null,
  );
  const lookBaselineRef = useRef<{ name: string; species: string | null; params: GrowerParams } | null>(null);
  const pendingLookRequestRef = useRef<{
    name: string;
    route: TreeRoute;
    explicit: { seed: boolean; age: boolean };
  } | null>(
    initialLink.route.mode === "tree" && initialLink.route.look
      ? {
          name: initialLink.route.look,
          route: initialLink.route,
          explicit: { seed: initialLink.hasExplicitSeed, age: initialLink.hasExplicitAge },
        }
      : null,
  );
  const [baselineRev, setBaselineRev] = useState(0);
  const remote = remoteBaselineRef.current?.id === remoteId ? remoteBaselineRef.current : null;
  const gift = remote?.gift;
  const clearRemote = useCallback(() => {
    remoteBaselineRef.current = null;
    pendingRemoteRequestRef.current = null;
    setRemoteId(null);
  }, []);
  const lastCommittedSeedRef = useRef<number>(initialLink.params.seed);
  /* The tree a seed still being typed has made. */
  const seedEditingRef = useRef<GrowerParams | null>(null);
  const pendingLight = useRef<SceneRow | undefined>(initialLink.light);
  const pendingWindRef = useRef<number>(first?.wind ?? 0);
  const historySyncRef = useRef<HistorySync | null>(null);
  if (historySyncRef.current === null) {
    historySyncRef.current = createHistorySync(
      window.history,
      () => window.location.pathname + window.location.search,
      180,
    );
  }
  const navIntentRef = useRef<HistoryMode>("replace");
  const applyingPopstateRef = useRef(false);
  const [popstateSeq, setPopstateSeq] = useState(0);
  const markNav = useCallback((mode: HistoryMode) => {
    if (mode === "push") navIntentRef.current = "push";
  }, []);
  const [refused, setRefused] = useState(false);
  const [loadAttempt, setLoadAttempt] = useState(0);
  /* The device is gone, and nothing draws until a new one is asked for. */
  const lostRef = useRef(false);
  const [exportOpen, setExportOpen] = useState(false);
  const exportClientRef = useRef<ExportWorkerClient | null>(null);
  if (exportClientRef.current === null) {
    exportClientRef.current = new ExportWorkerClient();
  }
  const [snapshot, setSnapshot] = useState<SpecimenSnapshot | null>(null);
  const revisionRef = useRef(0);
  /* Whether the tree on the canvas was grown through a scene: the export
     snapshot beside it describes the tree alone. */
  const [shaped, setShaped] = useState(false);

  useEffect(() => {
    if (!pageActive) return;
    const client = exportClientRef.current!;
    return () => {
      client.dispose();
    };
  }, [pageActive]);

  const [onPhone] = useState(phoneScreen);
  const singleWorker = useRef<GrowthWorkerClient | null>(null);
  /* The explorer: its sheet, or one find, in place of the Studio's own tools. */
  const explore = useExplore({ route: initialLink.route, origin: initialLink.origin, stage: stageRef, canvas: canvasRef, ready, small: mobile, phone: onPhone });
  const { place, view: sheetView, find, asked } = explore;
  const studio = place === "known";

  // The opening sheet, known species and finished sheets are photographs.
  // Keep the live canvas through the return flight, then let it go.
  const browsing = sheetView.kind === "all" && (explore.catalogue === "known" || explore.catalogue === "claimed"
    || explore.catalogue !== "new" && explore.search.trim() !== "");
  const needsStage = !onPhone || place !== "sheet" || !browsing && explore.sheet.tiles.length < explore.sheet.size;
  const [returning, setReturning] = useState(false);
  useEffect(() => {
    if (!onPhone || needsStage) return setReturning(onPhone);
    const flight = canvasRef.current?.parentElement?.getAnimations() ?? [];
    if (!flight.length) return setReturning(false);
    let current = true;
    void Promise.allSettled(flight.map(a => a.finished)).then(() => { if (current) setReturning(false); });
    return () => { current = false; };
  }, [needsStage, onPhone]);
  const lost = !!buildError && deviceLost(buildError);
  const stageActive = pageActive && !lost && (needsStage || returning);
  useHeavyVisit("trees", stageActive);

  /* One device per canvas, for the canvas's whole life. React's
     development double-mount builds a stage and disposes it before the
     live one, so the cleanup disposes whatever this mount created -
     including a stage that arrives after the mount is already gone. */
  useEffect(() => {
    const canvas = canvasRef.current;
    if (canvas === null || !stageActive) return;
    let cancelled = false;
    let stopWatching: (() => void) | undefined;
    const growthWorker = typeof Worker !== "undefined" ? new GrowthWorkerClient() : null;
    singleWorker.current = growthWorker;
    const held: Held = { growth: null, family: null, scene: null };
    heldRef.current = held;
    lostRef.current = false;
    const staged = createStage(canvas, {
      poke: poke.events,
      onError: (message) => {
        if (cancelled) return;
        lostRef.current = deviceLost(message);
        setBuildError(message);
      },
      onTime: (seconds) => timeRef.current?.(seconds),
      onPreparing: setPreparing,
    }).then(
      (stage) => {
        if (cancelled) { stage.dispose(); throw new Error("the canvas is gone"); }
        setWindField(true);
        stageRef.current = stage;
        stopWatching = watchDevice(canvas, () => setBuildError("the GPU device was lost"));
        setReady(true);
        setBuildError(null);
        return stage;
      },
    );
    staged.catch((error: unknown) => { if (!cancelled) setBuildError(String(error)); });
    buildsRef.current = latestBuild(stageRun(staged, held, toFamily, {
      growing: setGrowing,
      built: (ms) => { lastBuildMs.current = ms; },
      cut: (event, outcome) => envRef.current?.cutMade(event, outcome),
    }, growthWorker ? {
      worker: growthWorker,
      // Always precompute leaf-to-limb maps off-thread in the worker so
      // turning Wind or Push Branches on after a calm build never stalls the UI thread.
      windActive: () => true,
    } : undefined));
    setGrowable(true);
    return () => {
      cancelled = true;
      morphRef.current?.cancel();
      buildsRef.current?.dispose();
      buildsRef.current = null;
      if (heldRef.current !== null) release(heldRef.current);
      growthWorker?.dispose();
      singleWorker.current = null;
      stageRef.current?.dispose();
      stopWatching?.();
      stageRef.current = null;
      setReady(false);
      setGrowable(false);
    };
  }, [loadAttempt, stageActive]);

  // What the last build cost and what went up. The surface is allowed
  // to cost more than the tube viewer did; it is not allowed to cost it
  // silently, so the panel says the numbers every time a dial moves.
  const [stats, setStats] = useState<(Submitted & { buildMs: number }) | null>(null);
  const inspection = useInspection(stageRef, ready && stats !== null);
  const [restore, setRestore] = useState(OPENING_PARAMS);
  const [linkError, setLinkError] = useState(initialLink.warning);
  // The seed box is free text so a half-typed number is not thrown
  // away mid-keystroke; `params.seed` only moves when it parses.
  const [seedText, setSeedText] = useState(String(initialLink.params.seed));
  /* Two shipped trees side by side on this canvas, and their light's clock.
     While they hold it the editor's own builds stand aside. */
  const two = useTwoTrees(
    stageRef,
    ready,
    setBuildError,
    initialLink.route.mode === "two-trees" ? initialLink.route.pair : null, pageActive && !lost,
  );
  const timeRef = useRef<((seconds: number) => void) | null>(null);
  const cancelRef = useRef<(() => void) | undefined>(undefined);
  const fit = useFit(initialLink.params, {
    working, stats, canvas:canvasRef.current,
    capture: stageRef.current ? read => stageRef.current!.capture(read) : undefined,
    error:buildError, busy:!ready || !!growing || two.asked !== null, other:tab === "Blend" || two.asked !== null,
  }, setSeedText);
  const { params: edited, placed, setParams, restoreParams } = fit;
  // The timeline, an agent or a scene example may put another tree in a gift's place.
  const giftOn = (tree: GrowerParams) => remoteId?.startsWith("gift/")
    && (!remote || !tree.library && difference(remote.params.preset, tree.preset) === null) ? remoteId.slice(5) : null;
  const giftId = giftOn(edited), placedGift = giftOn(placed);
  // The trees an agent has asked for: each address is an entry of its own once its tree stands.
  const [chosen] = useState(() => new WeakSet<GrowerParams>());
  // Preview submissions also update working. Only promote a successful
  // build to the recovery point once it belongs to the editor.
  useEffect(() => {
    if (working === edited) setRestore(edited);
  }, [working, edited]);
  const [choice, choose] = useState<Choice | null>(null);
  const exploring = studio && tab === "Blend";
  const explorer = useExplorer(first?.mode === "blend" ? first : undefined, loadAttempt, exploring);
  // A blend with an unresolved corner is no tree: the one last open stays on stage.
  const params = exploring && explorer.params || edited;
  // A shared mix waits for its ingredients and the core before growing.
  const waitingForCore = exploring && !explorer.params;
  /* A look's tree onto the dials, its seed into the seed box. */
  const applyLook = useCallback((next: GrowerParams) => {
    const taken = setParams(next);
    if (taken) {
      lastCommittedSeedRef.current = next.seed;
    }
    return taken;
  }, [setParams]);
  const restoreLook = useCallback((next: GrowerParams) => {
    const taken = restoreParams(next);
    if (taken) {
      lastCommittedSeedRef.current = next.seed;
    }
    return taken;
  }, [restoreParams]);
  const onLookLoaded = useCallback((found: Opened) => {
    lookBaselineRef.current = { name: found.name, species: lookSpecies, params: found.look };
    setBaselineRev(n => n + 1);
    const pendingReq = pendingLookRequestRef.current;
    if (pendingReq && pendingReq.name === found.name) {
      pendingLookRequestRef.current = null;
      const applied = applyBaselineRouteOverrides(found.look, pendingReq.route, pendingReq.explicit);
      if (applied.warning) setLinkError(applied.warning);
      restoreLook(applied.params);
    } else {
      restoreLook({ ...found.look, seed: lookExplicitSeed ?? found.look.seed });
    }
  }, [lookExplicitSeed, lookSpecies, restoreLook]);
  const onLookFailed = useCallback(() => {
    pendingLookRequestRef.current = null;
    lookBaselineRef.current = null;
    setLookName(null);
    setLookSpecies(null);
    setLookExplicitSeed(null);
    setBaselineRev(n => n + 1);
  }, []);
  const lookConfig = useMemo(() => ({
    name: lookName,
    species: lookSpecies,
    explicitSeed: lookExplicitSeed,
    onLoaded: onLookLoaded,
    onFailed: onLookFailed,
  }), [lookName, lookSpecies, lookExplicitSeed, onLookLoaded, onLookFailed]);
  const look = useLook(applyLook, lookConfig);
  const pausedGift = !!giftId && (exploring || two.holding);
  const waitingForGift = !!giftId && !gift && !pausedGift;
  // The sheet draws its own trees, and a find is built once its recipe is here.
  const waitingForFind = place === "sheet" || place === "find" && !find;
  useLayoutEffect(() => {
    if (!remoteId || remote || pausedGift) return;
    const task = new AbortController();
    const load: Promise<RemoteTree> = giftId
      ? plantedTree(giftId, task.signal)
      : libraryTree("?tree=" + remoteId, task.signal);
    load.then(result => {
      if (task.signal.aborted) return;
      const pendingReq = pendingRemoteRequestRef.current;
      const applied = pendingReq?.id === remoteId
        ? applyBaselineRouteOverrides(result.params, pendingReq.route, pendingReq.explicit)
        : { params: result.params, warning: null };
      if (!restoreLook(applied.params)) throw Error("Disconnect AI Fit to open this tree");
      if (applied.warning) setLinkError(applied.warning);
      pendingRemoteRequestRef.current = null;
      const { seed, family } = applied.params;
      // An address that changed it by hand, or names one of the Studio's tools, opens it there.
      const plain = !pendingReq || pendingReq.route.tab === "Trees";
      if (result.params.library?.found && plain && sameKind(applied.params, result.params)) {
        return showFind({ key: result.params.library.id, params: result.params }, { seed, age: family.age }, true);
      }
      if (!result.gift) return setRemoteId(null);
      remoteBaselineRef.current = { id: remoteId, ...result };
      setBaselineRev(n => n + 1);
    }).catch(error => {
      if (task.signal.aborted) return;
      clearRemote();
      setBaselineRev(n => n + 1);
      setLinkError(error.message);
    });
    return () => task.abort();
  }, [restoreLook, remoteId, remote, giftId, pausedGift, clearRemote]);

  /* Which view of the same tree is drawn. A view is a way of looking at
     a tree rather than a parameter of it, so it lives beside the dials
     rather than among the ones a preset would have to state. */
  const [view, setViewState] = useState<View>(() =>
    initialLink.route.mode === "tree" ? initialLink.route.view : "whole",
  );
  const setView = useCallback((next: View) => {
    markNav("push");
    setViewState(next);
  }, [markNav]);
  /* The sun, the sky and the ground. Not a property of a tree - two
     trees under one sun share it - so it is the renderer's row and not
     a dial, read out of the renderer once there is one rather than
     copied into a second default here. */
  const [scene, setScene] = useState<SceneRow | null>(null);
  const [windTrack] = useState(() => new WindTrack());
  useLayoutEffect(() => () => windTrack.stop(), [windTrack, loadAttempt, stageActive, place, exploring, two.asked, view]);
  const [windField, setWindField] = useState(true);
  /* The last full build selects immediate or settle-after-drag updates.
     More branch generations and finer geometric internodes can cost
     seconds. A ref lets the measured cost steer the next effect
     without triggering another build itself. */
  const lastBuildMs = useRef(0);
  const heldRef = useRef<Held | null>(null);
  // What the renderer did on the last frame, polled - it changes when
  // the camera moves, which no React state does.
  const [frameStats, setFrameStats] = useState<FrameStats | null>(null);
  const [timing, setTiming] = useState<TimingReport | null>(null);
  const [measuring, setMeasuring] = useState(false);

  const [sceneError, setSceneError] = useState<string | null>(null);
  /* Throws the renderer's words; the panel shows them, an AI client gets them. */
  const applyScene = useCallback((patch: SceneRow, glide = false) => {
    const stage = stageRef.current;
    if (!stage) throw Error("no-renderer · The renderer has not started");
    const next = { ...windTrack.scene(stage), ...patch };
    if (glide) windTrack.play(stage, next);
    else {
      windTrack.stop();
      stage.setScene(next);
    }
    setScene(next);
  }, [windTrack]);
  const changeScene = useCallback((patch: SceneRow, glide = false) => {
    if (typeof patch.windStrength === "number") {
      pendingWindRef.current = patch.windStrength;
    }
    if (!scene || !stageRef.current || two.asked) return;
    try {
      applyScene(patch, glide);
      setSceneError(null);
    } catch (error) {
      setSceneError(String(error));
    }
  }, [applyScene, scene, two.asked]);
  /* What stands in the tree's light and what is cut from it: the scene
     beside the family, edited under the Scene tab. Blend and AI Fit grow
     their trees under the open sky whatever it holds. */
  const isolated = exploring || tab === "AI Fit" || !studio;
  const bounds = stats?.bounds;
  const framedSubject = useRef<string | null>(null);
  const env = useEnvironment({
    stage: stageRef, held: heldRef, canvas: canvasRef, ready, params,
    apply: next => {
      if (!applyLook(next)) return false;
      if (giftId) clearRemote();
      // The card owns framing from the first draw, even if an edit
      // interrupts its opening replay before submit reports success.
      framedSubject.current = null;
      stageRef.current?.frameNext();
      return true;
    },
    grow: (age) => setParams((prev) => ({ ...prev, family: { ...prev.family, age } })),
    editing: tab === "Scene" && two.asked === null,
    paired: two.asked !== null,
    isolated,
    busy: params !== working && !refused,
    view, setView,
    wind: () => scene?.windStrength ?? 0,
    setWind: (windStrength) => changeScene({ windStrength }),
    top: bounds?.max[1] ?? 1,
    reach: bounds ? Math.max(...[bounds.min, bounds.max].flatMap((p) => [Math.abs(p[0]), Math.abs(p[2])])) + 0.5 : 2,
    compact: () => { if (mobile) setOpen(false); },
  }, initialLink.environment);
  envRef.current = env;

  /* One request to the stage: the tree built, grown in, or its year
     played. A newer one abandons it between its draws. */
  const { restored } = two;
  const metaRef = useRef({ subject: "", exploring: false, draftName: "", lookName: "", custom: false });
  const [continuing, setContinuing] = useState(false);
  const advanced = useRef<GrowerParams | null>(null);
  const cachedOrbit = useRef<{ subject: string; orbit: NonNullable<ReturnType<Stage["orbit"]>> } | null>(null);
  useLayoutEffect(() => {
    if (!pageActive) {
      // A second departure before the tree returns must keep the original camera.
      const orbit = stageRef.current?.orbit();
      if (orbit && place !== "sheet" && !two.holding && framedSubject.current === metaRef.current.subject) {
        cachedOrbit.current ??= { subject: framedSubject.current, orbit };
      }
      pendingLight.current ??= scene ?? undefined;
      advanced.current = null;
      setDrawn(null);
      setStats(null);
    }
  }, [pageActive]);
  const submit = useCallback((next: GrowerParams, kind: Kind | "advance", grown?: Scene, onSettled?: () => void) => {
    if (kind !== "build") {
      stageRef.current?.setColliders?.(null);
    }
    // Retain a worker session even under open sky. Blend previews are one-shot.
    const subject = metaRef.current.subject;
    const scene = grown ?? (metaRef.current.exploring ? undefined : { environment: OPEN_SKY });
    return cancelRef.current = buildsRef.current?.submit({
      params: next, kind: kind === "advance" ? "build" : kind, scene,
    }, (submitted) => {
      if (kind === "advance") {
        // Commit only after the worker has delivered the visible year.
        advanced.current = next;
        envRef.current?.home();
        setParams(next);
      }
      setBuildError(null);
      setRefused(false);
      setWorking(next);
      setStats(submitted);
      // A playback from a year under the open sky ends on the tree alone.
      setShaped(grown !== undefined && (!isOpen(grown.environment) || grown.seek !== undefined));
      const rev = ++revisionRef.current;
      const current = () => revisionRef.current === rev;
      stageRef.current?.shown(current).then(() => { if (current()) setDrawn(next); }, () => {});
      const meta = metaRef.current;
      const baseName = meta.exploring
        ? "Your mix"
        : next.library?.name ?? sourceTree(next)?.name ?? (meta.lookName || "Custom tree");
      const displayName = meta.draftName || baseName;
      setSnapshot({
        revision: rev,
        wire: wire(toFamily(next)),
        name: displayName,
        age: next.family.age,
        seed: next.seed,
        exploring: meta.exploring,
        custom: !meta.exploring && meta.custom,
      });
      restored();
      if (kind !== "advance") envRef.current?.succeeded();
      // Decide on arrival so a refused or no-op selection cannot arm a
      // camera reset for some later edit. Blend weights share one subject.
      if (kind === "build" && framedSubject.current !== null && framedSubject.current !== subject) stageRef.current?.frameNext();
      framedSubject.current = subject;
      const camera = meta.exploring && stageRef.current?.waiting() && stageRef.current.orbit();
      stageRef.current?.frameIfWaiting();
      const fitted = camera && stageRef.current?.orbit();
      if (camera && fitted) stageRef.current?.look({ ...fitted, yaw: camera.yaw, elevation: camera.elevation });
      const cached = cachedOrbit.current;
      cachedOrbit.current = null;
      if (cached?.subject === subject) stageRef.current?.look(cached.orbit);
      onSettled?.();
    }, (error) => {
      /* A scene edit the grower refused is taken back by the editor, which
         says why: the tree and the scene that stood are grown again. */
      setContinuing(false);
      lostRef.current ||= deviceLost(String(error));
      if (!lostRef.current && grown && envRef.current?.failed(error)) { onSettled?.(); return; }
      setBuildError(String(error));
      setRefused(true);
      onSettled?.();
    });
  }, [restored, setParams]);

  const morphRef = useRef<ReturnType<typeof createMorphCoalescer<GrowerParams>> | null>(null);
  if (morphRef.current === null) {
    morphRef.current = createMorphCoalescer<GrowerParams>((next, done) => {
      const cancel = submit(next, "build", undefined, done);
      return () => { cancel?.(); };
    });
  }
  useEffect(() => () => { morphRef.current?.cancel(); }, []);

  const askedRef = useRef({ subject: "", at: -Infinity });
  useEffect(() => {
    if (!growable || waitingForGift || waitingForCore || waitingForFind) {
      morphRef.current?.cancel();
      return;
    }
    // Another tree was asked for after the device was lost: it gets its own.
    if (lostRef.current) {
      setLoadAttempt(n => n + 1);
      return;
    }
    setGrowing(null);
    const shown = advanced.current;
    advanced.current = null;
    if (shown === params && !two.holding && !exploring) {
      envRef.current?.succeeded();
      return;
    }
    setContinuing(false);
    /* The pair has the canvas: whatever was building or growing in stops
       between its draws, its held growth is let go, and nothing is
       submitted until the way back, which builds these params again. */
    if (two.holding) {
      morphRef.current?.cancel();
      cancelRef.current?.();
      if (heldRef.current !== null) release(heldRef.current);
      return;
    }
    if (exploring) {
      // Non-starving coalesced morphing: keeps intermediate drag previews
      // updating while always converging on the final dragged coordinates.
      morphRef.current?.schedule(params);
      return;
    }
    morphRef.current?.cancel();
    let cancelBuild: (() => void) | undefined;
    const build = (): void => {
      try {
        const asked = isolated ? null : env.takePlay();
        cancelBuild = submit(params, asked?.kind ?? "build", isolated ? undefined : env.scene(asked));
      } catch (error) {
        /* The panel's own words, before any build: nothing was asked of
           the generator, so the tree already on the canvas stays where it
           is beside the message. */
        setBuildError(String(error));
      }
    };

    /* A cheap tree rebuilds on every notch; an expensive one waits for
       the dial to rest. The threshold is the build cost itself, which
       is the one number that says whether rebuilding per notch would
       hold the slider still. A tree at depth is still built at depth -
       this defers, it does not coarsen. */
    const now = performance.now();
    const last = askedRef.current;
    const chosen = last.subject !== metaRef.current.subject && now - last.at > BUILD_SETTLE_MS;
    askedRef.current = { subject: metaRef.current.subject, at: now };
    if (chosen || lastBuildMs.current <= BUILD_LIVE_MS) {
      build();
      return () => { cancelBuild?.(); };
    }
    /* The way back from a pair builds the tree that was up, and the stage
       hands back the camera it was looked at with: nothing is framed. */
    const handle = window.setTimeout(() => {
      build();
    }, BUILD_SETTLE_MS);
    return () => { window.clearTimeout(handle); cancelBuild?.(); };

    /* Frame once off the first real tree. Avoid moving the
       camera on each dial edit. A camera that re-frames whenever the
       tree changes size follows the height dial around the room while
       it is being dragged, which reads as the room moving rather than
       the tree growing. "Once" belongs to the stage and is latched
       there: this component outlives its own stage. */
    /* Blend and AI Fit build under the open sky, which is what an empty
       scene at its own age builds too: crossing between them asks for no
       second build of the same tree. */
  }, [params, growable, waitingForGift, waitingForCore, waitingForFind, submit, two.holding, isolated ? "" : env.grown]);

  /* A pair is drawn whole, and the renderer puts the single tree's view
     back itself, so this follows the editor's view and never the pair. */
  useEffect(() => {
    if (!ready) {
      morphRef.current?.cancel();
      return;
    }
    stageRef.current?.setView(exploring || place === "sheet" ? "whole" : view);
  }, [view, ready, exploring, place]);

  useLayoutEffect(() => {
    if (ready && place !== "sheet") stageRef.current?.setFigure(true);
  }, [ready, place]);

  // An unfinished sheet reuses the stage, but not the single-tree heap.
  // Stop even a synchronous build before the sheet resumes its workers.
  useLayoutEffect(() => {
    if (!onPhone || place !== "sheet") return;
    cancelRef.current?.();
    singleWorker.current?.stop();
  }, [onPhone, place]);

  useEffect(() => {
    if (place !== "sheet") return;
    pendingLight.current = undefined;
    const live = stageRef.current;
    if (live) {
      const dusk = { ...live.scene(), ...clearing };
      live.setScene(dusk);
      setScene(dusk);
    }
    if (heldRef.current !== null) release(heldRef.current);
    framedSubject.current = "";
    setWorking(null);
    setDrawn(null);
    setStats(null);
    setSnapshot(null);
    setBuildError(error => error && (webGpuIssue(error) || deviceLost(error)) ? error : null);
    setRefused(false);
  }, [place]);

  useEffect(() => {
    if (!ready) {
      morphRef.current?.cancel();
      return;
    }
    const stage = stageRef.current;
    if (!stage) return;
    if (pendingLight.current) stage.setScene(pendingLight.current);
    else if (place !== "known") stage.setScene({ ...stage.scene(), ...clearing });
    pendingLight.current = undefined;
    const base = stage.scene();
    if (pendingWindRef.current > 0 && Math.abs((base.windStrength ?? 0) - pendingWindRef.current) > 1e-4) {
      const next = { ...base, windStrength: pendingWindRef.current };
      stage.setScene(next);
      setScene(next);
    } else {
      setScene(base);
    }
  }, [ready]);

  /* The specimen's names and research, the library over the Studio, and how
     often an AI client has asked for its filled form. */
  const draft = useDraft();
  const [library, setLibrary] = useState<LibraryMode | null>(null);
  const closeLibrary = useCallback(() => setLibrary(null), []);
  const [reporting, setReporting] = useState(false);
  const closeReport = useCallback(() => setReporting(false), []);
  const [publishAsk, setPublishAsk] = useState(0);
  const [handBack, setHandBack] = useState<HTMLDivElement | null>(null);
  const [live, setLive] = useState(false);
  const fitting = live || !!fit.session;

  /* The renderer's own numbers, four times a second. They belong to
     frames rather than to trees the panel asked for - the drawn
     triangle count moves when the view does - so nothing but a poll
     sees them. */
  useEffect(() => {
    const read = (): void => { setFrameStats(stageRef.current?.stats() ?? null); };
    read();
    const handle = window.setInterval(read, 250);
    return () => { window.clearInterval(handle); };
  }, [ready]);

  const commitSeed = useCallback((raw: string) => {
    setSeedText(raw);
    const seed = normalizeSeed(raw);
    if (seed !== null) {
      setParams((prev) => seedEditingRef.current = { ...prev, seed });
    }
  }, [setParams]);

  // Keep the unedited find as well as the actual parameters. A studio
  // route alone reconstructs overrides against a built-in preset.
  const origin = find && (studio || place === "find" && find.kept) ? { ...find, picture: undefined } : null;
  const visit = useRef({});
  visit.current = {
    origin, shaped: studio && (origin || placed.blend) ? placed : undefined, search: explore.search,
    mix: exploring ? explorer.visit : undefined,
    seek: !isolated && !env.locked && env.at ? { ...env.at, age: params.family.age } : undefined,
    environment: studio ? env.environment : undefined, light: place !== "sheet" ? scene : undefined,
  };
  const finalizeSeed = useCallback(() => {
    const wasEditing = seedEditingRef.current !== null;
    seedEditingRef.current = null;
    const seed = normalizeSeed(seedText);
    if (seed !== null && (wasEditing || seed !== lastCommittedSeedRef.current)) {
      const changed = seed !== lastCommittedSeedRef.current;
      lastCommittedSeedRef.current = seed;
      if (changed) {
        historySyncRef.current?.commit(currentRouteUrlRef.current, "push", visit.current);
      }
    }
  }, [seedText]);

  /* The age rebuilds through the same engine path as any dial. */
  const setAge = useCallback((age: number, mode: HistoryMode = "replace") => {
    markNav(mode);
    envRef.current?.home();
    setParams((prev) => ({ ...prev, family: { ...prev.family, age } }));
  }, [markNav, setParams]);

  const reroll = useCallback(() => {
    const seed = randomSeed();
    lastCommittedSeedRef.current = seed;
    markNav("push");
    setSeedText(String(seed));
    setParams((prev) => ({ ...prev, seed }));
  }, [markNav, setParams]);

  /* Loads a named tree onto the dials. Every dial, exactly: the panel
     reaches all of the preset's terms, so this puts the owner ON the
     authored tree rather than near it, with the whole parameter set
     under their hands to argue with. */
  const loadPreset = useCallback((preset: TreePreset) => {
    markNav("push");
    clearRemote();
    lookBaselineRef.current = null;
    pendingLookRequestRef.current = null;
    setLookName(null);
    setLookSpecies(null);
    setLookExplicitSeed(null);
    setLinkError(null);
    applyLook({ ...presetToParams(preset), seed: edited.seed });
    if (mobile) setOpen(false);
  }, [applyLook, clearRemote, edited.seed, markNav, mobile]);

  const selectTab = useCallback((next: StudioTab) => {
    if (next === tab) return;
    markNav("push");
    setTab(next);
  }, [markNav, tab]);

  const enterTwoTrees = useCallback(() => {
    markNav("push");
    two.enter();
  }, [markNav, two]);

  const leaveTwoTrees = useCallback(() => {
    markNav("push");
    two.leave();
  }, [markNav, two]);

  const returnToStudioFromPair = useCallback(() => {
    markNav("push");
    two.leave();
    setTab("Trees");
    setOpen(true);
  }, [markNav, two]);

  const chooseTwoTrees = useCallback((side: 0 | 1, id: string) => {
    markNav("push");
    two.choose(side, id);
  }, [markNav, two]);

  const runTiming = useCallback(async () => {
    const stage = stageRef.current;
    if (stage === null) return;
    setMeasuring(true);
    setTiming(null);
    try {
      setTiming(await stage.timing());
    } catch (error) {
      setBuildError(String(error));
    } finally {
      setMeasuring(false);
    }
  }, []);

  const count = useMemo(() => exploring ? 0 : controls(params.preset).flatMap(g => g.controls)
    .filter(c => changed(c, params.family, params.preset)).length, [params, exploring]);
  const tree = useMemo(() => exploring || params.blend ? "Your mix" : find && !params.library && !count && isUnnamed(params) ? "Unnamed tree" : giftId ? gift?.name ?? "Gift tree"
    : params.library?.name ?? sourceTree(params)?.name, [params, exploring, giftId, gift, find, count]) ?? look.opened?.name ?? "Custom tree";
  // A tree whose shape was changed is the person's own, and so is a blend of more than one.
  const mixed = exploring ? new Set(explorer.ids.filter((_, i) => explorer.weights[i] > 0)) : null;
  const own = mixed ? !!explorer.params && mixed.size > 1 : count > 0;
  const cycle = useMemo(() => two.shown && cycleOf(presetOf(two.shown[0]), presetOf(two.shown[1])), [two.shown]);
  const draftName = exploring || giftId || !studio ? "" : draft.draft.common_name.trim();
  const subject = exploring ? JSON.stringify(explorer.ids)
    : JSON.stringify(find && !params.library && !giftId ? [find.key] : [tree, params.library?.id ?? giftId, lookBaselineRef.current?.name]);
  metaRef.current = { subject, exploring, draftName, lookName: look.opened?.name ?? "", custom: count > 0 };
  const pending = (params !== working && !refused) || two.status !== null || (env.pending && !isolated && !refused);
  const sceneChip = summary(env.environment);
  const age = params.family.age;
  const displayedAge = isolated || env.locked ? age : env.at?.at ?? age;
  // Schedule from the last completed year. Cleanup cancels even an in-flight
  // packet before it can replace the tree the user paused on.
  useEffect(() => {
    if (!continuing) return;
    if (pending) return;
    if (displayedAge >= LAST_YEAR || refused || fit.session || two.holding || exploring) {
      setContinuing(false);
      return;
    }
    let cancel: (() => void) | undefined;
    const timer = window.setTimeout(() => {
      const year = displayedAge + 1;
      const next = year === age ? params : { ...params, family: { ...params.family, age: year } };
      cancel = submit(next, "advance", isolated ? undefined : envRef.current?.scene({ kind: "grow" }));
    }, 500);
    return () => { window.clearTimeout(timer); cancel?.(); };
  }, [continuing, params, age, displayedAge, pending, refused, fit.session, two.holding, exploring, isolated, submit]);

  const pauseOnEdit = (target: EventTarget) => {
    if (continuing && target instanceof Element && target.closest(".age, [data-edits] button:not(.continue-growth), input, textarea, select, .motion button:not(.continue-growth)")) {
      setContinuing(false);
    }
  };
  const exportBusyReason = !ready
    ? "Starting renderer…"
    : two.asked !== null
      ? "Exit Two Trees to export a single tree."
      : measuring
        ? "Waiting for GPU timing measurement to finish."
        : growing
          ? "Waiting for growth playback to finish so the complete tree is exported."
          : refused
            ? "Current tree parameters were refused; restore or adjust them to export."
            : pending || snapshot === null
              ? "Waiting for the tree rebuild to finish."
              /* Export and the collider overlay rebuild the tree from its
                 parameters alone: neither is offered for a tree the scene
                 shaped or cut, or one looked at in an earlier year, whether
                 that is the tree asked for or the one still on the canvas
                 while its open-sky replacement is on the way. */
              : shaped || (!isolated && env.grown !== "")
                ? "Export and colliders take the tree alone: clear the scene's obstacles and cuts first."
                : "";
  const collidersBlockedReason = !exploring && view === "leaf"
    ? "Choose Whole or Bare to inspect colliders."
    : exportBusyReason;
  const colliders = useColliders(
    exportClientRef as RefObject<ExportWorkerClient>,
    stageRef,
    snapshot,
    collidersBlockedReason,
    exportOpen,
    !!first?.colliders,
    () => markNav("push"),
  );

  const routeWind = scene ? (scene.windStrength ?? 0) : pendingWindRef.current;
  const activeLookBaseline = !placed.library && lookName && lookBaselineRef.current?.name === lookName
    ? lookBaselineRef.current.params
    : null;
  const ownRoute = useMemo(() => routeFromStudioState({
    params: exploring ? { ...placed, seed: explorer.seed } : placed,
    tab,
    view,
    wind: routeWind,
    colliders: colliders.enabled,
    panelHidden: !open && tab !== "Trees" && tab !== "Blend",
    communityId: placed.library?.id ?? (gift || placedGift ? null : remoteId),
    giftId: placedGift,
    look: lookName,
    lookSpecies,
    baselineFamily: placedGift ? remote?.params.family : activeLookBaseline?.family,
    explorerIds: explorer.ids,
    explorerWeights: explorer.weights,
    twoTreesPair: two.asked,
  }), [placed, tab, view, routeWind, colliders.enabled, mobile, open, remoteId, remote, gift, placedGift, lookName, lookSpecies, activeLookBaseline, explorer.ids, explorer.weights, explorer.seed, exploring, two.asked]);

  // A find has its own address, until it is claimed and has the library's.
  const route = useMemo((): StudioRoute => studio || place === "find" && find && params.library ? ownRoute
    : routeOf({ catalogue: explore.catalogue, place, view: sheetView, find, asked }, params), [explore.catalogue, studio, place, sheetView, find, asked, ownRoute, params]);

  // A renderer keeps its carving across growth frames. Bind it only to
  // the submitted gift and release it before the next subject can draw.
  const activeGift = portraitFor(route, gift);
  const portrait = giftId && working === edited ? activeGift : undefined;
  useLayoutEffect(() => {
    const stage = stageRef.current;
    if (!ready || !stage || !portrait) return;
    try {
      const release = showCarving(stage, portrait);
      return () => { if (stageRef.current === stage) release(); };
    } catch (error) {
      setBuildError(String(error));
    }
  }, [ready, portrait]);

  const waitingForBaseline = asked !== null || route.mode === "tree" && ((!!remoteId && !remote) || Boolean(look.loading));

  const currentRouteUrl = useMemo(() => {
    const baseline = placed.library ? entryOf(placed) : placedGift ? remote?.params : activeLookBaseline;
    const base = baseline && { seed: baseline.seed, age: baseline.family.age };
    return encodeRoute(route, base ?? undefined);
    // baselineRev triggers recalculation when async library/look baseline arrives.
  }, [route, placed, placedGift, remote, activeLookBaseline, baselineRev]);
  const currentRouteUrlRef = useRef(currentRouteUrl);
  currentRouteUrlRef.current = currentRouteUrl;

  const displayTreeName = giftId ? tree : draftName
    ? (draftName === tree ? draftName : `${draftName} · from ${tree}`)
    : `${tree}${count ? ", changed" : ""}`;
  const breadcrumbs = useMemo(() => buildBreadcrumbs({ route, treeName: displayTreeName, blendNames: explorer.names }),
    [route, displayTreeName, explorer.names]);
  const routeTitle = useMemo(() => documentTitleForRoute(route, draftName || tree), [route, draftName, tree]);

  useEffect(() => {
    document.title = routeTitle;
    if (applyingPopstateRef.current) {
      applyingPopstateRef.current = false;
      navIntentRef.current = "replace";
      return;
    }
    if (waitingForBaseline) return;
    if (fit.away) {
      navIntentRef.current = "replace";
      return;
    }
    // The whole mix occupies one entry. Even a change to its lighting
    // leaves Back pointing at the person’s original tree.
    const mode = route.mode === "blend" && location.pathname === "/blend" ? "replace"
      : chosen.delete(placed) ? "push" : navIntentRef.current;
    if (seedEditingRef.current === placed && mode !== "push") {
      return;
    }
    seedEditingRef.current = null;
    navIntentRef.current = "replace";
    historySyncRef.current?.commit(currentRouteUrl, mode, visit.current);
  }, [currentRouteUrl, placed, routeTitle, popstateSeq, waitingForBaseline, fit.away, studio, find, explore.search, env.environment, env.at, scene]);

  useEffect(() => () => historySyncRef.current?.cancel(), []);

  useEffect(() => {
    const onPopState = (event: PopStateEvent) => {
      windTrack.stop();
      choose(null);
      explore.setSearch(event.state?.search ?? "");
      keys.current.open(null);
      if (!stageRef.current) pendingLight.current = event.state?.light;
      else if (event.state?.light) applyScene(event.state.light);
      historySyncRef.current?.cancel();
      seedEditingRef.current = null;
      applyingPopstateRef.current = true;
      setPopstateSeq(n => n + 1);
      const decoded = decodeRoute(window.location.pathname, window.location.search);
      setLinkError(decoded.warning);

      if (decoded.route.mode === "two-trees") {
        explore.leave(null);
        two.syncTo(decoded.route.pair);
        return;
      }

      if (two.asked !== null) two.leave();

      if (decoded.route.mode === "explore") {
        setOpen(false);
        const { key, seed, age } = decoded.route;
        const saved = event.state?.origin;
        if (saved?.kept && key === saved.key && !decoded.route.view) showFind(saved, { seed, age });
        else if (find && key === find.key && !decoded.route.view && !params.library) showFind(find, { seed, age });
        else explore.request(decoded.route);
        return;
      }
      explore.leave(event.state?.origin ?? null);
      // Panel changes keep Undo. Equal scenes on different trees (often
      // two empty clearings) do not share their edits.
      const remote = remoteKey(route);
      const sameTree = studio && route.mode === "tree" && decoded.route.mode === "tree"
        && find?.key === event.state?.origin?.key && remote === remoteKey(decoded.route)
        && (remote !== null || (route.presetId === decoded.route.presetId && route.look === decoded.route.look));
      const environment = event.state?.environment;
      if (!sameTree || !environment || JSON.stringify(environment) !== JSON.stringify(envRef.current?.environment)) {
        envRef.current?.restore(environment, event.state?.seek);
      }

      const nextWind = decoded.route.wind;
      pendingWindRef.current = nextWind;
      if (stageRef.current) {
        const curScene = stageRef.current.scene();
        if (Math.abs((curScene.windStrength ?? 0) - nextWind) > 1e-4) {
          const updated = { ...curScene, windStrength: nextWind };
          stageRef.current.setScene(updated);
          setScene(updated);
        }
      }

      setOpen(!decoded.route.panelHidden && decoded.route.mode === "tree" && decoded.route.tab !== "Trees");

      if (decoded.route.mode === "blend") {
        explorer.restore(decoded.route, event.state?.mix);
        colliders.setEnabled(decoded.route.colliders);
        setTab("Blend");
        return;
      }

      setTab(decoded.route.tab);
      setViewState(decoded.route.view);
      colliders.setEnabled(decoded.route.colliders);
      const explicit = { seed: decoded.hasExplicitSeed, age: decoded.hasExplicitAge };
      const targetId = remoteKey(decoded.route);
      if (targetId) {
        lookBaselineRef.current = null;
        pendingLookRequestRef.current = null;
        setLookName(null);
        setLookSpecies(null);
        setLookExplicitSeed(null);
        const held = fit.live().steps.find(step => step.params.library?.id === targetId)?.params;
        const planted = remoteBaselineRef.current?.id === targetId ? remoteBaselineRef.current.params : null;
        if (held || planted) {
          pendingRemoteRequestRef.current = null;
          setRemoteId(planted && targetId);
          const applied = applyBaselineRouteOverrides(planted ?? entryOf(held!), decoded.route, explicit);
          if (applied.warning) setLinkError(applied.warning);
          restoreLook(applied.params);
        } else {
          pendingRemoteRequestRef.current = { id: targetId, route: decoded.route, explicit };
          setRemoteId(targetId);
        }
      } else if (decoded.route.look) {
        const targetLook = decoded.route.look;
        const targetSpecies = decoded.route.lookSpecies;
        clearRemote();
        setLookName(targetLook);
        setLookSpecies(targetSpecies);
        setLookExplicitSeed(decoded.hasExplicitSeed ? decoded.route.seed : null);
        if (
          lookBaselineRef.current &&
          lookBaselineRef.current.name === targetLook &&
          lookBaselineRef.current.species === targetSpecies
        ) {
          pendingLookRequestRef.current = null;
          const applied = applyBaselineRouteOverrides(lookBaselineRef.current.params, decoded.route, explicit);
          if (applied.warning) setLinkError(applied.warning);
          restoreLook(applied.params);
        } else {
          lookBaselineRef.current = null;
          pendingLookRequestRef.current = { name: targetLook, route: decoded.route, explicit };
        }
      } else {
        clearRemote();
        lookBaselineRef.current = null;
        pendingLookRequestRef.current = null;
        setLookName(null);
        setLookSpecies(null);
        setLookExplicitSeed(null);
        restoreLook(event.state?.shaped ?? decoded.params);
      }
    };
    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, [clearRemote, colliders.setEnabled, explorer.restore, mobile, restoreLook, setParams, two.asked, two.leave, two.syncTo, find, params, studio, route, fit.session]);

  const handleBreadcrumb = useCallback((action: BreadcrumbAction) => {
    if (action.kind === "studio") {
      markNav("push");
      if (two.asked !== null) two.leave();
      setTab("Trees");
      setOpen(true);
      return;
    }
    if (action.kind === "trees-tab") {
      markNav("push");
      setTab("Trees");
      return;
    }
    if (action.kind === "preset") {
      markNav("push");
      if (two.asked !== null) two.leave();
      clearRemote();
      setLookName(null);
      setLookSpecies(null);
      setLookExplicitSeed(null);
      setLinkError(null);
      setTab("Trees");
      applyLook({ ...presetToParams(presetById(action.presetId)), seed: edited.seed });
    }
  }, [applyLook, clearRemote, edited.seed, markNav, two]);

  const flushShareUrl = useCallback(() => {
    if (seedEditingRef.current) {
      seedEditingRef.current = null;
      historySyncRef.current?.commit(currentRouteUrlRef.current, "replace", visit.current);
    }
    historySyncRef.current?.flush();
  }, []);
  // Beside a second tree the brush rests; the mode chosen for one tree is kept for the return.
  const pushing = pushState({ blending: exploring, view, pair: two.asked !== null, measuring, growing: !!growing,
    built: ready && !refused && !!stats });
  const poke = useLimbPoke(stageRef, pushing.unavailable, mobile && open, pushing.resting);
  const phone = usePhone(stageRef, { on: mobile, covers: two.shown === null, ready: stageActive && ready && place !== "sheet", panel: open && studio && two.shown === null, setPanel: setOpen,
    subject: two.shown ? "pair" : exploring ? "blend" : "tree", layout: `${two.shown} ${exploring} ${loadAttempt} ${place} ${find?.key}` });
  const keys = useRef(phone);
  keys.current = phone;
  useEffect(() => {
    if (!mobile && (!studio || exploring || two.asked)) keys.current.setHidden(false);
  }, [mobile, studio, exploring, two.asked]);
  useEffect(() => {
    const media = matchMedia("(max-width: 960px)");
    const resize = () => { setMobile(media.matches); if (media.matches) setOpen(false); };
    const toggle = (event: KeyboardEvent) => {
      if (document.querySelector("dialog[open],.gd.pair,.gd.finding,.gd.exploring")) return;
      if (event.repeat || event.altKey || event.ctrlKey || event.metaKey) return;
      if (event.target instanceof HTMLTextAreaElement) return;
      if (event.target instanceof HTMLInputElement && !["range", "checkbox"].includes(event.target.type)) return;
      const { on, hidden, sheet, setHidden, close } = keys.current;
      if (event.key.toLowerCase() === "h") on || hidden ? setHidden(!hidden) : setOpen(value => !value);
      if (event.key === "Escape" && !envRef.current?.escape() && !poke.escape()) sheet ? close() : setOpen(false);
    };
    media.addEventListener("change", resize);
    window.addEventListener("keydown", toggle);
    return () => {
      media.removeEventListener("change", resize);
      window.removeEventListener("keydown", toggle);
    };
  }, [poke.escape]);
  const showLibraryTree = (next: GrowerParams, take = applyLook) => {
    markNav("push");
    clearRemote();
    lookBaselineRef.current = null;
    pendingLookRequestRef.current = null;
    setLookName(null);
    setLookSpecies(null);
    setLookExplicitSeed(null);
    setLinkError(null);
    return take(next);
  };
  /* A find on the canvas, from the sheet, an address, the library or this device. */
  const showFind = (next: Find, at?: { seed: number | null; age: number | null }, replace = false) => {
    const seed = at?.seed ?? next.params.seed, age = at?.age ?? next.params.family.age;
    if (!showLibraryTree({ ...next.params, seed, family: { ...next.params.family, age } }))
      return explore.setTrouble("Disconnect AI Fit to open this tree.");
    setOpen(false);
    env.restore();
    keys.current.open(null);
    if (two.asked !== null) two.leave();
    if (replace) navIntentRef.current = "replace";
    setTab("Trees");
    setViewState("whole");
    setSeedText(String(seed));
    setPoster(undefined);
    explore.open(next);
  };
  /** To a sheet of the explorer: a step the browser's Back undoes. */
  const going = () => { markNav("push"); if (two.asked !== null) two.leave(); };
  const toSheet = () => { going(); phone.open(null); explore.toSheet(); };
  const toAll = () => { if (explore.catalogue || place !== "sheet" || sheetView.kind !== "all") { going(); explore.setSearch(""); explore.setCatalogue(undefined); explore.toAll(null); } };
  const showEntry = (next: GrowerParams) => {
    showFind(standing(null, next));
  };
  // The sheet draws on the pair's stage: its scene is put back before the next tree.
  const leavingPair = two.shown !== null && !two.holding;
  useEffect(() => { if (place === "sheet" && leavingPair) two.restored(); }, [place, leavingPair, two.restored]);
  useEffect(() => {
    if (!asked || asked.view) return;
    let live = true;
    findOf(asked.key!).then(next => { if (live) showFind(next, asked, true); }, (error: Error) => {
      if (!live) return;
      explore.toSheet();
      explore.setTrouble(error.message);
    });
    return () => { live = false; };
  }, [asked]);
  const sculpt = () => { explore.leave(); setLibrary(null); selectTab("Sculpt"); setOpen(true); };
  /* The library keeps the tree its parameters grow at its age under the open
     sky, so any other tree on the canvas is not offered as if it were that one. */
  const plain = exploring ? null : unchanged(params);
  // A find gone on from by hand, and still as it was found: claiming is the way to name it.
  const bare = !exploring && find !== null && isUnnamed(params) && sameKind(params, find.params)
    && !draft.draft.tags.includes(FIND);
  const hold: Hold | null = bare ? { say: "This tree is as you found it. Claim it, and it stands in the library as a find. Change it, and you can add it as a tree you made.",
    act: "Go and claim it", run: () => { setLibrary(null); showFind(find, { seed: params.seed, age: params.family.age }); } }
    : exploring && !explorer.params ? { say: "Your blend is not ready yet. Close this, wait until it stands, then add it." }
    : mixed?.size === 1 ? { say: `This blend is all ${explorer.names[explorer.weights.findIndex(w => w > 0)]} so far. Close this and mix in another tree, and it becomes yours.` }
    : plain ? { say: plain, act: "Change its shape", run: sculpt }
    : isolated || env.grown === "" ? null
    : { say: `What stands here is pruned, grew around obstacles or is from an earlier year. The library keeps the tree itself, as it grows under the open sky at ${age} years.`,
      act: "Remove cuts and obstacles", run: env.clear };
  const issue = !ready && webGpuIssue(buildError);
  const linkAlerts = <>
    {route.mode === "tree" && route.giftId && <meta name="robots" content="noindex, nofollow" />}
    {look.error && <div role="alert" className="glass">{look.error}
      <button onClick={look.dismiss}>Dismiss</button>
    </div>}
    {linkError && <div role="alert" className="glass">
      {linkError.startsWith("Stale tree · ") ? <>
        Stale tree · {linkError.startsWith("Stale tree · invalid input: age =")
          ? "The saved age is invalid." : "This saved tree can no longer grow."} Choose another tree in the library.
      </> : "This link could not open as saved."}
      {!issue && " Showing the default tree."}
      <button onClick={() => setLinkError(null)}>Dismiss</button>
    </div>}
  </>;
  const [tools, setTools] = useState<HTMLDivElement | null>(null);
  const lastWork = useLastWork(place !== "sheet" && !exploring && !two.asked && !giftId && !waitingForBaseline
    && params === drawn && !refused && !env.pending ? params : null, find, scene, env.environment);
  const enterStudio = () => {
    if (place === "sheet" || two.asked || exploring) {
      const last = lastWork();
      if (!showLibraryTree(last.params)) return;
      going();
      env.restore(last.environment);
      if (!stageRef.current) pendingLight.current = last.light;
      else if (last.light) applyScene(last.light);
      setPoster(last.picture);
      explore.leave(last.origin);
      setViewState("whole");
      setSeedText(String(last.params.seed));
    } else if (!studio) explore.leave();
    phone.open(null);
    phone.setHidden(false);
    setTab("Sculpt");
    setOpen(true);
  };
  const [trail] = explore.trail;
  const actions = place === "sheet" || issue || asked || phone.hidden || two.asked || trail ? undefined :
    <button className="tree-actions" aria-label="Tree actions" aria-expanded={phone.sheet === "menu"} data-opens="menu"
      onClick={() => phone.sheet === "menu" ? phone.close() : phone.open("menu")}>
      <span>Tree actions</span>•••
    </button>;
  const bar = <Header current={place === "sheet" ? "Explore" : "Studio"}
    studio={enterStudio} explore={place === "sheet" ? toAll : toSheet} actions={actions}>
    {place === "sheet" && explore.kept.length > 0 && <button onClick={() => explore.showKept(true)}>Kept {explore.kept.length}</button>}
  </Header>;
  if (lost) return <Recovery place="trees" lost start={() => {
    setDrawn(null);
    setStats(null);
    setBuildError(null);
  }}/>;
  if (issue && place === "known") return <div className="over-bar">{bar}<WebGpuCard issue={issue}>{linkAlerts}</WebGpuCard></div>;

  const stage = stageRef.current;
  const paired = two.shown !== null && stage !== null;
  const openScene = () => {
    selectTab("Scene");
    env.setMode("environment");
    setOpen(true);
  };
  const carvingChip = activeGift && <button className="env-chip" disabled={!portrait || !stage}
    onClick={() => {
      const canvas = canvasRef.current;
      if (!stage || !canvas) return;
      if (mobile) phone.close();
      if (view === "leaf") {
        stage.setView("whole");
        setView("whole");
      }
      focusCarving(stage, activeGift.carving, canvas.height > canvas.width);
    }}>View carving</button>;
  const chip = sceneChip && <button className="env-chip" title="Open the scene's obstacles and pruning" onClick={openScene}>{sceneChip}</button>;
  const doing = refused ? "Build refused" : !ready ? "Starting renderer…" :
    two.status ?? (pending || !stats ? "Growing…" : preparing ? "Preparing the picture…" : inspection.frozen ? mobile ? "LOD frozen" : "LOD frozen · L to resume" : null);
  const links = <>
    {!two.shown && <ShareButton onBeforeCopy={flushShareUrl}/>}
    <div className="tree-tools" ref={setTools}/>
    {explore.kept.length > 0 && <button onClick={() => { phone.open(null); explore.showKept(true); }}>Kept {explore.kept.length}</button>}
    {(mobile || studio && !exploring) &&
      <button onClick={() => { phone.close(); phone.setHidden(true); }}>Hide controls</button>}
    <button onClick={() => { phone.open(null); setLibrary("browse"); }}>Browse Library</button>
    <button className="add-open" disabled={two.asked !== null} onClick={() => { phone.open(null); setLibrary("add"); }}>Add to library</button>
    <button className="pair-open" title="Telperion and Laurelin together, their light cycle playing"
      disabled={!ready || two.asked !== null || measuring || refused} onClick={() => { phone.open(null); explore.leave(); enterTwoTrees(); }}>
      {two.status ? <>Growing<span className="extra"> the Two Trees</span>…</> : "Two Trees"}</button>
    <button className="export-open" title="Export the current tree as a glTF 2.0 binary (.glb)"
      disabled={!!exportBusyReason}
      onClick={event => { event.currentTarget.focus(); setExportOpen(true); }}>
      <Icon name="download"/><span>Export .glb</span>
    </button>
  </>;
  const stuck = <button className="stuck" onClick={() => { phone.open(null); setReporting(true); }}>Can’t get the tree you want? <b>Tell us</b></button>;
  const credit = <a className="credit" href="https://killenberger.com" target="_blank" rel="noopener noreferrer">
    Built by Daniel Killenberger <span aria-hidden="true">↗</span>
  </a>;
  const environmentBar = tab === "Scene" && env.mode === "environment" && <EnvironmentBar env={env} age={age}
    expand={mobile && !open ? () => setOpen(true) : null}/>;
  const rigs = <LightingRigSwitcher scene={scene} change={changeScene} disabled={!ready || two.asked !== null}/>;
  const sendGust = () => {
    if (!stage || two.asked) return;
    stage.addWindEmitter(0, 0, 16, 2);
    setWindField(true);
    windTrack.gust();
  };
  const stageControls: StageControls = {
    age: displayedAge, setAge, seed: seedText, setSeed: commitSeed, commitSeed: finalizeSeed, reroll,
    view, setView, frame: () => stageRef.current?.frame(),
    scene, wind: windStrength => changeScene({ windStrength }, true),
    track: windTrack, gust: sendGust,
    blow: points => { if (stage && scene && !two.asked) windTrack.play(stage, scene, points); },
    busy: !ready || pending || refused || env.locked,
    continuing, toggleGrowth: () => setContinuing(value => !value),
    canContinue: !fit.session && !growing && displayedAge < LAST_YEAR,
    play: kind => {
      if (!isolated && env.at) {
        if (displayedAge !== age) setAge(displayedAge);
        env.play(kind);
      } else submit(params, kind, isolated ? undefined : env.scene({ kind }));
    },
    marks: env.environment.cuts.map(cut => ({ year: cut.year, label: `Cut at year ${cut.year}`, open: () => {
      selectTab("Scene");
      setOpen(true);
      env.show(cut);
    } })),
    progress: growing ?? (view === "leaf" && !stats?.foliageInstances ? "No foliage at this age" : null),
  };
  const startMix = (first: Species, second: Species, seed: number) => {
    flushShareUrl();
    going();
    phone.open(null);
    explore.leave(null);
    setOpen(false);
    setTab("Blend");
    explorer.startWith(first, second, seed);
  };
  const mixThis = () => {
    const first = ingredient(displayedAge === age ? params : { ...params, family: { ...params.family, age: displayedAge } }, find);
    choose({
      title: "Mix " + first.name + " with…", family: first.family, exclude: [first.id],
      pick: second => startMix(first, second, params.seed),
    });
  };
  const leaveMix = () => {
    if (explorer.visit.back) { flushShareUrl(); history.back(); return; }
    const first = explorer.trees[0];
    if (first) {
      const next = { family: first.family, seed: explorer.seed, preset: first.family };
      showLibraryTree(next, restoreLook);
      setTab("Trees");
    } else enterStudio();
  };
  const keepMix = () => {
    if (!explorer.params || transfer({ ...explorer, params: explorer.params }, setParams) === false) return;
    markNav("push");
    clearRemote();
    lookBaselineRef.current = null;
    pendingLookRequestRef.current = null;
    setLookName(null);
    setLookSpecies(null);
    setLookExplicitSeed(null);
    setTab("Sculpt");
    setOpen(!mobile);
    env.restore();
    setViewState("whole");
  };
  const shape = () => {
    if (studio && open) { phone.open(null); setOpen(false); return; }
    phone.open(null);
    if (!studio) explore.leave();
    if (tab === "Trees") setTab("Sculpt");
    setOpen(true);
  };
  const neighbours = async () => {
    const of = standing(null, params);
    if (stage && phone.root.current) of.picture = await photograph(stage, phone.root.current).catch(() => undefined);
    if (currentRouteUrlRef.current !== currentRouteUrl) return;
    going();
    if (of.picture) rememberPicture(params, of.picture);
    explore.like(of, [], sheetView);
  };
  const classes = ["gd", mobile && "phone", phone.hidden && "clear", paired && "pair", !studio && "finding",
    !paired && studio && open && "open", !paired && exploring && "exploring"].filter(Boolean).join(" ");
  return <div className="over-bar">{bar}<main ref={phone.root} onPointerDownCapture={e => pauseOnEdit(e.target)} onFocusCapture={e => pauseOnEdit(e.target)}
    onChangeCapture={e => pauseOnEdit(e.target)} className={classes}>
    {!paired && phone.hidden && <button className="glass restore" onClick={() => phone.setHidden(false)}>Show controls</button>}
    <div className="stage-window"><canvas data-built={params === working && !!stats && !refused}
      data-revision={snapshot?.revision} data-foliage={stats?.foliageInstances}
      className={refused ? "gd-canvas gd-refused" : poke.enabled ? "gd-canvas pushing" : "gd-canvas"} ref={canvasRef}
      aria-label={`Tree preview. Drag to ${poke.enabled ? "push branches" : "orbit"}, shift-drag to pan, scroll to zoom.`}/></div>
    <Screens tools={!paired && !exploring && !giftId ? tools : null} closeMenu={() => phone.open(null)} panel={open} failed={!!buildError || refused} explore={explore} phone={mobile} params={params} standing={!!stats && params === drawn && !refused} doing={doing}
      height={stats?.height ?? null} buildMs={stats?.buildMs ?? 0} stage={() => stageRef.current} canvas={() => canvasRef.current}
      mix={mixThis} pair={(a,b) => startMix(ingredient(a.params,a), ingredient(b.params,b), a.params.seed)}
      show={(next, beside, at) => showFind(next, at, beside)} toSheet={toSheet} going={going}
      adopt={next => { markNav("push"); applyLook(next); }} browse={() => setLibrary("found")}
      still={!!issue}/>
    {choice && <MixChooser choice={choice} trees={explorer.species} kept={explore.kept} close={() => choose(null)}/>}
    {place !== "sheet" && !paired && <LimbPoke tool={poke} apart/>}
    {studio && !paired && <>
      {!buildError && (poster ? <Opening src={poster} gone={!!drawn}/>
        : !drawn && <div className="starting" role="status"><Icon name="grow"/>Growing your tree…</div>)}

      <div className="studio-top" data-covers>
        <div className="workspace-title" data-covers>
          <div><h2>{draftName || giftId ? displayTreeName : tree}</h2>
            <span role="status">{doing ?? sizeOf(displayedAge, stats?.height)}</span>
          </div>
          {!exploring && params.blend && <details className="mix-source">
            <summary>Mixed from {params.blend.replace(/^Blended from /, "").replace(/ [\d.]+%/g, "").replaceAll(" & ", " and ")}</summary>
            <p>{params.blend}</p>
          </details>}
          {exploring ? <button className="glass leave-mix" onClick={leaveMix}><Icon name="back"/>Leave mix</button>
            : <>{carvingChip}{chip}
              <button className="glass mix-open" disabled={params !== drawn || refused} onClick={mixThis}><Icon name="mix"/>Mix</button></>}
          {!exploring && !giftId && <button className="glass more-like" disabled={params !== drawn || refused} onClick={() => void neighbours()} aria-label="More like this"><Icon name="like"/>{mobile ? "Similar" : "More like this"}</button>}
        </div>
        {environmentBar}
      </div>
    </>}
    {paired && (mobile ? <PairTop phone={phone} two={two} frozen={inspection.frozen} onLeave={() => { phone.open(null); leaveTwoTrees(); }}/>
      : <PairBar two={two} frozen={inspection.frozen} stage={stage} onLeave={leaveTwoTrees} onStudio={returnToStudioFromPair} onChoose={chooseTwoTrees} onBeforeCopy={flushShareUrl}/>)}
    <ExportDialog
      open={exportOpen && !paired}
      onClose={() => setExportOpen(false)}
      clientRef={exportClientRef as RefObject<ExportWorkerClient>}
      snapshot={snapshot}
      busyReason={exportBusyReason}
    />
    <LibraryDialog mode={library} open={setLibrary} close={closeLibrary} params={params} citations={fit.citations} draft={draft}
      ask={publishAsk} blend={exploring ? explorer.names : null} hold={hold}
      session={fitting} make={own ? () => setLibrary("add") : sculpt}
      report={() => { setLibrary(null); setReporting(true); }} explore={toAll}
      select={next => {
        showEntry(next);
        if (mobile) setOpen(false);
      }}
      keep={next => {
        if (fitting) return;
        if (exploring) setTab("Trees");
        showLibraryTree(next);
      }}/>
    {/* A blend still waiting for the core has no tree to report: the dialog opens with it. */}
    <ReportDialog open={reporting && !waitingForCore} close={closeReport} seen={{
      params: displayedAge === params.family.age ? params : { ...params, family: { ...params.family, age: displayedAge } },
      blend: exploring && explorer.params ? { ids: explorer.ids, weights: explorer.weights, says: mixture(explorer) } : null,
      scene: isolated ? null : sceneChip, version: __TELPERION_BUILD__,
    }}/>
    <aside className="glass" id="drawer" hidden={!open || paired || !studio} aria-label="Tree tools" tabIndex={-1}
      data-covers data-pulls>
      <SheetHead title="Shape" onClose={() => setOpen(false)}/>
      <div ref={setHandBack} className="hand-back"/>
      <select className="task" aria-label="What to edit" value={tab} title={tabCues[tab]}
        onChange={e => e.target.value === "Blend" ? mixThis() : selectTab(e.target.value as StudioTab)}>
        <optgroup label="Shape this tree">
          <option value="Sculpt">Crown, trunk and leaves</option>
          <option value="All Traits">All parameters</option>
          <option value="Scene">Light and surroundings</option>
        </optgroup>
        <optgroup label="Start a variation">
          <option value="Trees">Choose a tree</option>
          <option value="Blend">Mix trees</option>
          <option value="AI Fit">AI Fit</option>
        </optgroup>
      </select>
      <div className="scroll" hidden={tab !== "AI Fit"}><Fit fit={fit} studio={{
        handBack, selectTab, view, setView, stage: () => stageRef.current, scene: () => stageRef.current?.scene() ?? null, setScene: applyScene,
        draft, human: humanCheck, occupied: two.asked !== null || !studio,
        choose: tree => { chosen.add(tree); }, live: setLive,
        // The AI's tree is the one to add, so a blend makes room for it.
        openPublish: () => { if (exploring) selectTab("AI Fit"); setPublishAsk(n => n + 1); setLibrary("add"); },
      }}/></div>
      <div className="scroll" key={tab} hidden={tab === "AI Fit"}>
        {tab === "Trees" && (!onPhone || open && !paired && studio) && <Trees state={look} params={params} apply={next => {
          markNav("push");
          clearRemote();
          if (!look.opened || showing(look.opened, next) === null) {
            lookBaselineRef.current = null;
            pendingLookRequestRef.current = null;
            setLookName(null);
            setLookSpecies(null);
            setLookExplicitSeed(null);
          }
          applyLook(next);
        }} select={loadPreset} count={count} shareUrl={() => {
          flushShareUrl();
          return new URL(currentRouteUrl, window.location.origin).href;
        }}
          library={<LibraryCard params={params} open={setLibrary} add={mobile}/>}/>}
        {tab === "Sculpt" && <Studio params={params} setParams={setParams}/>}
        {tab === "All Traits" && <>
          <div className="panel-head"><h2>All Traits</h2></div>
          <Dials params={params} setParams={setParams}/>
        </>}
        {tab === "Scene" && <SceneSwitch env={env}/>}
        {tab === "Scene" && env.mode === "environment" && <Environment env={env} age={age} busy={!ready || pending || refused}/>}
        {tab === "Scene" && env.mode === "lighting" && <InspectLod {...inspection}/>}
        {tab === "Scene" && env.mode === "lighting" && (scene ? <Lighting
          scene={scene} change={changeScene}
          wind={stage && !two.asked ? {
            enabled: windField,
            toggle: () => {
              stage.setWindField(!windField);
              setWindField(!windField);
            },
            gust: sendGust,
          } : undefined}
        /> : <div className="panel-empty">
          <h2>Lighting rig</h2>
          <p>Lighting and atmosphere controls appear once the WebGPU stage is ready.</p>
        </div>)}
        <div className="panel-diagnostics" hidden={tab !== "Scene" || env.mode !== "lighting"}>
          <h3 className="panel-kicker">Diagnostics</h3>
          <Telemetry stats={frameStats} timing={timing} measuring={measuring} run={runTiming}/>
        </div>
      </div>
      {stuck}
    </aside>
    {place === "sheet" || issue || asked || trail ? null : paired ? <LightCycle stage={stage} listen={timeRef} cycle={cycle} phone={mobile
      ? { at: phone, two, onChoose: chooseTwoTrees, onStudio: returnToStudioFromPair, onBeforeCopy: flushShareUrl } : undefined}/>
      : !(mobile && open && studio) && <PhoneStudio editing={studio && open} phone={phone} stage={stageControls} closer={() => stage?.zoom(-6)}
        blend={exploring ? <Explorer model={explorer} ready={params === drawn} choose={choose}
          heavy={onPhone && (stats?.foliageInstances ?? 0) >= HEAVY_CROWN}/> : null}
        keep={exploring ? <button className="accent keep-mix" disabled={!explorer.params || refused} onClick={keepMix}>Keep this tree</button> : null}
        light={rigs} push={<PokeModes tool={poke}/>} pushing={poke.enabled}
        colliders={<CollidersControl tool={colliders}/>} inspecting={colliders.enabled} edit={shape}
        menu={<>
          {exploring && <Breadcrumbs items={breadcrumbs} onAction={action => { phone.open(null); handleBreadcrumb(action); }}/>}
          <nav aria-label="More of Telperion">{links}{mobile && <ReadingLinks/>}</nav>
          {!open && stuck}
          {credit}
        </>}/>}
    <div className="errors">
      {linkAlerts}
      {fit.error && tab !== "AI Fit" && <div role="alert" className="glass">{fit.error}
        <button onClick={() => fit.setError("")}>Dismiss</button></div>}
      {sceneError && <div role="alert" className="glass">{sceneError}
        <button onClick={() => setSceneError(null)}>Dismiss</button>
      </div>}
      {buildError && !issue && <div role="alert" className="glass">This tree could not grow. Try another age or restore the previous tree.
        {refused && <button className="accent" onClick={() => {
          if (exploring) setTab("Sculpt");
          applyLook({ ...restore });
          setBuildError(null);
          setRefused(false);
          setLoadAttempt(n => n + 1);
        }}>Restore {restore.family.age}y tree</button>}
        <button onClick={() => setLoadAttempt(n => n + 1)}>Retry build</button>
      </div>}
    </div>
  </main></div>;
}
