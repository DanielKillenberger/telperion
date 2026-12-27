/* A square picture of the tree on the stage, for a sheet, a kept find and the
 * library's card: the renderer's own frame, so a tree opened looks as it did. */

import type { Stage } from "@telperion/render/rust-stage";
import { smallPicture } from "../small-picture";

/** Dusk. Cards and live trees look into the same clearing. */
export const clearing = {
  sunAzimuth: 91, sunElevation: 15, sunRed: 5.8, sunGreen: 4.48, sunBlue: 3.35,
  skyZenithRed: 0.012, skyZenithGreen: 0.028, skyZenithBlue: 0.054,
  skyHorizonRed: 0.025, skyHorizonGreen: 0.065, skyHorizonBlue: 0.083,
  groundRed: 0.004, groundGreen: 0.011, groundBlue: 0.012,
  groundDryRed: 0.018, groundDryGreen: 0.035, groundDryBlue: 0.026,
  groundVariation: 0.64, hazeDistance: 80, volumetricFog: 0,
};

/** Leave air around wide crowns in both the photograph and its live frame. */
export function margin(box: { left: number; right: number; top: number; bottom: number }, width: number) {
  const pad = (width - box.left - box.right) * 0.043;
  return { left: box.left + pad, right: box.right + pad, top: box.top + pad, bottom: box.bottom + pad };
}

/** Under what the library takes, in bytes and in pixels (`library/upload.ts`). */
const CARD_BYTES = 60_000, CARD_PX = 480;

/** Frames the subject in the middle square of the canvas, which is the part a picture keeps. */
export function square(stage: Stage, canvas: HTMLCanvasElement) {
  const { clientWidth: w, clientHeight: h } = canvas;
  const [x, y] = [Math.max(0, (w - h) / 2), Math.max(0, (h - w) / 2)];
  return stage.setFree(margin({ left: x, right: x, top: y, bottom: y }, w), false);
}

const blobOf = (from: HTMLCanvasElement) => new Promise<Blob>((resolve, reject) =>
  from.toBlob(blob => blob ? resolve(blob) : reject(Error("The picture could not be made."))));

/** The address of a picture of the canvas as it is, for the next tree to fade in under. */
export const whole = async (stage: Stage) => URL.createObjectURL(await stage.capture(blobOf));

/** The next frame, read. Once this resolves the stage can go on to another
 *  tree while the picture is still being made. The frame is read as a file: a
 *  browser without a screen hands a WebGPU canvas to `drawImage` empty. */
export const snap = (stage: Stage) => stage.capture(canvas => ({ made: blobOf(canvas) }));
export type Snap = Awaited<ReturnType<typeof snap>>;

/** The next frame's middle square, at most `size` pixels wide. */
export const shoot = async (stage: Stage, size: number) => cut(await snap(stage), size);

export async function cut({ made }: Snap, size: number, crop?: { left: number; top: number; side: number; width: number }): Promise<HTMLCanvasElement> {
  const whole = await createImageBitmap(await made);
  const scale = crop ? whole.width / crop.width : 1;
  const side = crop ? crop.side * scale : Math.min(whole.width, whole.height);
  const x = crop ? crop.left * scale : (whole.width - side) / 2;
  const y = crop ? crop.top * scale : (whole.height - side) / 2;
  const picture = document.createElement("canvas");
  picture.width = picture.height = Math.min(size, side);
  const ctx = picture.getContext("2d")!;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(whole, x, y, side, side, 0, 0, picture.width, picture.height);
  whole.close();
  if (blank(picture)) throw Error("The tree could not be drawn. The graphics card may have no room.");
  return picture;
}

/** Whether nothing was drawn, as when the card is out of memory: one flat colour, or nothing. */
function blank(canvas: HTMLCanvasElement): boolean {
  const small = document.createElement("canvas");
  small.width = small.height = 24;
  const ctx = small.getContext("2d")!;
  ctx.drawImage(canvas, 0, 0, 24, 24);
  const { data } = ctx.getImageData(0, 0, 24, 24);
  // A sky and a ground alone differ from top to bottom, never along a row.
  return !data.some((v, i) => i % 4 < 3 && i % 96 >= 4 && Math.abs(v - data[i - 4]) > 12);
}

export const encoded = (canvas: HTMLCanvasElement, quality: number, type = "image/webp") => new Promise<Blob>((resolve, reject) =>
  canvas.toBlob(blob => blob ? resolve(blob) : reject(Error("The picture could not be made.")), type, quality));

export const dataUrl = (blob: Blob) => new Promise<string>((resolve, reject) => {
  const reader = new FileReader();
  reader.onload = () => resolve(reader.result as string);
  reader.onerror = () => reject(Error("The picture could not be made."));
  reader.readAsDataURL(blob);
});

/** The tree on the stage as the library's card shows it, as sharp as its size allows. */
export async function card(stage: Stage, canvas: HTMLCanvasElement): Promise<Blob> {
  const was = stage.orbit();
  const free = square(stage, canvas);
  stage.frame();
  try {
    const picture = await shoot(stage, CARD_PX);
    return await smallPicture((type, quality) => encoded(picture, quality, type), CARD_BYTES, [0.85, 0.7, 0.55, 0.4, 0.2]);
  } finally {
    stage.setFree(free, false);
    if (was) stage.look(was);
  }
}
