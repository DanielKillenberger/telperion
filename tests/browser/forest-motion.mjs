import { forestCapture } from "./forest-capture.mjs";

// Fixed outward leg. Integrate a sine velocity ramp over either outer fifth.
export function turnPose(keys, groundAt, frame) {
  const u = frame / 180;
  const r = 0.4 / Math.PI;
  const x = Math.min(u, 1 - u);
  const d = (x < 0.2 ? r * (1 - Math.cos(x / r)) : r + (x - 0.2)) / (0.6 + 2 * r);
  const t = u <= 0.5 ? d : 1 - d;
  const [x0, z, heading, rise] = keys[0].map((a, i) =>
    (1 - t) * (1 - 2 * t) * a + 4 * t * (1 - t) * keys[1][i] + t * (2 * t - 1) * keys[2][i]);
  const y = groundAt(x0, z) + 1.6;
  const h = heading * Math.PI / 180;
  return [[x0, y, z], [x0 + 12 * Math.sin(h), y + rise, z + 12 * Math.cos(h)]];
}

/** Run on the loaded 1× creek with animation paused. Supply the page's
 * pose setter and one synchronous tick returning its draw stats (JSON)
 * to keep streaming detail. Omit both to hold the uploaded detail fixed.
 * Append each RGB24 result to one file for scripts/check-forest-motion.py. */
export async function captureForestTurn({
  canvas, renderer, nearWind, creek, groundAt, write,
  pose = (eye, target) => renderer.setCamera(...eye, ...target),
  draw: tick,
}) {
  if (canvas.width !== 2560 || canvas.height !== 1440) throw Error("Expected 2560 × 1440");
  const { device } = canvas.getContext("webgpu").getConfiguration();
  const draw = tick ?? (() => renderer.draw());
  renderer.setLodFrozen(false);
  renderer.setScene(JSON.stringify({ ...creek.light, windStrength: 0 }));
  renderer.setWindField(false);
  renderer.setWindTime(0);
  renderer.setPixelOffset(0, 0);
  await nearWind.settle();
  const capture = forestCapture(canvas, {
    setPixelOffset: (x, y) => renderer.setPixelOffset(x, y), draw,
  }, nearWind);
  try {
    const point = frame => pose(...turnPose(creek.path, groundAt, frame));
    point(0);
    for (let i = 0; i < 42; i++) {
      draw();
      await device.queue.onSubmittedWorkDone();
    }
    for (let frame = 96; frame <= 180; frame++) {
      if (!tick && frame === 150) {
        if (renderer.hasPendingHeroes()) throw Error("Detail still uploading");
        renderer.setLodFrozen(true);
      }
      point(frame);
      if (frame < 150) {
        if (JSON.parse(draw()).skipped) throw Error("Skipped motion warmup");
        await device.queue.onSubmittedWorkDone();
      } else {
        const { rgb } = await capture.read(false);
        await write(rgb);
      }
    }
  } finally {
    capture.dispose();
    if (!tick) renderer.setLodFrozen(false);
  }
}
