/** Only for a disposable worker choosing random phone cards. Growth and
 * packing are synchronous, so a JS poll would first run after the spike.
 * Give this instance's own Wasm memory a maximum, checked by the browser
 * on each grow. Leave the shipped module and all other instances alone. */
export function phonePreview(bytes: Uint8Array) {
  const pages = 500 * 16; // 500 MiB in 64 KiB pages, encoded in two bytes.
  let at = 8; // past magic and version
  while (at < bytes.length) {
    const id = bytes[at++];
    let length = 0, shift = 0;
    // Wasm section sizes are unsigned LEB128.
    for (;;) {
      if (at >= bytes.length || shift > 28) throw Error("Malformed Wasm section size");
      const byte = bytes[at++];
      length += (byte & 127) * 2 ** shift;
      if (byte < 128) break;
      shift += 7;
    }
    if (id === 5) {
      // One ordinary memory, no previous maximum, one-byte minimum.
      if (shift !== 0 || length !== 3 || bytes[at] !== 1 || bytes[at + 1] !== 0 || at + 3 > bytes.length || bytes[at + 2] >= 128)
        throw Error("Unexpected memory declaration in the phone preview module");
      const result = new Uint8Array(bytes.length + 2);
      result.set(bytes.subarray(0, at - 1));
      result.set([5, 1, 1, bytes[at + 2], (pages & 127) | 128, pages >> 7], at - 1);
      result.set(bytes.subarray(at + 3), at + 5);
      return result;
    }
    at += length;
  }
  throw Error("No memory declaration in the phone preview module");
}
