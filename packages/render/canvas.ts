/** Changing either canvas dimension clears the picture, even if the value
 * didn't change. Keep it intact on an unchanged ResizeObserver callback. */
export function sizeCanvas(
  canvas: HTMLCanvasElement,
  maxRatio = 2,
  maxPixels = Infinity,
  pixelCountScale = 1,
) {
  const ratio = Math.min(window.devicePixelRatio || 1, maxRatio);
  const w = Math.max(1, Math.round((canvas.clientWidth || 1) * ratio));
  const h = Math.max(1, Math.round((canvas.clientHeight || 1) * ratio));
  const scale = Math.sqrt(Math.min(1, maxPixels / (w * h)) * pixelCountScale);
  const width = Math.max(1, Math.round(w * scale));
  const height = Math.max(1, Math.round(h * scale));
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
}
