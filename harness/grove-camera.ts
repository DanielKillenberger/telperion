export type Vec3 = readonly [number, number, number];

export interface CameraPose {
  readonly position: Vec3;
  readonly target: Vec3;
}

export type CameraPresetId = "establishing" | "wide" | "hero";
export type ForestScale = 8 | 64 | 256 | 1024;
export const FOREST_SCALES: readonly ForestScale[] = [8, 64, 256, 1024];

export interface CameraPreset {
  readonly label: string;
  readonly pose: CameraPose;
}

export const CAMERA_PRESETS: Record<CameraPresetId, CameraPreset> = {
  establishing: {
    label: "Establishing",
    pose: { position: [3.0, 5.5, 42.0], target: [-2.0, 9.0, -35.0] },
  },
  wide: {
    label: "Wide All 8",
    pose: { position: [48.0, 34.0, 68.0], target: [-4.0, 8.0, -40.0] },
  },
  hero: {
    label: "Hero Close-up",
    pose: { position: [-1.5, 4.5, 24.5], target: [-9.0, 6.8, 10.0] },
  },
};

/** Returns extent-scaled Establishing, Wide, and Hero Close-up camera presets. */
export function cameraPresetsForScale(
  scale: ForestScale,
  halfExtent: number,
  heroFocus: Vec3 = [-9.0, 0.0, 10.0],
): Record<CameraPresetId, CameraPreset> {
  if (scale === 8) return CAMERA_PRESETS;
  const h = Math.max(halfExtent, 40);
  return {
    establishing: {
      label: "Establishing",
      pose: {
        position: [heroFocus[0] + 10.0, 11.5, h + 30.0],
        target: [0.0, 10.0, -h * 0.45],
      },
    },
    wide: {
      label: `Wide All ${scale}`,
      pose: {
        position: [h * 0.9 + 36.0, Math.max(48.0, h * 0.55), h * 1.15 + 48.0],
        target: [0.0, 10.0, -h * 0.05],
      },
    },
    hero: {
      label: "Hero Close-up",
      pose: {
        position: [heroFocus[0] + 8.5, 5.2, heroFocus[2] + 16.5],
        target: [heroFocus[0], 7.0, heroFocus[2]],
      },
    },
  };
}

export interface GroveCamera {
  readonly target: Vec3;
  readonly yaw: number;
  readonly elevation: number;
  readonly distance: number;
}

const MIN_DISTANCE = 3.0;
const MAX_DISTANCE = 960.0;
const MIN_EYE_Y = 0.45;
const MIN_ELEVATION = -0.35;
const MAX_ELEVATION = Math.PI * 0.49;
const TURN_PER_PX = (Math.PI * 2) / 760;
const PAN_PER_PX = 1 / 720;
const ZOOM_BASE = 1.0014;

function clamp(v: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, v));
}

export function cameraFromPose(pose: CameraPose): GroveCamera {
  const dx = pose.position[0] - pose.target[0];
  const dy = pose.position[1] - pose.target[1];
  const dz = pose.position[2] - pose.target[2];
  const distance = clamp(Math.hypot(dx, dy, dz), MIN_DISTANCE, MAX_DISTANCE);
  const flat = Math.hypot(dx, dz);
  return {
    target: pose.target,
    yaw: Math.atan2(dx, dz),
    elevation: clamp(Math.atan2(dy, flat), MIN_ELEVATION, MAX_ELEVATION),
    distance,
  };
}

export function eyeOfCamera(cam: GroveCamera): Vec3 {
  const flat = cam.distance * Math.cos(cam.elevation);
  const eyeY = Math.max(MIN_EYE_Y, cam.target[1] + cam.distance * Math.sin(cam.elevation));
  return [
    cam.target[0] + flat * Math.sin(cam.yaw),
    eyeY,
    cam.target[2] + flat * Math.cos(cam.yaw),
  ];
}

