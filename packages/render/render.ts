import { WebRenderer, WebWoodPicker, type WebGrowth } from "./render/telperion_render.js";
import { loadModule } from "./module";
import { packContacts, type Contact } from "./contact";
import type { CutOutcome, CutRegion, EnvironmentPick, Obstacle, Preview, Ray, WoodHit } from "./environment";
import type { Family } from "telperion/presets";
import { wire } from "telperion/internal/wire";

/* ------------------------------------------------------------------ *
 * THE RENDERER, AS A PAGE HOLDS IT
 *
 * The Rust renderer draws the canvas, one tree or two side by side;
 * this owns the two things that
 * are the page's own business and not the renderer's - how many
 * device pixels the canvas is asked for, and when that number
 * changes. Everything else is a call straight through.
 *
 * No geometry crosses this boundary. A family goes in as the one wire
 * text every entry hands the cores (`wire`), and counts come back as text; the tree itself is generated and uploaded
 * inside the module's own memory, so there is no view over wasm memory
 * here to detach when that memory grows.
 * ------------------------------------------------------------------ */

/** The cap the clay room has always drawn at. Above two device pixels
 *  per CSS pixel the fill cost doubles again for a difference the owner
 *  cannot see on a tree in flat clay. */
const MAX_PIXEL_RATIO = 2;

/** Metres, Y up, right-handed - the renderer's own frame. */
export type Point = readonly [number, number, number];

export { packContacts, type Contact } from "./contact";

/** What went up. The wood goes up as its curve, which the device surfaces
 *  at the screen's error; no CPU wood surface is built to count (fn-351). */
export interface Submitted {
  foliageInstances: number;
  floretInstances: number;
  bounds: { min: Point; max: Point };
  /** How tall it stands, in metres; a stump is as tall as it was cut. */
  height: number;
}

/** What went up of a pair: the first tree, on the left, and the second. */
export interface PairSubmitted {
  first: Submitted;
  second: Submitted;
}

/** Packed rest-space collision capsules uploaded to the renderer overlay. */
export interface ColliderOverlayData {
  /** 7 floats per capsule: ax, ay, az, bx, by, bz, radius (metres, Y-up). */
  geometry: Float32Array;
  /** Per-capsule curve run indices for wind limb tracking. */
  runs: Uint32Array;
}

/** Renderer-reported overlay resource and draw instrumentation (R4). */
export interface ColliderOverlayStats {
  active: boolean;
  allocated: boolean;
  count: number;
  allocations: number;
  draws: number;
}

export interface FrameStats {
  drawCalls: number;
  /** The room's and the leaves' triangles: the wood's are the device's own
   *  count, which `woodCounted: false` marks as left out (fn-208). */
  triangles: number;
  woodCounted: boolean;
  instances: number;
}

export interface Pose {
  position: Point;
  target: Point;
}

/** The timing session's record, as the Rust report writes it, field for
 *  field. The GPU percentiles exist only on a valid verdict, so nothing
 *  in an invalid record can be read as a number that passed. The wall
 *  clock is the page's own and not the GPU's, so an orbit reports it even
 *  where there was no GPU clock to read. */
export interface TimingReport {
  adapter: string;
  driver: string;
  backend: string;
  conditioning: number;
  warmup: number;
  measured: number;
  samples: number;
  multisample: number;
  caster_triangles: number;
  caster_instances: number;
  verdict: "valid" | "unavailable" | "disjoint" | "contended";
  reason?: string;
  p50_ms?: number;
  p95_ms?: number;
  /** The selection compute pass that decides what the vegetation pass draws. */
  selection_p50_ms?: number;
  selection_p95_ms?: number;
  shadow_p50_ms?: number;
  shadow_p95_ms?: number;
  /** Measured frames that reused the sun's map: each costs zero in the
   *  shadow numbers above rather than going unmeasured (fn-246). */
  shadow_cached?: number;
  /** Three passes added frame by frame and then ranked: a frame's own cost. */
  total_p50_ms?: number;
  total_p95_ms?: number;
  /** What each level drew, coarsest first, and last the bucket of leaves
   *  no level drew - which approximated nothing, so it has no deviation.
   *  Read back only where a session can read the counters. */
  levels?: { deviation_m: number | null; instances_p50: number }[];
  /** Frame to frame on the page's own animation clock, over an orbit. */
  wall_frames?: number;
  wall_p50_ms?: number;
  wall_p95_ms?: number;
  wall_max_ms?: number;
}

export type DiagnosticMode = "off" | "lod-tier" | "foliage-level" | "wind-activity";
export type View = "whole" | "bare" | "leaf" | "clay";

