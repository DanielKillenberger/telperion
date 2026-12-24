import { brush, brushRadius, lens, type Guide, type Stroke } from "./limb-poke";
export type { Guide } from "./limb-poke";
import {
  createRenderer,
  type ColliderOverlayData,
  type ColliderOverlayStats,
  type Contact,
  type FrameStats,
  type Growth,
  type PairSubmitted,
  type Renderer,
  type SceneRow,
  type Submitted,
  type TimingReport,
  type View,
  type DiagnosticMode,
} from "./render";
import type { Family } from "telperion/presets";
import { ndcOf, type EnvironmentPick, type Preview, type Ray } from "./environment";

import { frameFree, mix, reach, widest, type Insets } from "./free-frame";
export type { Insets } from "./free-frame";
import { eyeOf, orbitOf, pan, push, scale, turn, type Orbit } from "./orbit";

/* ------------------------------------------------------------------ *
 * THE CLAY ROOM, ON THE RUST RENDERER
 *
 * The same contract the three.js stage had, over a canvas the Rust
 * renderer draws: hand it a tree, tell it which view, and it keeps
 * drawing. The panel owns the dials and this owns everything about
 * the picture - the frame loop, the pointer, and when the camera is
 * allowed to move.
 *
 * The camera rule is the old room's, unchanged, and it is the one
 * thing here worth stating twice: the camera moves when it is asked
 * to and at no other time. A camera that re-frames whenever the tree
 * changes size follows the height dial around the room while it is
 * being dragged, which reads as the room moving rather than the tree
 * growing. So the latch lives here rather than in the component: the
 * component outlives its own stage, and a latch held there would be
 * spent on a stage that no longer exists.
 *
 * Two trees side by side are the same stage with another subject
 * (`setPair`): the same canvas, device, pointer and frame loop. Their
 * light runs on a clock the stage plays, holds and seeks (`setTime`,
 * `setPlayback`), advanced inside the one frame callback there is.
 * ------------------------------------------------------------------ */

/** The light's clock while the stage holds it: whether it runs, how fast
 *  against the wall clock, and the presentation seconds it is at. The
 *  seconds are never wrapped: a cycle's place is `seconds` modulo its
 *  period, and the dew falls on the whole count. */
export interface CyclePlayback {
  playing: boolean;
  speed: number;
  seconds: number;
}

/** A place a pointer is at, as its event states it. */
export type Pointer = Pick<PointerEvent, "clientX" | "clientY" | "pointerType">;

/** A tool that takes the pointer from the camera while it is set: Studio's
 *  obstacle and pruning editors. One gesture is `down`, any `move`s, then
 *  `up`; `cancel` ends it with nothing done (a second finger, a lost
 *  capture, the window losing focus, another tool). */
export interface Tool {
  /** Whether the tool takes this press; one it leaves moves the camera. */
  down(at: Pointer): boolean;
  /** The pointer moved, `pressed` during a gesture the tool took. */
  move(at: Pointer, pressed: boolean): void;
  up(at: Pointer): void;
  cancel(): void;
}

