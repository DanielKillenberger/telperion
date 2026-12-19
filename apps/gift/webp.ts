/* ------------------------------------------------------------------ *
 * LOSSLESS WEBP, WRITTEN HERE
 *
 * Safari cannot encode WebP from a canvas, and a lossy encoder mixes a
 * carving map's three channels through YUV. So the map is written here
 * as lossless WebP (VP8L): one gradient predictor over the whole image,
 * then a Huffman code per channel, no back-references. A smooth map
 * costs a few bits a pixel; every channel decodes exactly as it was.
 * ------------------------------------------------------------------ */

class Bits {
  bytes = new Uint8Array(1 << 16);
  length = 0;
  private acc = 0;
  private used = 0;
  write(value: number, count: number) {
    for (let i = 0; i < count; i++) {
      this.acc |= ((value >>> i) & 1) << this.used;
      if (++this.used === 8) this.flush();
    }
  }
  private flush() {
    if (this.length === this.bytes.length) {
      const grown = new Uint8Array(this.bytes.length * 2);
      grown.set(this.bytes);
      this.bytes = grown;
    }
    this.bytes[this.length++] = this.acc;
    this.acc = 0;
    this.used = 0;
  }
  get bitCount() { return this.length * 8 + this.used; }
  finish() {
    if (this.used) this.flush();
    return this.bytes.subarray(0, this.length);
  }
}

/** Huffman code lengths for `counts`, none longer than `limit`. */
export function codeLengths(counts: ArrayLike<number>, limit: number): Uint8Array {
  const lengths = new Uint8Array(counts.length);
  const used = Array.from(counts, (c, s) => [c, s] as const).filter(([c]) => c > 0);
  if (used.length === 1) lengths[used[0][1]] = 1;
  if (used.length < 2) return lengths;
  for (let shift = 0; ; shift++) {
    type Node = { weight: number; symbols: number[] };
    const nodes: Node[] = used.map(([c, s]) => ({ weight: Math.max(1, c >> shift), symbols: [s] }));
    lengths.fill(0);
    while (nodes.length > 1) {
      nodes.sort((a, b) => a.weight - b.weight);
      const [a, b] = nodes.splice(0, 2);
      for (const s of [...a.symbols, ...b.symbols]) lengths[s]++;
      nodes.push({ weight: a.weight + b.weight, symbols: [...a.symbols, ...b.symbols] });
    }
    if (Math.max(...lengths) <= limit) return lengths;
  }
}

/** Canonical codes for `lengths`, bit-reversed for the LSB-first stream. */
function codes(lengths: Uint8Array): Uint16Array {
  const out = new Uint16Array(lengths.length);
  let code = 0;
  for (let length = 1; length <= 15; length++) {
    for (let s = 0; s < lengths.length; s++) {
      if (lengths[s] !== length) continue;
      let reversed = 0;
      for (let i = 0; i < length; i++) reversed |= ((code >> i) & 1) << (length - 1 - i);
      out[s] = reversed;
      code++;
    }
    code <<= 1;
  }
  return out;
}

const ORDER = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

interface Code { lengths: Uint8Array; codes: Uint16Array }

/** Writes the prefix code for `counts` and returns it for the data. */
function prefixCode(bits: Bits, counts: ArrayLike<number>): Code {
  const symbols = Array.from(counts, (c, s) => (c > 0 ? s : -1)).filter(s => s >= 0);
  if (symbols.length <= 2 && symbols.every(s => s < 256)) {
    const [first = 0, second] = symbols;
    bits.write(1, 1);
    bits.write(symbols.length === 2 ? 1 : 0, 1);
    bits.write(first < 2 ? 0 : 1, 1);
    bits.write(first, first < 2 ? 1 : 8);
    if (second !== undefined) bits.write(second, 8);
    const lengths = new Uint8Array(counts.length);
    if (second !== undefined) lengths[first] = lengths[second] = 1;
    return { lengths, codes: codes(lengths) };
  }
  const lengths = codeLengths(counts, 15);
  const histogram = new Uint32Array(19);
  for (const length of lengths) histogram[length]++;
  const outer = codeLengths(histogram, 7);
  // A code of one length is one symbol; pair it with an unused one so the
  // outer code is a complete code of two one-bit symbols.
  if (outer.filter(Boolean).length === 1) outer[outer[0] ? 1 : 0] = 1;
  let count = 19;
  while (count > 4 && !outer[ORDER[count - 1]]) count--;
  bits.write(0, 1);
  bits.write(count - 4, 4);
  for (let i = 0; i < count; i++) bits.write(outer[ORDER[i]], 3);
  bits.write(0, 1); // every symbol's length follows
  const outerCodes = codes(outer);
  for (const length of lengths) bits.write(outerCodes[length], outer[length]);
  return { lengths, codes: codes(lengths) };
}

