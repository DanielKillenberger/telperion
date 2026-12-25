/* ------------------------------------------------------------------ *
 * THE GIFT'S STAGE
 *
 * One live tree on a WebGPU canvas: grown year by year in front of the
 * person whenever their words change it, turned by hand, carved with
 * their face, and photographed once for the certificate. The renderer
 * draws; this holds the frame loop, the orbit and the growth run.
 * ------------------------------------------------------------------ */
import type { Submitted, View } from "@telperion/render";
import { WebRenderer, type WebGrowth } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { eyeOf, orbitOf, push, scale, turn, type Orbit, type Point } from "@telperion/render/orbit";
import { deviceLost } from "@telperion/render/webgpu";
import type { Family } from "telperion";
import { wire } from "telperion/internal/wire";
import type { Carving } from "./gift-api";
import { SIDE } from "./face";
import { encodeWebP } from "./webp";

const MAX_PIXEL_RATIO = 1.5;
const nextFrame = () => new Promise<void>(resolve => requestAnimationFrame(() => resolve()));

/** Where the face sits as the person sets it: centre height and size in
 *  metres, angle round the trunk in radians, style 0 carved to 1 burned. */
export interface Placement { height: number; angle: number; size: number; style: number }
export const PLACEMENT: Placement = { height: 1.3, angle: 1.1, size: 0.75, style: 0.12 };

/** The renderer's window for a placement on a bole of `radius`: the face
 *  nearly square when unrolled, however thick the trunk. */
export function carvingOf(p: Placement, radius: number): Carving {
  const yMin = Math.max(0.05, p.height - p.size / 2);
  const halfAngle = Math.min(2.6, Math.max(0.2, (0.98 * p.size) / (2 * Math.max(radius, 0.02))));
  return {
    yMin, yMax: yMin + p.size, yaw: p.angle, halfAngle,
    relief: 1 - 0.75 * p.style, burn: 0.2 + 0.8 * p.style,
  };
}

export class Stage {
  stats: Submitted | null = null;
  view: View = "whole";
  orbit: Orbit | null = null;
  private moved = false;
  private run = 0;
  private growth: WebGrowth | null = null;
  private looping = true;
  /** Why the last frame failed, or null when it did not. */
  private fault: unknown = null;
  /** Told once, when nothing draws any more. */
  onLost?: (error: string) => void;
  private pending?: { draw(): void; fail(): void };
  private readonly input = new AbortController();
  private readonly resize = new ResizeObserver(() => {
    fit(this.canvas);
    this.renderer.resize(this.canvas.width, this.canvas.height);
  });