export interface Stage extends Pick<Renderer,
  "setWindField" | "addWindEmitter" | "setTrunkCarving" | "clearTrunkCarving" | "trunkAt"> {
  enablePush?(enabled: boolean): void;
  /** Hands a plain press on the canvas to `tool`, or back to the camera
   *  for null. A gesture the old tool held is cancelled. */
  setTool(tool: Tool | null): void;
  /** Shows Studio's obstacles and cuts over the tree
   *  (`Renderer.setEnvironmentPreview`). */
  setEnvironmentPreview(preview: Preview | null): void;
  /** The ray from the eye through the pointer, by the canvas's own box. */
  ray(at: Pointer): Ray;
  /** The previewed obstacle under the pointer, or null. */
  pickEnvironment(at: Pointer): EnvironmentPick | null;
  /** Frames from this side from now on, keeping the fitted distance, or
   *  from the judging pose's own side again for null. */
  aim(side: Pick<Orbit, "yaw" | "elevation"> | null): void;
  /** Replaces the tree with the one these parameters describe, grown on
   *  the CPU (`Renderer.setTree`). Throws the generator's or the
   *  renderer's own message; the tree already on the canvas stays where
   *  it is. Over a pair it is the way back: the second tree goes, the
   *  light's clock is the page's again, and the camera returns to where it
   *  stood before the pair. */
  setTree(family: Family): Submitted;
  /** Compiles what this family's tree will be drawn through while it grows. */
  expect(family: Family): void;
  /** Uploads a pre-packed `STP1` Studio worker packet onto the GPU. */
  submitStudio(family: Family, packet: Uint8Array): Submitted;
  /** Resolves once a frame has drawn what went up last, or at the next frame
   *  after `current` turned false. Rejects when a frame fails and on dispose. */
  shown(current: () => boolean): Promise<void>;
  /** Stands two trees side by side on the canvas, the first on the left
   *  (`Renderer.setPair`), and frames both. Throws for a family either
   *  refuses, leaving the canvas and the camera as they were. */
  setPair(first: Family, second: Family): PairSubmitted;
  /** Seeks the light and the dew to `seconds` and takes their clock from
   *  the page, held unless `setPlayback` runs it. Seeks between two frames
   *  collapse into the last. Throws for a time that is not finite. */
  setTime(seconds: number): void;
  /** Runs or holds the clock `setTime` took, at `speed` seconds of light a
   *  second, from the instant it is at. */
  setPlayback(change: Partial<Pick<CyclePlayback, "playing" | "speed">>): void;
  /** Where the held clock is, or null while the page's own clock runs. */
  playback(): CyclePlayback | null;
  /** Hands the light's time back to the page's own clock. */
  useAutomaticTime(): void;
  /** Says how far controls lie over the canvas from each edge, so the
   *  subject is framed in the part they leave; null for none at all. The
   *  picture glides there unless it is the first said, or `glide` is false.
   *  `orbit` and `look` stay the hand's own. Returns what was said before. */
  setFree(insets: Insets | null, glide?: boolean): Insets | null;
  /** Moves the eye in (negative) or out by wheel notches, for a screen
   *  with no wheel. */
  zoom(notches: number): void;
  /** The family's tree before its first year, growing on the CPU
   *  (`Renderer.beginGrowth`); the tree on the canvas stays. Its draw over
   *  a pair is the way back, as `setTree` is. */
  beginGrowth(family: Family): Growth;
  setLodFrozen(frozen: boolean): void;
  setDiagnosticMode(mode: DiagnosticMode): void;
  setView(view: View): void;
  /** Whether the 1.75 m scale figure is drawn beside the single tree. */
  figure(): boolean;
  /** Shows or hides the 1.75 m scale figure beside the single tree. */
  setFigure(visible: boolean): void;
  /** The sun, sky and ground the renderer is drawing under, its own default
   *  until something sets another. */
  scene(): SceneRow;
  /** Stands the sun somewhere else. Throws the renderer's own message for a
   *  row it will not have; the sky on the canvas stays where it was. */
  setScene(row: SceneRow): void;
  /** Replaces the spheres pressing on the tree (`Renderer.setContacts`);
   *  the frame loop runs until the limbs they moved have settled. */
  setContacts(contacts: readonly Contact[]): void;
  /** Updates or clears the wireframe collision capsule overlay and schedules a redraw. */
  setColliders?(colliders: ColliderOverlayData | null): void;
  /** Returns overlay allocation and draw counts (for dormant verification). */
  colliderOverlayStats?(): ColliderOverlayStats | null;
  /** Frames the tree that is on the canvas now. */
  frame(): void;
  /** Where the camera stands, or null before the first tree is framed. */
  orbit(): Orbit | null;
  /** Stands the camera at this orbit, as a drag or the wheel would. */
  look(orbit: Orbit): void;
  /** Frames it only while this stage is still waiting to be framed - on
   *  its first tree, or on the next one after `frameNext`. */
  frameIfWaiting(): void;
  /** Whether a new subject still needs its opening pose. */
  waiting(): boolean;
  /** Asks for the next tree to arrive to be framed, for a caller that
   *  has just requested one and cannot frame it yet. */
  frameNext(): void;
  /** Forces a fresh frame and synchronously invokes `read(canvas)` right after
   *  `renderer.frame()` draws into the WebGPU swapchain, before compositor
   *  presentation clears it. Rejects with `capture-unavailable` on disposal,
   *  during a timing session, or if drawing fails. */
  capture<T>(read: (canvas: HTMLCanvasElement) => T): Promise<T>;
  /** What the renderer drew on its last frame. */
  stats(): FrameStats;
  /** Runs the GPU timing session. The frame loop stands aside for it, so
   *  what is measured is the session's own frames and nothing else. */
  timing(): Promise<TimingReport>;
  dispose(): void;
}