export function orbitDrag(cam: GroveCamera, dx: number, dy: number): GroveCamera {
  const next: GroveCamera = {
    ...cam,
    yaw: cam.yaw - dx * TURN_PER_PX,
    elevation: clamp(cam.elevation + dy * TURN_PER_PX, MIN_ELEVATION, MAX_ELEVATION),
  };
  const eyeY = next.target[1] + next.distance * Math.sin(next.elevation);
  if (eyeY < MIN_EYE_Y) {
    const sinFloor = clamp((MIN_EYE_Y - next.target[1]) / next.distance, -0.99, 0.99);
    return { ...next, elevation: Math.max(next.elevation, Math.asin(sinFloor)) };
  }
  return next;
}

export function panDrag(cam: GroveCamera, dx: number, dy: number): GroveCamera {
  const step = cam.distance * PAN_PER_PX;
  const sinYaw = Math.sin(cam.yaw);
  const cosYaw = Math.cos(cam.yaw);
  const sinEl = Math.sin(cam.elevation);
  const cosEl = Math.cos(cam.elevation);
  const right: Vec3 = [cosYaw, 0, -sinYaw];
  const up: Vec3 = [-sinEl * sinYaw, cosEl, -sinEl * cosYaw];
  const target: Vec3 = [
    cam.target[0] + (up[0] * dy - right[0] * dx) * step,
    Math.max(0.2, cam.target[1] + (up[1] * dy - right[1] * dx) * step),
    cam.target[2] + (up[2] * dy - right[2] * dx) * step,
  ];
  return { ...cam, target };
}

export function zoomWheel(cam: GroveCamera, deltaY: number): GroveCamera {
  const factor = Math.pow(ZOOM_BASE, clamp(deltaY, -600, 600));
  return {
    ...cam,
    distance: clamp(cam.distance * factor, MIN_DISTANCE, MAX_DISTANCE),
  };
}

export function zoomPinch(cam: GroveCamera, distanceRatio: number): GroveCamera {
  if (!Number.isFinite(distanceRatio) || distanceRatio <= 0) return cam;
  return {
    ...cam,
    distance: clamp(cam.distance * clamp(distanceRatio, 0.5, 2.0), MIN_DISTANCE, MAX_DISTANCE),
  };
}

/** Smooth WASD + QE fly-through: moves camera eye and target together. */
export function flyStep(cam: GroveCamera, keys: ReadonlySet<string>, dtSec: number): GroveCamera {
  let fwd = 0;
  let strafe = 0;
  let lift = 0;
  if (keys.has("KeyW")) fwd += 1;
  if (keys.has("KeyS")) fwd -= 1;
  if (keys.has("KeyD")) strafe += 1;
  if (keys.has("KeyA")) strafe -= 1;
  if (keys.has("KeyE")) lift += 1;
  if (keys.has("KeyQ")) lift -= 1;
  if (fwd === 0 && strafe === 0 && lift === 0) return cam;

  const eye = eyeOfCamera(cam);
  const fx = cam.target[0] - eye[0];
  const fy = cam.target[1] - eye[1];
  const fz = cam.target[2] - eye[2];
  const flen = Math.hypot(fx, fy, fz) || 1;
  const forward: Vec3 = [fx / flen, fy / flen, fz / flen];
  const rightLen = Math.hypot(-forward[2], forward[0]) || 1;
  const right: Vec3 = [-forward[2] / rightLen, 0, forward[0] / rightLen];

  const boost = keys.has("ShiftLeft") || keys.has("ShiftRight") ? 2.4 : 1.0;
  const speed = clamp(cam.distance * 0.45, 10, 110) * boost;
  let mx = forward[0] * fwd + right[0] * strafe;
  let my = forward[1] * fwd + lift;
  let mz = forward[2] * fwd + right[2] * strafe;
  const mlen = Math.hypot(mx, my, mz) || 1;
  mx = (mx / mlen) * speed * dtSec;
  my = (my / mlen) * speed * dtSec;
  mz = (mz / mlen) * speed * dtSec;

  const nextEyeY = eye[1] + my;
  const clampedDy = nextEyeY < MIN_EYE_Y ? MIN_EYE_Y - eye[1] : my;
  return {
    ...cam,
    target: [cam.target[0] + mx, cam.target[1] + clampedDy, cam.target[2] + mz],
  };
}

const FLY_KEYS = new Set([
  "KeyW",
  "KeyA",
  "KeyS",
  "KeyD",
  "KeyQ",
  "KeyE",
  "ShiftLeft",
  "ShiftRight",
]);

