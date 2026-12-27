import { Refusal, submission } from "./schema";

const jsonLimit = 32 * 1024;
const imageLimit = 60 * 1024;
const sideLimit = 512;

// Chrome may prepend an extended canvas header and a colour profile.
// Require a single opaque key frame and check the actual frame dimensions.
function checkWebP(bytes: Uint8Array) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  const invalid = new Refusal("Expected one opaque WebP portrait");
  if (bytes.length <= 30 || view.getUint32(4, true) !== bytes.length - 8 ||
      view.getUint32(8) !== 0x57454250) throw invalid;
  let at = 12;
  if (view.getUint32(at) === 0x56503858) {
    if (bytes.length < 38 || view.getUint32(16, true) !== 10 || view.getUint32(20) !== 0x20000000 ||
        view.getUint32(30) !== 0x49434350) throw invalid;
    const profile = view.getUint32(34, true);
    at = 38 + profile + (profile & 1);
  }
  if (bytes.length <= at + 18 || view.getUint32(at) !== 0x56503820 ||
      view.getUint32(at + 4, true) + (bytes[at + 4] & 1) !== bytes.length - at - 8 ||
      (bytes[at + 8] & 1) || bytes[at + 11] !== 157 || bytes[at + 12] !== 1 || bytes[at + 13] !== 42)
    throw invalid;
  for (const axis of [0, 1]) {
    const side = view.getUint16(at + 14 + 2 * axis, true);
    if (!side || side > sideLimit) throw new Refusal("The picture must fit within 512 × 512");
    if (at !== 12 && (view.getUint32(24 + 3 * axis, true) & 0xffffff) !== side - 1) throw invalid;
  }
}

// Safari writes no WebP. Walk every segment: one frame of 8-bit samples with
// its scans, no other picture beside it or in its metadata, and nothing after
// the end of it.
function checkJpeg(bytes: Uint8Array) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  const invalid = new Refusal("Expected one JPEG portrait");
  let at = 2, frames = 0, scans = 0;
  for (;;) {
    if (at + 2 > bytes.length || bytes[at] !== 0xff) throw invalid;
    const marker = bytes[at + 1];
    if (marker === 0xd9) {
      if (at + 2 !== bytes.length || frames !== 1 || !scans) throw invalid;
      return;
    }
    if (at + 4 > bytes.length) throw invalid;
    const length = view.getUint16(at + 2), next = at + 2 + length;
    if (length < 2 || next > bytes.length) throw invalid;
    const segment = bytes.subarray(at + 4, next);
    // The frame: baseline, extended or progressive, grey or in colour.
    if (marker >= 0xc0 && marker <= 0xc2) {
      if (bytes[at + 4] !== 8 || ![1, 3].includes(bytes[at + 9]) || length !== 8 + 3 * bytes[at + 9]) throw invalid;
      for (const side of [view.getUint16(at + 5), view.getUint16(at + 7)]) {
        if (!side) throw invalid;
        if (side > sideLimit) throw new Refusal("The picture must fit within 512 × 512");
      }
      frames++;
    } else if (marker === 0xfe || (marker & 0xf0) === 0xe0) {
      // Metadata may hold a thumbnail: a header that is more than JFIF's own fields, or a JPEG of its own.
      const plain = String.fromCharCode(...segment.subarray(0, 5)) === "JFIF\0" && segment.length === 14 && !segment[12] && !segment[13];
      if (marker === 0xe0 && !plain || segment.some((byte, i) => byte === 0xff && segment[i + 1] === 0xd8 && segment[i + 2] === 0xff)) throw invalid;
    } else if (![0xc4, 0xda, 0xdb, 0xdd].includes(marker)) throw invalid;
    at = next;
    if (marker !== 0xda) continue;
    if (frames !== 1 || !segment[0] || length !== 6 + 2 * segment[0]) throw invalid;
    scans++;
    // A scan runs to the next marker that is neither a stuffed byte nor a restart.
    while (at + 1 < bytes.length && (bytes[at] !== 0xff || !bytes[at + 1] || bytes[at + 1] >> 3 === 26)) at++;
    // No restart comes before the first data of a scan.
    if (at === next || bytes[next] === 0xff && bytes[next + 1]) throw invalid;
  }
}

/** The ending of the picture's name in the library, once it has been checked. */
function checked(image: Uint8Array): "webp" | "jpg" {
  if (image[0] === 0xff && image[1] === 0xd8) { checkJpeg(image); return "jpg"; }
  if (String.fromCharCode(...image.subarray(0, 4)) !== "RIFF") throw new Refusal("Expected a WebP or JPEG portrait");
  checkWebP(image);
  return "webp";
}

export async function upload(request: Request) {
  // A byte length separates UTF-8 JSON from its single binary thumbnail.
  const length = Number(request.headers.get("X-Tree-Bytes"));
  if (length > jsonLimit) throw new Refusal("JSON exceeds 32 KiB", 413);
  if (!Number.isInteger(length) || length <= 0 || !request.body) throw new Refusal("Missing X-Tree-Bytes");
  const bytes = new Uint8Array(length + imageLimit);
  const reader = request.body.getReader();
  let used = 0;
  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    if (used + value.length > bytes.length) {
      void reader.cancel();
      throw new Refusal("Picture exceeds 60 KiB", 413);
    }
    bytes.set(value, used);
    used += value.length;
  }
  const image = bytes.slice(length, used);
  const ending = checked(image);
  let json;
  try { json = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, length))); }
  catch { throw new Refusal("Invalid tree JSON"); }
  return { tree: submission(json), image, ending };
}
