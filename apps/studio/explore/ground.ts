/** Read a small copy once on image load. The same colour separation as
 * #clearing-sky leaves the lit crown and trunk. Ignore the dark ground
 * and isolated pixels. A wide crown takes precedence over filling height.
 * Translate and scale the entire photograph together, including its shadow. */
export function framing(data: Uint8ClampedArray, side: number) {
  let top = side, foot = 0, radius = 0;
  for (let y = 0; y < side; y++) {
    let count = 0;
    for (let x = 0; x < side; x++) {
      const i = 4 * (y * side + x);
      const r = data[i], g = data[i + 1], b = data[i + 2];
      if ((r < 65 && g < 80) || 7 * r + g < 5 * b + 40) continue;
      radius = Math.max(radius, Math.abs(x - side / 2));
      count++;
    }
    if (count < 2) continue;
    foot = y + 1;
    top = Math.min(top, y);
  }
  if (foot < .6 * side || top >= foot) return null;
  const scale = Math.min(1.18, .82 * side / (foot - top), .49 * side / radius);
  const shift = .88 - (.5 + (foot / side - .5) * scale);
  return { scale, shift };
}

export function align(image: HTMLImageElement) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 128;
  const ctx = canvas.getContext("2d")!;
  ctx.drawImage(image, 0, 0, 128, 128);
  const box = framing(ctx.getImageData(0, 0, 128, 128).data, 128);
  image.style.transform = box ? `translateY(${box.shift * 100}%) scale(${box.scale})` : "";
}