/** The sun, the sky and the ground, as the renderer states them. The row is
 *  defined in Rust and read back out of the renderer, so nothing on this side
 *  keeps a second copy of its fields or of their default values: a field the
 *  row grows appears in the panel with no line here. */
export type SceneRow = Record<string, number>;

/** Devices created minus devices disposed, on the window, for the soak
 *  test to read. React's development double-mount builds one renderer
 *  and disposes it before the live one, so "one canvas, one device" is
 *  a claim only a counter that survives both mounts can check. */
declare global {
  interface Window {
    telperionLiveDevices?: number;
  }
}

function countDevice(step: 1 | -1): void {
  window.telperionLiveDevices = (window.telperionLiveDevices ?? 0) + step;
}

/** A tree growing on the CPU, on the page's thread (fn-270 R6, R7;
 *  fn-353): begun for its family's age, grown on to any age within it,
 *  and drawn at any age in its last year. Each call runs to its end
 *  before it returns; the tree on the canvas stays until a draw replaces
 *  it. */
export interface Growth {
  /** The whole age the tree is seen at as it stands. */
  committed(): number;
  /** The most years it grows: the family's age. */
  horizon(): number;
  /** Grows on to the tree that stands at `age` and returns its whole age.
   *  A year is grown when its buds open: until then last summer's tree
   *  stands. An age past the horizon, a year or more back, or not finite throws by name
   *  before anything moves; a failure spends the tree. */
  growTo(age: number): number;
  /** Puts the tree as it stands at `at` (full four-season phenology), which
   *  it has not grown past, on the canvas in place of the tree there. Over a pair it
   *  is the way back, as `setTree` is. */
  draw(at: number): Submitted;
  /** Puts the tree drawn at `at` for continuous multi-year `grow in`
   *  time-lapse (smooth shoot elongation with steady foliage, no blinking). */
  drawUnfolding?(at: number): Submitted;
  /** Replaces the obstacles standing in the tree's light from the next
   *  year on. Throws by name for a shape the module does not know; one
   *  around the tree's base fails the next `growTo`. */
  setObstacles(obstacles: readonly Obstacle[]): void;
  /** Removes the wood inside `region` from the last year grown, in its
   *  summer pose, and returns what went: zeros where it met no wood.
   *  Throws the core's words for a cut that leaves no tree. */
  cut(region: CutRegion): CutOutcome;
  /** The living summer wood a ray meets first, widened by `tolerance`
   *  metres a metre, or null. */
  pickWood(ray: Ray, tolerance: number): WoodHit | null;
  /** Lets the growth state go. */
  dispose(): void;
}

/** Synchronous main-thread pruning ray-picker hydrated from a worker `WPK1` snapshot. */
export interface WoodPicker {
  pickWood(ray: Ray, tolerance: number): WoodHit | null;
  dispose(): void;
}

/** Hydrates a synchronous `WoodPicker` from `WPK1` bytes transferred by the growth worker. */
export function createWoodPicker(bytes: Uint8Array): WoodPicker {
  const handle = WebWoodPicker.fromBytes(bytes);
  let disposed = false;
  return {
    pickWood: ({ origin, direction }, tolerance) => {
      if (disposed) return null;
      return JSON.parse(
        handle.pickWood(origin[0], origin[1], origin[2], direction[0], direction[1], direction[2], tolerance),
      ) as WoodHit | null;
    },
    dispose: () => {
      if (disposed) return;
      disposed = true;
      handle.free();
    },
  };
}

/** One canvas drawn by the Rust renderer, sized to the display and
 *  disposed with the page element it belongs to. */
