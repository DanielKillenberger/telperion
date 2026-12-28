/* Click a tree and it is cut there and falls away from you: the example of the
 * package's README, "Cutting a tree". Keys 1 to 4 choose the tool. A stump can
 * be cut again. `?api=webgpu` draws with WebGPURenderer. */
import {
  Color, DirectionalLight, Group, HemisphereLight, InstancedMesh, Mesh, MeshStandardMaterial, PerspectiveCamera, PlaneGeometry, Raycaster, Scene, Vector2, Vector3, WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree, type TelperionThreeTree } from "telperion/three";

const TREES: [preset: string, age: number, x: number][] = [["silver-birch", 25, -3.4], ["scots-pine", 25, 0], ["yoshino-cherry", 20, 3.4]];
const TOOLS = ["chainsaw", "handsaw", "axe", "break"] as const;
const say = (text: string) => { document.querySelector("#status")!.textContent = text; };

/** What falls: a piece on a hinge at its cut, and how far and how fast it has turned. */
interface Fall { hinge: Group; axis: Vector3; height: number; turned: number; speed: number }

async function start() {
  const webgpu = new URLSearchParams(location.search).get("api") === "webgpu", tsl = webgpu ? await import("three/tsl") : undefined;
  const renderer = webgpu ? new (await import("three/webgpu")).WebGPURenderer({ antialias: true }) : new WebGLRenderer({ antialias: true });
  if ("init" in renderer) await renderer.init();
  renderer.shadowMap.enabled = true;
  document.body.append(renderer.domElement);

  const scene = new Scene(), sun = new DirectionalLight(0xfff2dd, 3), camera = new PerspectiveCamera(45, 1, 0.05, 300);
  scene.background = new Color(0.62, 0.72, 0.84);
  sun.position.set(-14, 22, 16);
  sun.castShadow = true;
  sun.shadow.mapSize.set(4096, 4096);
  sun.shadow.normalBias = 0.02;
  Object.assign(sun.shadow.camera, { left: -24, right: 24, top: 24, bottom: -24, far: 80 });
  const ground = new Mesh(new PlaneGeometry(200, 200).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x55603a, roughness: 1 }));
  ground.receiveShadow = true;
  scene.add(sun, ground, new HemisphereLight(0xbcd0ee, 0x4a4a38, 1.2));
  camera.position.set(1, 3, 7.5);
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.target.set(0, 1.2, 0);

  const engine = await TreeEngine.create(), trees: TelperionThreeTree[] = [];
  for (const [preset, age, x] of TREES) {
    say(`Growing ${preset}`);
    await new Promise(requestAnimationFrame);
    const family = { ...presetById(preset), age };
    const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true }), family, { tsl });
    tree.position.x = x;
    tree.traverse(mesh => { mesh.castShadow = mesh.receiveShadow = true; });
    scene.add(tree);
    trees.push(tree);
  }
  engine.dispose();

  let tool: typeof TOOLS[number] = "chainsaw";
  const ready = () => say(`Click a trunk to cut it there. Keys 1 to 4: ${TOOLS.map(name => name === tool ? `[${name}]` : name).join(", ")}`);
  const falls: Fall[] = [], ray = new Raycaster(), away = new Vector3();

  async function chop(event: MouseEvent) {
    ray.setFromCamera(new Vector2(2 * event.clientX / innerWidth - 1, 1 - 2 * event.clientY / innerHeight), camera);
    // Wood only: the leaves are instanced, and a click goes between them.
    const wood = trees.flatMap(tree => tree.children.filter(part => part instanceof Mesh && !(part instanceof InstancedMesh)));
    const hit = ray.intersectObjects(wood, false)[0], tree = hit && trees.find(tree => tree === hit.object.parent);
    if (!tree) return;
    // Looked back at from beyond, for the far edge of the cut.
    camera.getWorldDirection(away).setY(0).normalize();
    ray.set(hit.point.clone().addScaledVector(away, 3), away.clone().negate());
    const far = ray.intersectObjects(wood.filter(part => part.parent === tree), false)[0] ?? hit;
    const point = tree.worldToLocal(hit.point.clone());
    const piece = await tree.cut([{ point: point.toArray(), normal: [0, -1, 0] }], tool);
    if (!piece) return;
    // It turns about the far edge of the cut, as a tree does on its last wood.
    const hinge = new Group(), axis = new Vector3(away.z, 0, -away.x);
    hinge.position.copy(far.point);
    scene.add(hinge);
    hinge.attach(piece);
    falls.push({ hinge, axis, height: far.point.y, turned: 0.06, speed: 0 });
  }
  let pressed = [0, 0];
  renderer.domElement.addEventListener("pointerdown", event => { pressed = [event.clientX, event.clientY]; });
  renderer.domElement.addEventListener("click", event => {
    // A drag turns the view and cuts nothing.
    if (Math.hypot(event.clientX - pressed[0], event.clientY - pressed[1]) < 5) void chop(event).catch(error => say(String(error)));
  });
  window.addEventListener("keydown", event => {
    tool = TOOLS[Number(event.key) - 1] ?? tool;
    ready();
  });

  const resize = () => {
    renderer.setSize(innerWidth, innerHeight);
    camera.aspect = innerWidth / innerHeight;
    camera.updateProjectionMatrix();
  };
  addEventListener("resize", resize);
  resize();

  let last = performance.now();
  renderer.setAnimationLoop(now => {
    const passed = Math.min((now - last) / 1000, 0.05);
    last = now;
    for (const fall of falls) {
      if (fall.turned >= Math.PI / 2) continue;
      // A rod on its end: it starts slowly and lands fast. The cut slides down to the ground with it.
      fall.speed += 1.8 * Math.sin(fall.turned) * passed;
      fall.turned = Math.min(fall.turned + fall.speed * passed, Math.PI / 2);
      fall.hinge.setRotationFromAxisAngle(fall.axis, fall.turned);
      fall.hinge.position.y = fall.height * Math.cos(fall.turned) + 0.3 * Math.sin(fall.turned);
    }
    controls.update();
    renderer.render(scene, camera);
  });

  // Held before anyone clicks, so that a cut shows at once.
  say("Holding the trees for their cuts");
  await Promise.all(trees.flatMap(tree => [tree.ready, tree.prepareCut()]));
  ready();
}
void start().catch(error => say(String(error)));
