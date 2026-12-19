/// <reference types="vite/client" />
import { FaceLandmarker, FilesetResolver } from "@mediapipe/tasks-vision";
import wasmLoaderPath from "../../node_modules/@mediapipe/tasks-vision/wasm/vision_wasm_internal.js?url";
import wasmBinaryPath from "../../node_modules/@mediapipe/tasks-vision/wasm/vision_wasm_internal.wasm?url";
import scalarLoader from "../../node_modules/@mediapipe/tasks-vision/wasm/vision_wasm_nosimd_internal.js?url";
import scalarBinary from "../../node_modules/@mediapipe/tasks-vision/wasm/vision_wasm_nosimd_internal.wasm?url";
import { carvingMap, SIDE, type Mesh } from "./face";

async function load() {
  const files = await FilesetResolver.isSimdSupported()
    ? { wasmLoaderPath, wasmBinaryPath }
    : { wasmLoaderPath: scalarLoader, wasmBinaryPath: scalarBinary };
  return FaceLandmarker.createFromOptions(files, {
    baseOptions: { modelAssetPath: "/models/face_landmarker.task", delegate: "CPU" },
    runningMode: "IMAGE",
    numFaces: 1,
  });
}

let pending: Promise<FaceLandmarker> | undefined;
export function prepareFace() {
  return pending ??= load().catch(() => {
    pending = undefined;
    throw Error("Couldn’t load the face model. Please try again.");
  });
}

interface Portrait {
  image: OffscreenCanvas;
  mesh: Mesh;
}

export async function portrait(file: Blob): Promise<Portrait> {
  const detector = await prepareFace();
  const bitmap = await createImageBitmap(file, { imageOrientation: "from-image" })
    .catch(() => { throw Error("That photo couldn’t be read. Try a JPEG or PNG."); });
  try {
    const { width, height } = bitmap;
    const ratio = Math.min(1, 1024 / Math.max(width, height));
    const input = new OffscreenCanvas(Math.round(width * ratio), Math.round(height * ratio));
    input.getContext("2d")!.drawImage(bitmap, 0, 0, input.width, input.height);
    const landmarks = detector.detect(input).faceLandmarks[0];
    if (!landmarks) throw Error("No face found. Try a closer, front-facing portrait.");

    // Use one transform for pixels and mesh. MediaPipe gives z in units of image width.
    const points = landmarks.slice(0, 468).map(p => ({ x: p.x * width, y: p.y * height, z: p.z * width }));
    const left = points[33], right = points[263];
    const roll = Math.atan2(right.y - left.y, right.x - left.x);
    const align = new DOMMatrix().rotate(-roll * 180 / Math.PI);
    const upright = points.map(p => align.transformPoint(p));
    const xs = upright.map(p => p.x), ys = upright.map(p => p.y);
    const cx = (Math.min(...xs) + Math.max(...xs)) / 2;
    const cy = (Math.min(...ys) + Math.max(...ys)) / 2;
    const scale = SIDE * 0.75 / Math.max(Math.max(...ys) - Math.min(...ys), Math.max(...xs) - Math.min(...xs));
    const image = new OffscreenCanvas(SIDE, SIDE);
    const ctx = image.getContext("2d")!;
    ctx.translate(SIDE / 2, SIDE * 0.54);
    ctx.scale(scale, scale);
    ctx.translate(-cx, -cy);
    ctx.transform(align.a, align.b, align.c, align.d, 0, 0);
    ctx.drawImage(bitmap, 0, 0);
    const transform = ctx.getTransform();
    const points2d = points.map(p => transform.transformPoint(p));
    const mesh = {
      points: points2d.map(p => ({ x: p.x, y: p.y, z: p.z * scale })),
      triangles: FaceLandmarker.FACE_LANDMARKS_TESSELATION.map(e => e.start),
      outline: FaceLandmarker.FACE_LANDMARKS_FACE_OVAL.map(e => e.start),
    };
    return { image, mesh };
  } finally {
    bitmap.close();
  }
}

export function carvePortrait({ image, mesh }: Portrait) {
  const data = image.getContext("2d")!.getImageData(0, 0, SIDE, SIDE).data;
  const tone = new Float32Array(SIDE * SIDE);
  for (let i = 0; i < tone.length; i++) {
    tone[i] = (0.2126 * data[i * 4] + 0.7152 * data[i * 4 + 1] + 0.0722 * data[i * 4 + 2]) / 255;
  }
  const texture = new OffscreenCanvas(SIDE, SIDE);
  const pixels = new Uint8ClampedArray(carvingMap(tone, mesh));
  texture.getContext("2d", { willReadFrequently: true })!.putImageData(new ImageData(pixels, SIDE), 0, 0);
  return texture;
}
