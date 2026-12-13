import { Refusal, submission } from "./schema";

const jsonLimit = 32 * 1024;
const imageLimit = 60 * 1024;

// Chrome may prepend an extended canvas header and a colour profile.
// Require a single opaque key frame and check the actual frame dimensions.
function checkWebP(bytes: Uint8Array) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  const invalid = new Refusal("Expected one opaque WebP portrait");
  if (bytes.length <= 30 || view.getUint32(0) !== 0x52494646 || view.getUint32(4, true) !== bytes.length - 8 ||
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
    if (!side || side > 512) throw new Refusal("WebP must fit within 512 × 512");
    if (at !== 12 && (view.getUint32(24 + 3 * axis, true) & 0xffffff) !== side - 1) throw invalid;
  }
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
      throw new Refusal("WebP exceeds 60 KiB", 413);
    }
    bytes.set(value, used);
    used += value.length;
  }
  const image = bytes.slice(length, used);
  checkWebP(image);
  let json;
  try { json = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, length))); }
  catch { throw new Refusal("Invalid tree JSON"); }
  return { tree: submission(json), image };
}
