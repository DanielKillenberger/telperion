/* The page half of low-sun.mjs: the area of the shadow the step before casts
 * and of the one the far step casts, seen from overhead, and both views. */
import { AmbientLight, Color, DirectionalLight, Matrix4, Mesh, MeshStandardMaterial, OrthographicCamera, PCFShadowMap, PerspectiveCamera, PlaneGeometry, Scene, WebGLRenderer } from "three";
import { TreeEngine, presetById } from "telperion";
import { ThreeForest } from "/packages/three/forest.ts";

const WIDTH = 960, HEIGHT = 540, PICTURE = 1080, SUN = 15 * Math.PI / 180;

export async function low({ presetId, age }) {
  const engine = await TreeEngine.create(), family = structuredClone(presetById(presetId));
  family.age = age;
  const output = engine.build(family, { surface: true, foliage: true, steps: true }), { levels } = output.steps, only = levels.filter(level => !level.far);
  const first = levels[levels.length - only.length - 1], corners = first.foliage.indices.length + first.wood.indices.length;
  let tall = 0;
  for (const { positions } of only[0] ? [only[0].foliage, only[0].wood] : []) for (let i = 1; i < positions.length; i += 3) tall = Math.max(tall, positions[i]);
  const long = tall / Math.tan(SUN), reach = 0.6 * (long + tall);
  const renderer = new WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  const sheet = new OffscreenCanvas(2 * WIDTH, HEIGHT), context = sheet.getContext("2d"), areas = [], drawn = [];
  let away = 0;
  for (const [k, kept] of [levels, only].entries()) {
    const scene = new Scene(), forest = new ThreeForest([{ family, output: { ...output, steps: { ...output.steps, levels: kept } } }], { maps: false });
    await forest.ready;
    scene.background = new Color(0.62, 0.72, 0.84);
    forest.plant(0, new Matrix4());
    const sun = new DirectionalLight(0xffffff, 3);
    sun.castShadow = true;
    sun.shadow.mapSize.set(4096, 4096);
    sun.target.position.set(long / 2, 0, 0);
    sun.position.set(-Math.cos(SUN), Math.sin(SUN), 0).multiplyScalar(2 * reach).add(sun.target.position);
    Object.assign(sun.shadow.camera, { left: -tall, right: tall, top: 1.2 * tall, bottom: -1.2 * tall, near: 0.1, far: 4 * reach });
    const ground = new Mesh(new PlaneGeometry(40 * tall, 40 * tall).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x9aa070, roughness: 1 }));
    ground.receiveShadow = true;
    scene.add(ground, sun, sun.target, new AmbientLight(0xffffff, 1), forest);
    const camera = new PerspectiveCamera(45, WIDTH / HEIGHT, 0.5, 5000);
    const counts = () => forest.children.filter(m => m.visible && m.count).reduce((n, m) => n + m.geometry.index.count, 0);
    const stand = () => {
      camera.position.set(0, 0.15 * away, away);
      camera.lookAt(long / 3, 0, 0);
      camera.updateMatrixWorld();
      forest.update(camera, PICTURE);
    };
    if (!k) do { away += 1; stand(); } while (counts() !== corners && away < 3000);
    stand();
    drawn.push(counts() / 3);
    // Drawn larger than a game would, to see what changes.
    camera.zoom = 0.6 * away / long;
    camera.updateProjectionMatrix();
    renderer.setSize(WIDTH, HEIGHT);
    renderer.render(scene, camera);
    context.drawImage(renderer.domElement, (1 - k) * WIDTH, 0);
    // From overhead, the tree itself unseen: how much of the ground lies dark.
    const wide = 0.7 * (long + tall), over = new OrthographicCamera(-wide, wide, tall, -tall, 0.1, 1000);
    over.position.set(long / 2, 500, 0);
    over.up.set(0, 0, -1);
    over.lookAt(long / 2, 0, 0);
    forest.traverse(o => { if (o.material) o.material.colorWrite = o.material.depthWrite = false; });
    renderer.setSize(3000, Math.round(3000 * tall / wide));
    renderer.render(scene, over);
    const gl = renderer.getContext(), { width, height } = renderer.domElement, raw = new Uint8Array(4 * width * height);
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, raw);
    let dark = 255, area = 0;
    for (let i = 1; i < raw.length; i += 4) dark = Math.min(dark, raw[i]);
    for (let i = 1; i < raw.length; i += 4) area += (raw[1] - raw[i]) / (raw[1] - dark);
    areas.push(area);
    forest.dispose();
  }
  engine.dispose();
  const bytes = new Uint8Array(await (await sheet.convertToBlob({ type: "image/png" })).arrayBuffer());
  let text = "";
  for (const b of bytes) text += String.fromCharCode(b);
  return { report: `${away} m away, ${drawn[1]} triangles before and ${drawn[0]} after, shadow after against before ${(100 * areas[0] / areas[1]).toFixed(1)} %`, sheet: btoa(text) };
}
