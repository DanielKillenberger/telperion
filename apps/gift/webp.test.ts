import { execFileSync } from "node:child_process";
import { describe, expect, it } from "vitest";
import { webpSize } from "../../library/gift-webp";
import { carvingMap, SIDE } from "./face";
import { codeLengths, encodeWebP } from "./webp";

function photo(): Float32Array {
  const tone = new Float32Array(SIDE * SIDE);
  let state = 7;
  for (let i = 0; i < tone.length; i++) {
    state = (state * 1103515245 + 12345) >>> 0;
    const [x, y] = [i % SIDE, Math.floor(i / SIDE)];
    tone[i] = 0.5 + 0.3 * Math.sin(x / 23) * Math.cos(y / 31) + 0.08 * (state / 2 ** 32 - 0.5);
  }
  return tone;
}

function ffmpeg(): boolean {
  try { execFileSync("ffmpeg", ["-version"], { stdio: "ignore" }); return true; } catch { return false; }
}

describe("lossless WebP", () => {
  it("limits code lengths and keeps every code complete", () => {
    const counts = Array.from({ length: 280 }, (_, s) => (s < 40 ? 2 ** Math.min(s, 30) : 0));
    const lengths = codeLengths(counts, 15);
    expect(Math.max(...lengths)).toBeLessThanOrEqual(15);
    const kraft = [...lengths].reduce((sum, l) => sum + (l ? 2 ** -l : 0), 0);
    expect(kraft).toBeCloseTo(1, 10);
  });

  it("writes a carving map the server admits, under its 256 KiB ceiling", () => {
    const file = encodeWebP(carvingMap(photo()), SIDE, SIDE);
    expect(webpSize(file, "face carving")).toEqual([SIDE, SIDE]);
    expect(file.length).toBeLessThan(256 * 1024);
  });

  it.runIf(ffmpeg())("decodes back to the exact bytes with libwebp", () => {
    const map = carvingMap(photo());
    const file = encodeWebP(map, SIDE, SIDE);
    const decoded = execFileSync("ffmpeg", ["-loglevel", "error", "-f", "webp_pipe", "-i", "pipe:0",
      "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1"], { input: file, maxBuffer: 1 << 24 });
    expect(decoded.length).toBe(map.length);
    expect(Buffer.compare(decoded, Buffer.from(map))).toBe(0);
    const odd = new Uint8Array(37 * 5 * 4).map((_, i) => (i * 97) & 0xff);
    const back = execFileSync("ffmpeg", ["-loglevel", "error", "-f", "webp_pipe", "-i", "pipe:0",
      "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1"], { input: encodeWebP(odd, 37, 5) });
    expect(Buffer.compare(back, Buffer.from(odd))).toBe(0);
  });
});
