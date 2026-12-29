/* How much of a leaf's outline each smaller copy on the card still holds: the
 * mean alpha, and the share a cut at a half keeps. `own` are the copies the
 * package brings, the others are what WebGPURenderer makes. */
import { DataTexture, LinearFilter, LinearMipmapLinearFilter } from "three";
import { WebGPURenderer } from "three/webgpu";
import { TreeEngine, presetById } from "telperion";
import { outline } from "../../../packages/three/three.ts";

export async function copies({ presetId }) {
  const engine = await TreeEngine.create(), family = structuredClone(presetById(presetId));
  family.age = 6;
  const { mask } = engine.build(family, { foliage: true }).foliage, renderer = new WebGPURenderer();
  await renderer.init();
  const { device } = renderer.backend, said = {};
  const made = Object.assign(new DataTexture(mask.texels, mask.edge, mask.edge), { magFilter: LinearFilter, minFilter: LinearMipmapLinearFilter, generateMipmaps: true, needsUpdate: true });
  for (const [name, map] of [["own", outline(mask)], ["three", made]]) {
    renderer.initTexture(map);
    const texture = renderer.backend.get(map).texture;
    said[name] = [];
    for (let level = 0; level < texture.mipLevelCount; level++) {
      const edge = Math.max(1, mask.edge >> level), row = Math.ceil(4 * edge / 256) * 256;
      const buffer = device.createBuffer({ size: row * edge, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ }), encoder = device.createCommandEncoder();
      encoder.copyTextureToBuffer({ texture, mipLevel: level }, { buffer, bytesPerRow: row }, [edge, edge]);
      device.queue.submit([encoder.finish()]);
      await buffer.mapAsync(GPUMapMode.READ);
      const all = new Uint8Array(buffer.getMappedRange());
      let sum = 0, kept = 0;
      for (let y = 0; y < edge; y++) for (let x = 0; x < edge; x++) { const a = all[y * row + 4 * x + 3]; sum += a / 255; kept += a >= 128; }
      said[name].push([edge, +(sum / edge ** 2).toFixed(3), +(kept / edge ** 2).toFixed(3)]);
    }
  }
  return Object.entries(said).map(([name, levels]) => `${name}: ${levels.map(l => l.join(" ")).join(" | ")}`);
}