  private constructor(readonly canvas: HTMLCanvasElement, readonly renderer: WebRenderer) {
    const loop = () => {
      if (!this.looping) return;
      try {
        if (this.pending) this.renderer.requestRedraw();
        this.renderer.frame();
        this.fault = null;
        if (this.pending && this.renderer.drewFrame()) this.pending.draw();
      } catch (error) {
        this.fault = error;
        this.pending?.fail();
        if (deviceLost(String(error))) return this.onLost?.(String(error));
      }
      requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
  }

  static async open(canvas: HTMLCanvasElement): Promise<Stage> {
    await loadModule();
    fit(canvas);
    const renderer = await WebRenderer.create(canvas) as WebRenderer;
    const stage = new Stage(canvas, renderer);
    stage.resize.observe(canvas);
    stage.bindInput();
    // An empty meadow, seen from where a grown tree will be framed.
    stage.orbit = orbitOf([11, 2.6, 11], [0, 3.2, 0]);
    stage.place();
    return stage;
  }

  dispose() {
    this.looping = false;
    this.pending?.fail();
    this.resize.disconnect();
    this.input.abort();
    this.run++;
    this.growth?.free();
    this.renderer.dispose();
  }

  /** Grows `family` from seed to its age, drawing every year as it comes.
   *  A newer call stops an older one between years. */
  async grow(family: Family, onYear?: (year: number) => void): Promise<boolean> {
    const run = ++this.run;
    this.growth?.free();
    this.growth = null;
    this.moved = false;
    this.uncarve();
    this.renderer.setScene("{}");
    const growth = this.renderer.beginGrowth(wire(family));
    this.growth = growth;
    const age = Math.round(family.age);
    for (let year = 1; year <= age; year++) {
      for (const at of year < 4 ? [year - 0.5, year] : [year]) {
        if (run !== this.run) return false;
        this.renderer.growTo(growth, at);
        this.stats = JSON.parse(this.renderer.drawUnfolding(growth, at));
        if (!this.moved && (year < 8 || year % 3 === 0 || year === age)) this.frameTree();
        onYear?.(year);
        await this.shown(run);
      }
    }
    return run === this.run;
  }

  /** Waits for a year's picture, so that none grows past unseen while the
   *  browser compiles what it is drawn through. Throws when it never comes. */
  private async shown(run: number): Promise<void> {
    do {
      await nextFrame();
      if (run !== this.run) return;
      if (this.fault !== null && (this.renderer.preparing() || deviceLost(String(this.fault)))) throw this.fault;
    } while (this.renderer.preparing());
  }

  /** Shows `family` at its age at once: a returning visitor's tree. */
  show(family: Family) {
    this.run++;
    this.stats = JSON.parse(this.renderer.setTree(wire(family)));
    this.frameTree();
  }

  /** The recipient always returns to the whole, uncarved tree after inspection. */
  designView() {
    this.uncarve();
    this.renderer.setScene("{}");
    if (this.view !== "whole") this.setView("whole");
    else this.frameTree();
  }

  look(orbit: Orbit) {
    this.orbit = orbit;
    this.place();
  }

  setView(view: View) {
    this.renderer.setView(view);
    this.view = view;
    this.frameTree();
  }

  capture(encode: (canvas: HTMLCanvasElement) => string) {
    // A submit can still be in flight. Read inside the frame that
    // actually drew, before the browser presents its swapchain.
    this.pending?.fail();
    return new Promise<string>((resolve, reject) => {
      const clear = () => { clearTimeout(timer); this.pending = undefined; };
      const fail = () => { clear(); reject(Error("capture-unavailable")); };
      const timer = setTimeout(fail, 4500);
      this.pending = {
        draw: () => {
          clear();
          try { resolve(encode(this.canvas)); } catch (error) { reject(error); }
        },
        fail,
      };
    });
  }

  frameTree() {
    const pose = JSON.parse(this.renderer.heroCamera()) as { position: Point; target: Point } | null;
    if (pose) this.orbit = orbitOf(pose.position, pose.target);
  }

  /** The bole's radius at `height`, in metres. */
  radiusAt(height: number): number {
    const trunk = JSON.parse(this.renderer.trunkAt(height)) as { radius: number } | null;
    return trunk?.radius ?? 0.2;
  }

  carve(map: Uint8Array, p: Placement): Carving {
    const carving = carvingOf(p, this.radiusAt(p.height));
    this.renderer.setTrunkCarving(map, carving.yMin, carving.yMax, carving.yaw, carving.halfAngle,
      carving.relief, carving.burn);
    return carving;
  }

  uncarve() { this.renderer.clearTrunkCarving(); }

  /** Stands the camera in front of the face, close enough to read it. */
  focusTrunk(p: Placement, certificate = false) {
    const trunk = JSON.parse(this.renderer.trunkAt(p.height)) as { x: number; z: number; radius: number } | null;
    if (!trunk) return;
    // A low side light across the blade marks, even under a dense crown.
    this.renderer.setScene(JSON.stringify({
      sunAzimuth: (480 - p.angle * 180 / Math.PI) % 360, sunElevation: 16,
      skyZenithRed: 0.46, skyZenithGreen: 0.5, skyZenithBlue: 0.56,
      skyHorizonRed: 0.74, skyHorizonGreen: 0.76, skyHorizonBlue: 0.8,
    }));
    // On a tall screen the view is narrower and the sheet covers its lower
    // half: stand back a little and look below the face to lift it clear.
    const tall = this.canvas.height > this.canvas.width;
    const distance = Math.max(0.65, p.size * 1.95 + trunk.radius) * (tall ? 1.65 : 1);
    const lift = tall && !certificate ? 0.16 * distance : 0;
    const target: Point = [trunk.x, p.height - lift, trunk.z];
    const eye: Point = [target[0] + distance * Math.cos(p.angle), p.height - lift + distance * 0.12,
      target[2] + distance * Math.sin(p.angle)];
    this.orbit = orbitOf(eye, target);
    this.moved = true;
    this.place();
  }

  /** The canvas as it is now, as a square WebP for the certificate. */
  async snapshot(): Promise<Uint8Array | null> {
    const side = Math.min(this.canvas.width, this.canvas.height);
    const out = Math.min(640, side);
    const picture = new OffscreenCanvas(out, out);
    const context = picture.getContext("2d")!;
    this.renderer.requestRedraw();
    this.renderer.frame();
    context.drawImage(this.canvas, (this.canvas.width - side) / 2, (this.canvas.height - side) / 2, side, side,
      0, 0, out, out);
    const blob = await picture.convertToBlob({ type: "image/webp", quality: 0.85 });
    if (blob.type === "image/webp") return new Uint8Array(await blob.arrayBuffer());
    // Safari writes no WebP: a smaller lossless one, or none past the ceiling.
    const small = new OffscreenCanvas(SIDE * 0.75, SIDE * 0.75);
    const smallContext = small.getContext("2d")!;
    smallContext.drawImage(picture, 0, 0, small.width, small.height);
    const file = encodeWebP(smallContext.getImageData(0, 0, small.width, small.height).data, small.width, small.height);
    return file.length <= 512 * 1024 ? file : null;
  }

  private place() {
    if (!this.orbit) return;
    const eye = eyeOf(this.orbit), t = this.orbit.target;
    this.renderer.setCamera(eye[0], eye[1], eye[2], t[0], t[1], t[2]);
  }

  private bindInput() {
    const canvas = this.canvas;
    const { signal } = this.input;
    const pointers = new Map<number, { x: number; y: number }>();
    let spread = 0;
    const move = (next: Orbit | null) => {
      if (!next) return;
      this.orbit = next;
      this.moved = true;
      this.place();
    };
    canvas.addEventListener("pointerdown", e => {
      canvas.setPointerCapture(e.pointerId);
      pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    }, { signal });
    const release = (e: PointerEvent) => { pointers.delete(e.pointerId); spread = 0; };
    canvas.addEventListener("pointerup", release, { signal });
    canvas.addEventListener("pointercancel", release, { signal });
    canvas.addEventListener("pointermove", e => {
      const last = pointers.get(e.pointerId);
      if (!last || !this.orbit) return;
      pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
      if (pointers.size === 2) {
        const [a, b] = [...pointers.values()];
        const now = Math.hypot(a.x - b.x, a.y - b.y);
        if (spread) move(scale(this.orbit, spread / now));
        spread = now;
        return;
      }
      move(turn(this.orbit, e.clientX - last.x, e.clientY - last.y));
    }, { signal });
    canvas.addEventListener("wheel", e => {
      e.preventDefault();
      if (this.orbit) move(push(this.orbit, Math.sign(e.deltaY) * Math.min(3, Math.abs(e.deltaY) / 60)));
    }, { passive: false, signal });
  }
}

function fit(canvas: HTMLCanvasElement) {
  const ratio = Math.min(window.devicePixelRatio || 1, MAX_PIXEL_RATIO);
  const width = Math.max(1, Math.round(canvas.clientWidth * ratio));
  const height = Math.max(1, Math.round(canvas.clientHeight * ratio));
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
}
