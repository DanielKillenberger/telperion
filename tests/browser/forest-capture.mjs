/** In the page, after stopping its animation loop and settling detail.
 * The caller sets the camera and wind time once per pose. The four draws
 * use that same state. A canvas can supply the graded picture only, so
 * combine samples in linear display light, like the renderer's MSAA resolve. */
export function forestCapture(canvas, renderer, nearWind) {
  const context = canvas.getContext('webgpu');
  const config = context.getConfiguration();
  const { device, format } = config;
  if (!['rgba8unorm', 'bgra8unorm'].includes(format)) throw Error('Expected an 8-bit canvas');
  const { width, height } = canvas;
  const stride = Math.ceil(width / 64) * 256;
  const staging = device.createBuffer({
    size: height * stride, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
  });
  context.configure({ ...config, usage: config.usage | GPUTextureUsage.COPY_SRC });
  const bgra = format === 'bgra8unorm';
  const linear = Float32Array.from({ length: 256 }, (_, i) => {
    const c = i / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  const srgb = Uint8ClampedArray.from({ length: 65536 }, (_, i) => {
    const c = i / 65535;
    return 255 * (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);
  });
  const sum = new Float32Array(width * height * 3);
  const offsets = [[-.25, -.25], [.25, -.25], [-.25, .25], [.25, .25]];

  async function sample(x, y) {
    renderer.setPixelOffset(x, y);
    const stats = JSON.parse(renderer.draw());
    if (stats.skipped) throw Error('The picture was not ready');
    const encoder = device.createCommandEncoder();
    encoder.copyTextureToBuffer({ texture: context.getCurrentTexture() },
      { buffer: staging, bytesPerRow: stride }, [width, height]);
    device.queue.submit([encoder.finish()]);
    await staging.mapAsync(GPUMapMode.READ);
    try {
      const source = new Uint8Array(staging.getMappedRange());
      let to = 0;
      for (let row = 0; row < height; row++) {
        let p = row * stride;
        for (let col = 0; col < width; col++, p += 4) {
          sum[to++] += linear[source[p + (bgra ? 2 : 0)]];
          sum[to++] += linear[source[p + 1]];
          sum[to++] += linear[source[p + (bgra ? 0 : 2)]];
        }
      }
    } finally { staging.unmap(); }
    return stats;
  }

  return {
    async read(average = true) {
      if (width !== canvas.width || height !== canvas.height) throw Error('Canvas size changed');
      await nearWind.settle();
      const poses = average ? offsets : [[0, 0]];
      sum.fill(0);
      const draws = [];
      try {
        for (const [x, y] of poses) draws.push(await sample(x, y));
      } finally { renderer.setPixelOffset(0, 0); }
      const rgb = new Uint8Array(sum.length);
      const scale = 65535 / poses.length;
      for (let i = 0; i < sum.length; i++) rgb[i] = srgb[Math.round(sum[i] * scale)];
      return { width, height, rgb, draws };
    },
    dispose() {
      staging.destroy();
      context.configure(config);
    },
  };
}