const clampByte = (v: number) => (v < 0 ? 0 : v > 255 ? 255 : v);

function header(rgba: Uint8Array | Uint8ClampedArray, width: number, height: number) {
  const residual = new Uint8Array(rgba.length);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;
      for (let c = 0; c < 4; c++) {
        const left = x ? rgba[i - 4 + c] : -1, top = y ? rgba[i - width * 4 + c] : -1;
        // Mode 12 (L + T − TL, clamped); the top row predicts from the
        // left, the left column from the top, the first pixel from black.
        const prediction = x && y ? clampByte(left + top - rgba[i - width * 4 - 4 + c])
          : x ? left : y ? top : c === 3 ? 255 : 0;
        residual[i + c] = (rgba[i + c] - prediction) & 0xff;
      }
    }
  }
  const bits = new Bits();
  bits.write(0x2f, 8);
  bits.write(width - 1, 14);
  bits.write(height - 1, 14);
  bits.write(0, 1); // no alpha hint
  bits.write(0, 3);
  // The predictor transform: one block of mode 12 over the whole image.
  bits.write(1, 1);
  bits.write(0, 2);
  const blockBits = 9;
  bits.write(blockBits - 2, 3);
  const blocks = Math.ceil(width / (1 << blockBits)) * Math.ceil(height / (1 << blockBits));
  bits.write(0, 1); // the sub-image has no colour cache
  for (const [size, symbol] of [[280, 12], [256, 0], [256, 0], [256, 255], [40, 0]]) {
    const counts = new Uint32Array(size);
    counts[symbol] = blocks;
    prefixCode(bits, counts);
  }
  bits.write(0, 1); // no further transform
  bits.write(0, 1); // no colour cache
  bits.write(0, 1); // one prefix code group
  const counts = [new Uint32Array(280), new Uint32Array(256), new Uint32Array(256), new Uint32Array(256)];
  for (let i = 0; i < residual.length; i += 4) {
    counts[0][residual[i + 1]]++;
    counts[1][residual[i]]++;
    counts[2][residual[i + 2]]++;
    counts[3][residual[i + 3]]++;
  }
  const tables = counts.map(c => prefixCode(bits, c));
  prefixCode(bits, Uint32Array.of(1, ...new Array(39).fill(0)));
  return { bits, residual, tables, counts };
}

/** Measure without writing the payload on every crop change. */
export function webPBytes(rgba: Uint8Array, width: number, height: number): number {
  const { bits, tables, counts } = header(rgba, width, height);
  let total = bits.bitCount;
  for (const [i, table] of tables.entries())
    for (let j = 0; j < table.lengths.length; j++) total += counts[i][j] * table.lengths[j];
  return 20 + Math.ceil(total / 16) * 2; // RIFF header and even-sized chunk
}

/** `rgba` (`width` × `height` RGBA8) as a lossless WebP file. */
export function encodeWebP(rgba: Uint8Array | Uint8ClampedArray, width: number, height: number): Uint8Array {
  const { bits, tables: [green, red, blue, alpha], residual } = header(rgba, width, height);
  for (let i = 0; i < residual.length; i += 4) {
    for (const [code, c] of [[green, 1], [red, 0], [blue, 2], [alpha, 3]] as const)
      bits.write(code.codes[residual[i + c]], code.lengths[residual[i + c]]);
  }
  const data = bits.finish();
  const chunk = data.length + (data.length & 1);
  const file = new Uint8Array(20 + chunk);
  const view = new DataView(file.buffer);
  file.set([..."RIFF"].map(ch => ch.charCodeAt(0)), 0);
  view.setUint32(4, 12 + chunk, true);
  file.set([..."WEBPVP8L"].map(ch => ch.charCodeAt(0)), 8);
  view.setUint32(16, data.length, true);
  file.set(data, 20);
  return file;
}