export interface StageOptions {
  poke?: { guide(value: Guide | null): void; started(needsFrame: boolean): void };
  /** Reports contact rejections and frame failures. A failed frame stops the loop. */
  onError(message: string): void;
  /** Told each time a held clock's seconds reach the renderer, from the
   *  frame callback, so a scrubber follows without a loop of its own. */
  onTime?(seconds: number): void;
  /** Told when the canvas starts to wait for a new picture's programs, and
   *  when it shows that picture. */
  onPreparing?(preparing: boolean): void;
}

/** How many notches one wheel event is worth. Browsers report pixels,
 *  lines or pages depending on the device; a notch is about a line. */
const WHEEL_NOTCH = 53;

/** How long the picture takes to a new free part, in milliseconds. */
const GLIDE_MS = 320;
const OPEN: Insets = { top: 0, right: 0, bottom: 0, left: 0 };
const same = (a: Insets, b: Insets) =>
  a.top === b.top && a.right === b.right && a.bottom === b.bottom && a.left === b.left;

export async function createStage(
  canvas: HTMLCanvasElement,
  options: StageOptions,
): Promise<Stage> {
  let orbit: Orbit | null = null;
  let waitingToFrame = true;
  let measuring = false;
  let disposed = false;
  let preparing = false;
  let handle: number | null = null;
  let renderer!: Renderer;
  interface PendingCapture {
    read: (canvas: HTMLCanvasElement) => unknown;
    resolve: (value: unknown) => void;
    reject: (reason: unknown) => void;
  }
  const captures: PendingCapture[] = [];
  const failCaptures = (error: unknown): void => {
    for (const pending of captures.splice(0)) pending.reject(error);
  };
  /* Who waits to see the picture that went up last. */
  interface Watcher { current(): boolean; resolve(): void; reject(error: unknown): void }
  let watchers: Watcher[] = [];
  const failWatchers = (error: unknown): void => {
    for (const watcher of watchers.splice(0)) watcher.reject(error);
  };
  /* The pair's camera: whether a pair is up, where the single tree was
     looked at from before it, and whether the opening pose still stands. A
     pose nobody moved follows the canvas when it changes shape; one a hand
     moved is left alone until it is asked for again. */
  let paired = false;
  let before: Orbit | null = null;
  let opening = false;
  /* The side a single tree is framed from, where one was asked for. */
  let side: Pick<Orbit, "yaw" | "elevation"> | null = null;
  /* The tool that takes a plain press from the camera, where one is set. */
  let tool: Tool | null = null;
  /* The part of the canvas the controls leave free (`free-frame.ts`): what
     was asked for, and where the picture is on its way there. */
  let free: Insets | null = null;
  let glide: { from: Insets; since: number | null } | null = null;
  let shown: Insets = OPEN;
  /* The held clock, or null on the page's own. `anchor` is the wall time
     the seconds were last advanced at, and null whenever elapsed time must
     not count: after a pause, a seek, a resume, or a hidden page. */
  let clock: (CyclePlayback & { anchor: number | null; sent: number | null }) | null = null;
  const advance = (now: number): void => {
    if (clock === null || !clock.playing) return;
    // An input handler reads a clock a little ahead of the frame's own stamp.
    if (clock.anchor !== null) clock.seconds += (Math.max(0, now - clock.anchor) / 1000) * clock.speed;
    clock.anchor = now;
  };

  /* Event-driven frame scheduling (fn-388): draw on demand when anything
     changes, and only keep requestAnimationFrame running while the renderer
     reports another frame is due (active wind or a pending redraw). An idle
     calm canvas schedules zero animation callbacks. */
  const tick = (now: number): void => {
    handle = null;
    if (disposed || measuring) {
      failCaptures(Error("capture-unavailable"));
      return;
    }
    let keepGoing = false;
    try {
      advance(now);
      if (glide !== null) slide(now);
      if (clock !== null && clock.sent !== clock.seconds) {
        renderer.setTime(clock.seconds);
        clock.sent = clock.seconds;
        options.onTime?.(clock.seconds);
      }
      flush();
      // A running clock asks for the next frame even when this one was calm.
      // So does a picture still gliding to its new frame.
      keepGoing = renderer.frame() || clock?.playing === true || glide !== null;
      if (renderer.preparing() !== preparing) options.onPreparing?.(preparing = !preparing);
    } catch (error) {
      failCaptures(error);
      failWatchers(error);
      if (preparing) options.onPreparing?.(preparing = false);
      options.onError(String(error));
      return;
    }
    const seen = renderer.drewFrame() || !keepGoing;
    watchers = watchers.filter((watcher) => {
      if (!seen && watcher.current()) return true;
      watcher.resolve();
      return false;
    });
    if (captures.length > 0) {
      if (renderer.drewFrame()) {
        for (const pending of captures.splice(0)) {
          try {
            pending.resolve(pending.read(canvas));
          } catch (error) {
            pending.reject(error);
          }
        }
      } else if (!keepGoing) {
        failCaptures(Error("capture-unavailable"));
      }
    }
    if (keepGoing) schedule();
  };
  const schedule = (): void => {
    if (disposed || measuring || handle !== null) return;
    handle = requestAnimationFrame(tick);
  };

  /** The hand's orbit as the renderer is given it. */
  const standing = (): Orbit | null => orbit && free
    ? frameFree(orbit, shown, canvas.clientWidth, canvas.clientHeight)
    : orbit;
  const stand = (): void => {
    const at = standing();
    if (at === null) return;
    renderer.setCamera({ position: eyeOf(at), target: at.target });
    guide();
    schedule();
  };
  const slide = (now: number): void => {
    if (glide === null || free === null) return;
    glide.since ??= now;
    const t = Math.min(1, Math.max(0, now - glide.since) / GLIDE_MS);
    shown = mix(glide.from, free, 1 - (1 - t) ** 3);
    if (t === 1) glide = null;
    stand();
  };

  const look = (next: Orbit): void => {
    orbit = next;
    if (!drag) release();
    stand();
  };
  /** A hand moved the camera: the opening pose is no longer the pose. */
  const move = (next: Orbit): void => {
    opening = false;
    if (!paired) waitingToFrame = false;
    look(next);
  };

  /** Stands the camera at the judging pose of what is up, one tree or two. */
  const pose = (): boolean => {
    const hero = renderer.hero();
    if (hero === null) return false;
    const next = { ...orbitOf(hero.position, hero.target), ...(paired ? null : side) };
    // Nothing but the pose itself says how wide a pair is, or a leaf at all.
    const [width, height] = [canvas.clientWidth, canvas.clientHeight];
    const most = widest(next, width, height);
    const size = paired ? { ...most, up: Math.max(...pair.map(tree => reach(tree, next).up)) }
      : bounds && !leaf ? reach(bounds, next) : most;
    look({ ...next, fitted: { ...size, width, height } });
    opening = paired;
    return true;
  };
  const frame = (): void => {
    if (pose() && !paired) waitingToFrame = false;
  };

  renderer = await createRenderer(canvas, () => {
    if (opening) pose();
    else if (free) stand();
    guide();
    schedule();
  });

  /* A hidden page is handed no frames, so the time it was away must not
     arrive as one leap of the light when it comes back. */
  const onVisibility = (): void => {
    if (clock !== null) clock.anchor = null;
  };
  document.addEventListener("visibilitychange", onVisibility);

  schedule();

  const setContacts = (contacts: readonly Contact[]): void => {
    renderer.setContacts(contacts);
    schedule();
  };

  let bounds: Submitted["bounds"] | undefined;
  let pair: Submitted["bounds"][] = [];
  let enabled = false;
  let stroke: Stroke | undefined;
  let pending = false;
  let submitted = false;
  let leaf = false;
  let drag: { id: number; kind: "push" | "camera" | "tool"; x: number; y: number } | null = null;
  const touches = new Map<number, { x: number; y: number }>();
  let multi = false;
  /** Where two fingers are and how far apart, in CSS pixels. */
  const spread = () => {
    const [a, b] = [...touches.values()];
    return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, apart: Math.hypot(a.x - b.x, a.y - b.y) };
  };
  /** Two fingers hold the picture: apart or together moves the eye, and
   *  the pair sliding carries the subject with it, as a shifted drag does. */
  const pinch = (event: PointerEvent): void => {
    if (!touches.has(event.pointerId)) return;
    const was = touches.size === 2 ? spread() : null;
    touches.set(event.pointerId, { x: event.clientX, y: event.clientY });
    if (!was || orbit === null) return;
    const now = spread();
    const nearer = was.apart > 1 && now.apart > 1 ? scale(orbit, was.apart / now.apart) : orbit;
    move(pan(nearer, now.x - was.x, now.y - was.y));
  };
  const camera = () => {
    const at = standing();
    return at && lens(at, canvas.getBoundingClientRect(), canvas.width / canvas.height);
  };
  const guide = () => {
    if (!stroke || !bounds) return;
    const state = drag?.kind === "push" ? "pressing" : "preview";
    options.poke?.guide(camera()?.project(stroke, brushRadius(bounds), state) ?? null);
  };
  const endDrag = () => {
    const id = drag?.id;
    drag = null;
    if (id !== undefined && canvas.hasPointerCapture(id)) canvas.releasePointerCapture(id);
  };
  const release = () => {
    if (drag?.kind === "push") endDrag();
    pending = false;
    if (stroke) options.poke?.guide(null);
    stroke = undefined;
    if (submitted) {
      submitted = false;
      try { setContacts([]); } catch (error) { options.onError(String(error)); }
    }
  };
  const flush = () => {
    if (!pending || !stroke || !bounds) return;
    pending = false;
    try {
      setContacts(brush(stroke, bounds));
      submitted = true;
    } catch (error) {
      release();
      options.onError(String(error));
    }
  };
  const replace = (tree: Submitted) => {
    release();
    bounds = tree.bounds;
    schedule();
    return tree;
  };
  /** One tree is on the canvas again: a pair, if it was up, hands back the
   *  camera and the clock it took. */
  const single = (tree: Submitted) => {
    if (paired) {
      paired = opening = false;
      clock = null;
      if (before !== null) look(before);
      before = null;
    }
    return tree;
  };
  const sample = (event: PointerEvent, pressing: boolean) => {
    const next = bounds && camera()?.stroke(event, bounds, stroke);
    if (pressing && (!stroke || !next)) options.poke?.started(!next);
    if (!next) {
      release();
      return;
    }
    if (next === stroke) return;
    stroke = next;
    guide();
    if (pressing) {
      pending = true;
      schedule();
    }
  };
  const armed = () => enabled && !leaf && !measuring && !paired;
  const onPointerDown = (event: PointerEvent): void => {
    if (orbit === null) return;
    if (event.pointerType === "touch") {
      touches.set(event.pointerId, { x: event.clientX, y: event.clientY });
      canvas.setPointerCapture(event.pointerId);
      if (touches.size > 1 || multi) {
        multi = true;
        // A second finger ends an edit the first had not committed, and
        // the two together are the camera's.
        if (drag?.kind === "tool") tool?.cancel();
        // Both fingers stay captured until their own up/cancel, even outside.
        drag = null;
        release();
        return;
      }
    }
    if (drag?.kind === "push" || drag?.kind === "tool" || multi) return;
    const plain = !drag && !event.shiftKey && event.button === 0 && !measuring && !paired;
    const kind = plain && tool?.down(event) ? "tool" : plain && armed() ? "push" : "camera";
    release();
    drag = { id: event.pointerId, kind, x: event.clientX, y: event.clientY };
    if (event.pointerType !== "touch") canvas.setPointerCapture(event.pointerId);
    if (kind === "push") sample(event, true);
  };
  const onPointerMove = (event: PointerEvent): void => {
    if (multi) return pinch(event);
    // A finger alone is followed too, so a second lands beside where it is.
    if (touches.has(event.pointerId)) touches.set(event.pointerId, { x: event.clientX, y: event.clientY });
    if (orbit === null) return;
    if (!drag) {
      if (event.pointerType === "touch" || event.buttons) return;
      if (tool && !measuring && !paired) tool.move(event, false);
      else if (armed()) sample(event, false);
      return;
    }
    if (drag.id !== event.pointerId) return;
    if (drag.kind === "tool") return tool?.move(event, true);
    if (drag.kind === "push") return sample(event, true);
    // Shift slides the subject across the picture; a bare drag walks round it.
    const step = event.shiftKey ? pan : turn;
    move(step(orbit, event.clientX - drag.x, event.clientY - drag.y));
    drag.x = event.clientX;
    drag.y = event.clientY;
  };
  const onPointerUp = (event: PointerEvent): void => {
    touches.delete(event.pointerId);
    if (!touches.size) multi = false;
    if (drag?.id !== event.pointerId) return;
    if (drag.kind === "push") return release();
    const held = drag.kind === "tool";
    endDrag();
    // Only a lifted pointer commits: a cancelled or lost one does not.
    if (!held) return;
    if (event.type === "pointerup") tool?.up(event);
    else tool?.cancel();
  };
  const leave = () => { if (!drag) release(); };
  const dropTool = () => {
    if (drag?.kind !== "tool") return;
    endDrag();
    tool?.cancel();
  };
  const reset = () => {
    touches.clear();
    multi = false;
    dropTool();
    endDrag();
    release();
  };
  const ndc = (at: Pointer) => ndcOf(at, canvas.getBoundingClientRect());
  const visibility = () => { if (document.hidden) reset(); };
  const onWheel = (event: WheelEvent): void => {
    if (orbit === null) return;
    event.preventDefault();
    if (drag?.kind === "push" || drag?.kind === "tool") return;
    move(push(orbit, event.deltaY / WHEEL_NOTCH));
  };

  canvas.addEventListener("pointerdown", onPointerDown);
  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerup", onPointerUp);
  canvas.addEventListener("pointercancel", onPointerUp);
  canvas.addEventListener("lostpointercapture", onPointerUp);
  canvas.addEventListener("pointerleave", leave);
  /* A press the brush or a tool holds ends when the window is left; a
     stage with neither listens for nothing. */
  let watching = false;
  const watch = () => {
    if (watching) return;
    watching = true;
    window.addEventListener("blur", reset);
    document.addEventListener("visibilitychange", visibility);
  };
  if (options.poke) watch();
  canvas.addEventListener("wheel", onWheel, { passive: false });

  return {
    enablePush: options.poke && ((value) => {
      enabled = value;
      if (!enabled) release();
    }),
    setTool: (next) => {
      dropTool();
      if (next) watch();
      tool = next;
    },
    setEnvironmentPreview: (preview) => {
      renderer.setEnvironmentPreview(preview);
      schedule();
    },
    ray: (at) => renderer.worldRay(...ndc(at)),
    pickEnvironment: (at) => renderer.pickEnvironment(...ndc(at)),
    aim: (next) => {
      side = next;
    },
    setTree: (family) => single(replace(renderer.setTree(family))),
    expect: (family) => renderer.expect(family),
    submitStudio: (family, packet) => single(replace(renderer.submitStudio(family, packet))),
    shown: (current) => new Promise((resolve, reject) => {
      if (disposed) return reject(Error("the stage was put away"));
      watchers.push({ current, resolve, reject });
      schedule();
    }),
    setTrunkCarving: (...args) => {
      renderer.setTrunkCarving(...args);
      schedule();
    },
    clearTrunkCarving: () => {
      renderer.clearTrunkCarving();
      schedule();
    },
    trunkAt: height => renderer.trunkAt(height),
    setPair: (first, second) => {
      // A session in flight draws one tree with its own camera between its awaits.
      if (measuring) throw new Error("a timing session is measuring the tree on the canvas: a pair waits for it");
      // The brush presses one tree; it lets go before a second stands beside it.
      release();
      renderer.setColliders?.(null);
      const up = renderer.setPair(first, second);
      pair = [up.first.bounds, up.second.bounds];
      // A capture asked of the single tree must not resolve with the pair in it.
      failCaptures(Error("capture-unavailable"));
      if (!paired) before = orbit;
      paired = true;
      pose();
      return up;
    },
    setTime: (seconds) => {
      if (!Number.isFinite(seconds)) throw new Error(`presentation time wants finite seconds, not ${seconds}`);
      clock = { playing: false, speed: 1, ...clock, seconds, anchor: null, sent: null };
      schedule();
    },
    setPlayback: (change) => {
      if (clock === null) return;
      advance(performance.now());
      const playing = change.playing ?? clock.playing;
      const speed = change.speed ?? clock.speed;
      // Elapsed time starts counting at the frame after a resume.
      clock = { ...clock, playing, speed, anchor: playing && clock.playing ? clock.anchor : null };
      schedule();
    },
    playback: () => clock && { playing: clock.playing, speed: clock.speed, seconds: clock.seconds },
    useAutomaticTime: () => {
      clock = null;
      renderer.useAutomaticTime();
      schedule();
    },
    setFree: (insets, glides = true) => {
      const was = free;
      const from = shown;
      free = insets;
      glide = null;
      if (insets === null) shown = OPEN;
      else if (was === null || !glides || orbit === null) shown = insets;
      else if (!same(was, insets) || !same(from, insets)) glide = { from, since: null };
      stand();
      return was;
    },
    zoom: (notches) => {
      if (orbit !== null) move(push(orbit, notches));
    },
    beginGrowth: (family) => {
      release();
      const growth = renderer.beginGrowth(family);
      return {
        committed: () => growth.committed(),
        horizon: () => growth.horizon(),
        growTo: (age) => growth.growTo(age),
        draw: (at) => single(replace(growth.draw(at))),
        drawUnfolding: (at) => single(replace(growth.drawUnfolding ? growth.drawUnfolding(at) : growth.draw(at))),
        setObstacles: (obstacles) => growth.setObstacles(obstacles),
        cut: (region) => growth.cut(region),
        pickWood: (ray, tolerance) => growth.pickWood(ray, tolerance),
        dispose: () => growth.dispose(),
      };
    },
    scene: () => renderer.scene(),
    setScene: (row) => {
      renderer.setScene(row);
      schedule();
    },
    setWindField: (enabled) => {
      renderer.setWindField(enabled);
      schedule();
    },
    addWindEmitter: (x, z, radius, strength) => {
      renderer.addWindEmitter(x, z, radius, strength);
      schedule();
    },
    setContacts,
    setColliders: (colliders) => {
      renderer.setColliders?.(colliders);
      schedule();
    },
    colliderOverlayStats: () => renderer.colliderOverlayStats?.() ?? null,
    setLodFrozen: frozen => {
      renderer.setLodFrozen(frozen);
      schedule();
    },
    setDiagnosticMode: mode => {
      renderer.setDiagnosticMode(mode);
      schedule();
    },
    setView: (view) => {
      renderer.setView(view);
      const wasLeaf = leaf;
      leaf = view === "leaf";
      if (leaf) release();
      // Bare and whole share the branch under inspection, including during
      // pruning. Only crossing to or from a single leaf changes the subject.
      if (leaf !== wasLeaf) frame();
      schedule();
    },
    figure: () => renderer.figure(),
    setFigure: (visible) => {
      renderer.setFigure(visible);
      schedule();
    },
    frame,
    orbit: () => orbit,
    look: move,
    frameIfWaiting: () => {
      if (waitingToFrame) frame();
    },
    waiting: () => waitingToFrame,
    frameNext: () => {
      waitingToFrame = true;
    },
    capture: <T>(read: (canvas: HTMLCanvasElement) => T) => {
      if (disposed || measuring) return Promise.reject(Error("capture-unavailable"));
      return new Promise<T>((resolve, reject) => {
        captures.push({
          read,
          resolve: resolve as (value: unknown) => void,
          reject,
        });
        try {
          renderer.requestRedraw();
          schedule();
        } catch (error) {
          failCaptures(error);
        }
      });
    },
    stats: () => renderer.stats(),
    timing: async () => {
      release();
      measuring = true;
      failCaptures(Error("capture-unavailable"));
      if (handle !== null) {
        cancelAnimationFrame(handle);
        handle = null;
      }
      try {
        return await renderer.timing();
      } finally {
        measuring = false;
        schedule();
      }
    },
    dispose: () => {
      if (disposed) return;
      disposed = true;
      failCaptures(Error("capture-unavailable"));
      failWatchers(Error("the stage was put away"));
      if (handle !== null) {
        cancelAnimationFrame(handle);
        handle = null;
      }
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", onPointerUp);
      canvas.removeEventListener("pointercancel", onPointerUp);
      canvas.removeEventListener("wheel", onWheel);
      document.removeEventListener("visibilitychange", onVisibility);
      canvas.removeEventListener("lostpointercapture", onPointerUp);
      canvas.removeEventListener("pointerleave", leave);
      if (watching) {
        window.removeEventListener("blur", reset);
        document.removeEventListener("visibilitychange", visibility);
      }
      reset();
      renderer.dispose();
    },
  };
}
