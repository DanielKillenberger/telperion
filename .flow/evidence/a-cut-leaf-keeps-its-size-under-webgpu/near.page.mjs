/* A near tree with cut leaves, whole and close up, with the copies of its
 * outline the renderer makes ("before") and those the package brings ("after"),
 * and how many pixels of the two pictures differ. */
import { Box3, Color, DirectionalLight, HemisphereLight, PCFShadowMap, PerspectiveCamera, Scene, Vector3, WebGLRenderer } from "three";
import { WebGPURenderer } from "three/webgpu";
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "../../../packages/three/three.ts";

export async function near({ presetId, age, api }) {
  const engine = await TreeEngine.create(), family = structuredClone(presetById(presetId));
  if (age) family.age = age;
  const tree = engine.build(family, { surface: true, foliage: true }), size = 900;
  const renderer = new (api === "webgl" ? WebGLRenderer : WebGPURenderer)({ antialias: true, preserveDrawingBuffer: true });
  await renderer.init?.();
  renderer.setSize(size, size);
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  const pictures = {}, drawn = {}, lines = [];
  for (const when of ["before", "after"]) {
    const group = buildThreeTree(tree, family), scene = new Scene();
    group.traverse(({ material }) => { for (const m of [material].flat()) for (const map of [m?.map, m?.alphaMap]) if (map?.mipmaps?.length > 1 && when === "before") Object.assign(map, { mipmaps: [], generateMipmaps: true }); });
    await group.ready;
    scene.background = new Color(0xbfd4e6);
    const box = new Box3().setFromObject(group), high = box.max.y, sun = new DirectionalLight(0xffffff, 3);
    sun.position.set(high, 1.6 * high, high);
    sun.castShadow = true;
    sun.shadow.mapSize.set(4096, 4096);
    Object.assign(sun.shadow.camera, { left: -high, right: high, top: high, bottom: -high, far: 5 * high });
    scene.add(group, sun, new HemisphereLight(0xffffff, 0x556644, 1.2));
    for (const [view, away] of [["whole", 2.1 * high], ["close", box.max.z + 1.5]]) {
      const camera = new PerspectiveCamera(30, 1, 0.1, 10 * high);
      camera.position.set(0, view === "whole" ? high / 2 : 0.6 * high, away);
      camera.lookAt(new Vector3(0, view === "whole" ? high / 2 : 0.6 * high, 0));
      renderer.render(scene, camera);
      const flat = Object.assign(document.createElement("canvas"), { width: size, height: size }), pen = flat.getContext("2d");
      pen.drawImage(renderer.domElement, 0, 0, size, size);
      const now = pen.getImageData(0, 0, size, size).data;
      pictures[`${presetId}-${api}-${view}-${when}.png`] = flat.toDataURL("image/png");
      if (when === "before") { drawn[view] = now; continue; }
      let differ = 0, most = 0;
      for (let i = 0; i < now.length; i += 4) {
        const d = Math.max(...[0, 1, 2].map(c => Math.abs(now[i + c] - drawn[view][i + c])));
        differ += d > 8; most = Math.max(most, d);
      }
      lines.push(`${view}: ${(100 * differ / size ** 2).toFixed(2)} % of the pixels differ by more than 8 of 255, by ${most} at most`);
    }
  }
  return { pictures, lines };
}
