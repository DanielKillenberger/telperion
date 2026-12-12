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

type CameraMode = "orbit" | "look";

const LOOK_LIMIT = (82 * Math.PI) / 180;
const LOOK_PER_PX = Math.PI / 900;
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
  const distance = Math.hypot(dx, dy, dz) || MIN_DISTANCE;
  const flat = Math.hypot(dx, dz);
  return {
    target: pose.target,
    yaw: Math.atan2(dx, dz),
    elevation: Math.atan2(dy, flat),
    distance,
  };
}

function forwardOf(cam: GroveCamera): Vec3 {
  const flat = Math.cos(cam.elevation);
  return [-flat * Math.sin(cam.yaw), -Math.sin(cam.elevation), -flat * Math.cos(cam.yaw)];
}

function cameraAxes(cam: GroveCamera) {
  const sin = Math.sin(cam.yaw);
  const cos = Math.cos(cam.yaw);
  const tilt = Math.sin(cam.elevation);
  const right: Vec3 = [cos, 0, -sin];
  const up: Vec3 = [-tilt * sin, Math.cos(cam.elevation), -tilt * cos];
  return { right, up };
}

export function eyeOfCamera(cam: GroveCamera): Vec3 {
  const f = forwardOf(cam);
  return [
    cam.target[0] - cam.distance * f[0],
    Math.max(MIN_EYE_Y, cam.target[1] - cam.distance * f[1]),
    cam.target[2] - cam.distance * f[2],
  ];
}

/** Only the eye has a floor. The point we look at can be underground. */
function translate(cam: GroveCamera, dx: number, dy: number, dz: number): GroveCamera {
  const lift = Math.max(dy, MIN_EYE_Y - eyeOfCamera(cam)[1]);
  return { ...cam, target: [cam.target[0] + dx, cam.target[1] + lift, cam.target[2] + dz] };
}

export function lookDrag(cam: GroveCamera, dx: number, dy: number): GroveCamera {
  const eye = eyeOfCamera(cam);
  const next = {
    ...cam,
    yaw: cam.yaw - dx * LOOK_PER_PX,
    elevation: clamp(cam.elevation + dy * LOOK_PER_PX, -LOOK_LIMIT, LOOK_LIMIT),
  };
  return { ...next, target: aimFromEye(eye, next) };
}

export function aimFromEye(eye: Vec3, cam: GroveCamera): Vec3 {
  const f = forwardOf(cam);
  return [
    eye[0] + f[0] * cam.distance,
    eye[1] + f[1] * cam.distance,
    eye[2] + f[2] * cam.distance,
  ];
}

export function dollyWheel(cam: GroveCamera, deltaY: number): GroveCamera {
  const f = forwardOf(cam);
  const metres = -deltaY / 100;
  return translate(cam, metres * f[0], metres * f[1], metres * f[2]);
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

export function panDrag(
  cam: GroveCamera,
  dx: number,
  dy: number,
  mode: CameraMode = "orbit",
): GroveCamera {
  const step = cam.distance * PAN_PER_PX;
  const { right, up } = cameraAxes(cam);
  const x = (up[0] * dy - right[0] * dx) * step;
  const y = up[1] * dy * step;
  const z = (up[2] * dy - right[2] * dx) * step;
  if (mode === "look") return translate(cam, x, y, z);
  const target: Vec3 = [
    cam.target[0] + x,
    Math.max(0.2, cam.target[1] + y),
    cam.target[2] + z,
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
export function flyStep(
  cam: GroveCamera,
  keys: ReadonlySet<string>,
  dtSec: number,
  mode: CameraMode = "orbit",
): GroveCamera {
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

  // A Grove pan can put the orbit below the floor. Use the actual eye
  // for flight so W follows the visible ray even when its height clamps.
  const eye = eyeOfCamera(cam);
  const fx = cam.target[0] - eye[0];
  const fy = cam.target[1] - eye[1];
  const fz = cam.target[2] - eye[2];
  const length = Math.hypot(fx, fy, fz) || 1;
  const forward: Vec3 = [fx / length, fy / length, fz / length];
  const { right, up } = cameraAxes(cam);
  const vertical: Vec3 = mode === "look" ? up : [0, 1, 0];
  const boost = keys.has("ShiftLeft") || keys.has("ShiftRight") ? 2.4 : 1.0;
  const speed = clamp(cam.distance * 0.45, 10, 110) * boost;
  const mx = forward[0] * fwd + right[0] * strafe + vertical[0] * lift;
  const my = forward[1] * fwd + vertical[1] * lift;
  const mz = forward[2] * fwd + right[2] * strafe + vertical[2] * lift;
  const step = speed * dtSec / (Math.hypot(mx, my, mz) || 1);
  return translate(cam, mx * step, my * step, mz * step);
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

/** Binds orbit or free-look, pan pointer drag, two-finger pinch/pan, wheel zoom, and WASD+QE fly keys. */
export function bindGroveInput(
  canvas: HTMLCanvasElement,
  getCamera: () => GroveCamera,
  setCamera: (next: GroveCamera) => void,
  keys: Set<string>,
  mode: CameraMode = "orbit",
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
        next = panDrag(next, midX - pinchMidX, midY - pinchMidY, mode);
        next = mode === "look"
          ? dollyWheel(next, pinchDist - dist)
          : zoomPinch(next, pinchDist / dist);
      }
      pinchMidX = midX;
      pinchMidY = midY;
      pinchDist = dist;
      setCamera(next);
      return;
    }
    const cam = getCamera();
    if (panMode || e.shiftKey) setCamera(panDrag(cam, dx, dy, mode));
    else setCamera(mode === "look" ? lookDrag(cam, dx, dy) : orbitDrag(cam, dx, dy));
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
    if (mode === "look") {
      const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? canvas.clientHeight : 1;
      setCamera(dollyWheel(getCamera(), e.deltaY * unit));
    } else {
      setCamera(zoomWheel(getCamera(), e.deltaY));
    }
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