/** Binds orbit/pan pointer drag, two-finger pinch/pan, wheel zoom, and WASD+QE fly keys. */
export function bindGroveInput(
  canvas: HTMLCanvasElement,
  getCamera: () => GroveCamera,
  setCamera: (next: GroveCamera) => void,
  keys: Set<string>,
): () => void {
  const pointers = new Map<number, { x: number; y: number }>();
  let panMode = false;
  let pinchDist = 0;
  let pinchMidX = 0;
  let pinchMidY = 0;

  const syncPinch = () => {
    if (pointers.size < 2) {
      pinchDist = 0;
      return;
    }
    const [a, b] = Array.from(pointers.values());
    pinchMidX = (a.x + b.x) * 0.5;
    pinchMidY = (a.y + b.y) * 0.5;
    pinchDist = Math.hypot(b.x - a.x, b.y - a.y);
  };

  const onPointerDown = (e: PointerEvent) => {
    if (e.pointerType === "mouse" && e.button !== 0 && e.button !== 2) return;
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    canvas.setPointerCapture(e.pointerId);
    if (pointers.size === 1) {
      panMode = e.button === 2 || e.shiftKey;
      pinchDist = 0;
    } else {
      syncPinch();
    }
  };

  const onPointerMove = (e: PointerEvent) => {
    const prev = pointers.get(e.pointerId);
    if (!prev) return;
    const dx = e.clientX - prev.x;
    const dy = e.clientY - prev.y;
    prev.x = e.clientX;
    prev.y = e.clientY;
    if (pointers.size >= 2) {
      const [a, b] = Array.from(pointers.values());
      const midX = (a.x + b.x) * 0.5;
      const midY = (a.y + b.y) * 0.5;
      const dist = Math.hypot(b.x - a.x, b.y - a.y);
      let next = getCamera();
      if (pinchDist > 1 && dist > 1) {
        next = panDrag(next, midX - pinchMidX, midY - pinchMidY);
        next = zoomPinch(next, pinchDist / dist);
      }
      pinchMidX = midX;
      pinchMidY = midY;
      pinchDist = dist;
      setCamera(next);
      return;
    }
    const move = panMode || e.shiftKey ? panDrag : orbitDrag;
    setCamera(move(getCamera(), dx, dy));
  };

  const onPointerUp = (e: PointerEvent) => {
    if (!pointers.delete(e.pointerId)) return;
    if (canvas.hasPointerCapture(e.pointerId)) {
      canvas.releasePointerCapture(e.pointerId);
    }
    if (pointers.size >= 2) {
      syncPinch();
    } else {
      pinchDist = 0;
      if (pointers.size === 1) panMode = false;
    }
  };

  const onWheel = (e: WheelEvent) => {
    e.preventDefault();
    setCamera(zoomWheel(getCamera(), e.deltaY));
  };

  const onContextMenu = (e: MouseEvent) => e.preventDefault();
  const onKeyDown = (e: KeyboardEvent) => {
    if (!e.metaKey && !e.ctrlKey && !e.altKey && FLY_KEYS.has(e.code)) {
      keys.add(e.code);
    }
  };
  const onKeyUp = (e: KeyboardEvent) => keys.delete(e.code);
  const onBlur = () => keys.clear();

  canvas.addEventListener("pointerdown", onPointerDown);
  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerup", onPointerUp);
  canvas.addEventListener("pointercancel", onPointerUp);
  canvas.addEventListener("wheel", onWheel, { passive: false });
  canvas.addEventListener("contextmenu", onContextMenu);
  window.addEventListener("keydown", onKeyDown);
  window.addEventListener("keyup", onKeyUp);
  window.addEventListener("blur", onBlur);

  return () => {
    canvas.removeEventListener("pointerdown", onPointerDown);
    canvas.removeEventListener("pointermove", onPointerMove);
    canvas.removeEventListener("pointerup", onPointerUp);
    canvas.removeEventListener("pointercancel", onPointerUp);
    canvas.removeEventListener("wheel", onWheel);
    canvas.removeEventListener("contextmenu", onContextMenu);
    window.removeEventListener("keydown", onKeyDown);
    window.removeEventListener("keyup", onKeyUp);
    window.removeEventListener("blur", onBlur);
  };
}
