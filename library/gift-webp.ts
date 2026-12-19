/* A gift's images are still WebP files a browser canvas wrote: lossy or
 * lossless, with an optional extended header, alpha and colour profile,
 * never animated. Every chunk is walked and the frame's own size read,
 * so the bytes R2 keeps are an image of the size the caller claims. */
import { Refusal } from "./schema";

const fourcc = (view: DataView, at: number) =>
  String.fromCharCode(view.getUint8(at), view.getUint8(at + 1), view.getUint8(at + 2), view.getUint8(at + 3));
const ALLOWED = new Set(["VP8X", "ICCP", "ALPH", "VP8 ", "VP8L", "EXIF", "XMP "]);

/** The width and height of one still WebP, or a refusal naming `what`. */
export function webpSize(bytes: Uint8Array, what: string): [number, number] {
  const invalid = new Refusal(`Expected one still WebP ${what}`);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  if (bytes.length < 30 || fourcc(view, 0) !== "RIFF" || view.getUint32(4, true) !== bytes.length - 8 ||
      fourcc(view, 8) !== "WEBP") throw invalid;
  let canvas: [number, number] | null = null, frame: [number, number] | null = null;
  for (let at = 12; at < bytes.length;) {
    if (at + 8 > bytes.length) throw invalid;
    const name = fourcc(view, at), size = view.getUint32(at + 4, true), data = at + 8;
    if (!ALLOWED.has(name) || data + size > bytes.length) throw invalid;
    if (name === "VP8X") {
      if (at !== 12 || size !== 10 || (bytes[data] & 0x02)) throw invalid;
      const side = (i: number) => 1 + view.getUint16(i, true) + (bytes[i + 2] << 16);
      canvas = [side(data + 4), side(data + 7)];
    } else if (name === "VP8 " || name === "VP8L") {
      if (frame) throw invalid;
      frame = name === "VP8 " ? lossy(view, data, size) : lossless(view, data, size);
      if (!frame || !frame[0] || !frame[1]) throw invalid;
    } else if (!canvas) throw invalid;
    at = data + size + (size & 1);
    if (at > bytes.length) throw invalid;
  }
  if (!frame || (canvas && (canvas[0] !== frame[0] || canvas[1] !== frame[1]))) throw invalid;
  return frame;
}

function lossy(view: DataView, data: number, size: number): [number, number] | null {
  if (size < 10 || (view.getUint8(data) & 1) || view.getUint8(data + 3) !== 0x9d ||
      view.getUint8(data + 4) !== 0x01 || view.getUint8(data + 5) !== 0x2a) return null;
  return [view.getUint16(data + 6, true) & 0x3fff, view.getUint16(data + 8, true) & 0x3fff];
}

function lossless(view: DataView, data: number, size: number): [number, number] | null {
  if (size < 5 || view.getUint8(data) !== 0x2f) return null;
  const bits = view.getUint32(data + 1, true);
  return [1 + (bits & 0x3fff), 1 + ((bits >>> 14) & 0x3fff)];
}