export interface Renderer {
  /** One tree on the canvas. Over a pair it lets the second tree go and
   *  hands the light's time back to the page's clock. */
  setTree(family: Family): Submitted;
  /** Compiles in the background what this family's tree will be drawn
   *  through, while it still grows. Changes nothing on the canvas. */
  expect(family: Family): void;
  /** Uploads a pre-packed `STP1` Studio worker packet without running CPU
   *  growth, mass grid binning, or wind spatial mapping on the render thread. */
  submitStudio(family: Family, packet: Uint8Array): Submitted;
  setTrunkCarving: WebRenderer["setTrunkCarving"];
  clearTrunkCarving(): void;
  trunkAt(height: number): { x: number; z: number; radius: number } | null;
  /** Two trees side by side on this canvas and device, the first on the
   *  left, each lighting the other. Throws the generator's or the
   *  renderer's words for either family, and what was on the canvas stays.
   *  Views other than whole, contacts and timing belong to one tree and
   *  throw while a pair is up; a growth's draw puts its one tree back. */
  setPair(first: Family, second: Family): PairSubmitted;
  /** Holds the light's and the dew's time at `seconds` on every tree up,
   *  whatever the wind does, until another is stated. Throws for a time
   *  that is not finite. */
  setTime(seconds: number): void;
  /** Hands the light's time back to the page's own clock. */
  useAutomaticTime(): void;
  /** The family's tree before its first year, growing on the CPU
   *  (`Growth`). Throws the core's words for a family it cannot grow. */
  beginGrowth(family: Family): Growth;
  setLodFrozen(frozen: boolean): void;
  setDiagnosticMode(mode: DiagnosticMode): void;
  setView(view: View): void;
  /** Whether the 1.75 m scale figure is drawn beside the single tree. */
  figure(): boolean;
  /** Shows or hides the 1.75 m scale figure beside the single tree. */
  setFigure(visible: boolean): void;
  /** The sun, sky and ground the next frame is drawn under. */
  scene(): SceneRow;
  /** Stands the sun somewhere else, on top of the row already set. Throws the
   *  renderer's own words for a value it will not have, and the sky the
   *  renderer is drawing under stays exactly where it was. */
  setScene(row: SceneRow): void;
  /** Toggle spatial wind independently of ambient strength. */
  setWindField(enabled: boolean): void;
  /** Enable the field and send a three-second gust at world (x, z), radius in metres. */
  addWindEmitter(x: number, z: number, radius: number, strength: number): void;
  /** Replaces the spheres pressing on the tree, in its own space; the limbs
   *  bend away and spring back once released, and `frame` keeps drawing
   *  until they settle. Throws the renderer's words for an invalid contact,
   *  keeping the contacts already held. */
  setContacts(contacts: readonly Contact[]): void;
  /** Shows Studio's obstacles and cuts over the single tree, or nothing
   *  for null. Throws by name for a shape the module does not know,
   *  keeping the preview already up. */
  setEnvironmentPreview(preview: Preview | null): void;
  /** The ray from the eye through a point of the canvas, -1 to 1 with +Y
   *  up, by the camera the next frame is drawn from. */
  worldRay(ndcX: number, ndcY: number): Ray;
  /** The previewed obstacle under that point of the canvas, or null. */
  pickEnvironment(ndcX: number, ndcY: number): EnvironmentPick | null;
  /** Updates or clears the wireframe collision capsule overlay on the solo tree. */
  setColliders?(colliders: ColliderOverlayData | null): void;
  /** Returns overlay allocation and draw counts (for dormant verification). */
  colliderOverlayStats?(): ColliderOverlayStats;
  /** Puts the camera at the judging pose for what is on the canvas, and
   *  reports where that left it. Null before a tree has been submitted. */
  hero(): Pose | null;
  setCamera(pose: Pose): void;
  /** Forces the next `frame()` call to redraw even on an idle canvas. */
  requestRedraw(): void;
  /** Whether the last `frame()` call drew a complete frame into the canvas. */
  drewFrame(): boolean;
  /** Whether the last `frame()` call still waited for the programs its picture
   *  is drawn through; until they are there the canvas keeps the last one. */
  preparing(): boolean;
  /** Draws when needed and returns true if another animation frame should be
   *  scheduled (active wind or a pending redraw), or false once settled. */
  frame(): boolean;
  stats(): FrameStats;
  timing(): Promise<TimingReport>;
  /** The same session while the camera makes one full turn about the pose
   *  it stands at, ending with ten seconds of frames drawn the way this
   *  loop draws them - which is where the record's wall numbers come from. */
  orbit(): Promise<TimingReport>;
  dispose(): void;
}

/** Loads the module once per page and puts a renderer on this canvas. The
 *  browser compiles what a picture is drawn through once `frame` asks for
 *  it; `preparing` says that one still waits, and `frame` throws a refused
 *  program or a lost device by name. Rejects with the renderer's own words
 *  when there is no WebGPU, only a software adapter, or no device. */
export async function createRenderer(
  canvas: HTMLCanvasElement,
  onResize?: () => void,
): Promise<Renderer> {
  await loadModule();

  /* Writing a canvas's size clears its picture even at the same value, and
     the renderer redraws only on a change (fn-246), so an unchanged size is
     never written. */
  const resize = (): void => {
    const ratio = Math.min(window.devicePixelRatio, MAX_PIXEL_RATIO);
    const width = Math.max(1, Math.round((canvas.clientWidth || 1) * ratio));
    const height = Math.max(1, Math.round((canvas.clientHeight || 1) * ratio));
    if (canvas.width !== width) canvas.width = width;
    if (canvas.height !== height) canvas.height = height;
  };
  resize();

  const renderer = (await WebRenderer.create(canvas)) as WebRenderer;
  countDevice(1);
  let disposed = false;

  const observer = new ResizeObserver(() => {
    if (disposed) return;
    resize();
    renderer.resize(canvas.width, canvas.height);
    onResize?.();
  });
  observer.observe(canvas);

  return {
    setTree: (family) => JSON.parse(renderer.setTree(wire(family))) as Submitted,
    expect: (family) => renderer.expect(wire(family)),
    submitStudio: (family, packet) =>
      JSON.parse(renderer.submitStudio(wire(family), packet)) as Submitted,
    setTrunkCarving: (...args) => renderer.setTrunkCarving(...args),
    clearTrunkCarving: () => renderer.clearTrunkCarving(),
    trunkAt: height => JSON.parse(renderer.trunkAt(height)),
    setPair: (first, second) => JSON.parse(renderer.setPair(wire(first), wire(second))) as PairSubmitted,
    setTime: (seconds) => renderer.setTime(seconds),
    useAutomaticTime: () => renderer.useAutomaticTime(),
    beginGrowth: (family) => {
      const handle: WebGrowth = renderer.beginGrowth(wire(family));
      return {
        committed: () => handle.committed(),
        horizon: () => handle.horizon(),
        growTo: (age) => renderer.growTo(handle, age),
        draw: (at) => JSON.parse(renderer.drawGrowth(handle, at)) as Submitted,
        drawUnfolding: (at) => JSON.parse(
          (renderer as unknown as { drawUnfolding(g: WebGrowth, t: number): string }).drawUnfolding(handle, at),
        ) as Submitted,
        setObstacles: (obstacles) => handle.setObstacles(JSON.stringify(obstacles)),
        cut: (region) => JSON.parse(handle.cut(JSON.stringify(region))) as CutOutcome,
        pickWood: ({ origin, direction }, tolerance) => JSON.parse(
          handle.pickWood(origin[0], origin[1], origin[2], direction[0], direction[1], direction[2], tolerance),
        ) as WoodHit | null,
        dispose: () => handle.free(),
      };
    },
    setLodFrozen: frozen => renderer.setLodFrozen(frozen),
    setDiagnosticMode: mode => renderer.setDiagnosticMode(mode),
    setView: (view) => renderer.setView(view),
    figure: () => Boolean(renderer.figure()),
    setFigure: (visible) => renderer.setFigure(visible),
    scene: () => JSON.parse(renderer.scene()) as SceneRow,
    setScene: (row) => renderer.setScene(JSON.stringify(row)),
    setWindField: (enabled) => renderer.setWindField(enabled),
    addWindEmitter: (x, z, radius, strength) => renderer.addWindEmitter(x, z, radius, strength),
    setContacts: (contacts) => renderer.setContacts(packContacts(contacts)),
    setEnvironmentPreview: (preview) => renderer.setEnvironmentPreview(preview && JSON.stringify(preview)),
    worldRay: (x, y) => JSON.parse(renderer.worldRay(x, y)) as Ray,
    pickEnvironment: (x, y) => JSON.parse(renderer.pickEnvironment(x, y)) as EnvironmentPick | null,
    setColliders: (colliders) => {
      if (colliders === null || colliders.runs.length === 0) {
        renderer.setColliders(new Float32Array(0), new Uint32Array(0));
      } else {
        renderer.setColliders(colliders.geometry, colliders.runs);
      }
    },
    colliderOverlayStats: () => JSON.parse(renderer.colliderOverlayStats()) as ColliderOverlayStats,
    hero: () => JSON.parse(renderer.heroCamera()) as Pose | null,
    setCamera: ({ position, target }) =>
      renderer.setCamera(position[0], position[1], position[2], target[0], target[1], target[2]),
    requestRedraw: () => renderer.requestRedraw(),
    drewFrame: () => Boolean(renderer.drewFrame()),
    preparing: () => Boolean(renderer.preparing()),
    frame: () => Boolean(renderer.frame()),
    stats: () => JSON.parse(renderer.stats()) as FrameStats,
    timing: async () => JSON.parse((await renderer.timing()) as string) as TimingReport,
    orbit: async () => JSON.parse((await renderer.orbit()) as string) as TimingReport,
    dispose: () => {
      if (disposed) return;
      disposed = true;
      observer.disconnect();
      renderer.dispose();
      renderer.free();
      countDevice(-1);
    },
  };
}
