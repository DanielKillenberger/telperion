# Telperion

![Looking up through a Japanese maple in low sunlight](https://raw.githubusercontent.com/DanielKillenberger/telperion/master/docs/readme/maple.webp)

Telperion is an open-source engine that grows 3D trees from seed, year by year.

[Tree Studio](https://telperion.killenberger.com/tree/japanese-maple?seed=5) · [three.js](#your-first-tree) · [Unreal](#use-unreal-engine) · [API](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md) · [MIT](https://github.com/DanielKillenberger/telperion/blob/master/LICENSE)

![A double cherry blossom beside stylized cones on a spruce](https://raw.githubusercontent.com/DanielKillenberger/telperion/master/docs/readme/details.webp)

*Two custom forms grown from the Yoshino cherry and Norway spruce presets. The cherry has extra petals. The spruce has stylized cones with spirals of scales.*

![A stand of spruces and pines drawn in three.js](https://raw.githubusercontent.com/DanielKillenberger/telperion/master/docs/readme/forest.webp)

*Grow a handful of trees, then plant a forest. In three.js each tree gets more detail as you approach.*

## Your first tree

Start in an empty folder with a current Node.js LTS and npm.

```sh
npm init -y
npm install telperion three@0.188
npm install -D vite@6
```

Save this as `vite.config.mjs` to keep the engine next to its WebAssembly file.

```js
export default {
  optimizeDeps: { exclude: ["telperion"] }
};
```

Save this as `index.html`.

```html
<!doctype html>
<meta name="viewport" content="width=device-width">
<body style="margin:0;overflow:hidden">
<script type="module">
import * as T from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "telperion/three";

const engine = await TreeEngine.create();
const oak = presetById("oregon-white-oak");
oak.age = 17;
oak.skeleton.seed = 3;
const output = engine.build(oak, {
  surface: true, foliage: true
});
const maps = 128;
const tree = buildThreeTree(output, oak, { maps });

const renderer = new T.WebGLRenderer({ antialias: true });
document.body.append(renderer.domElement);
const scene = new T.Scene();
scene.background = new T.Color("#c2d8ed");
const sun = new T.DirectionalLight("#ffebca", 3);
sun.position.set(4, 5, 2);
const grass = new T.Mesh(
  new T.PlaneGeometry(200, 200),
  new T.MeshStandardMaterial({ color: "#677541" })
);
grass.rotation.x = -Math.PI / 2;
const sky = new T.HemisphereLight(0xeaf4ff, 0x776550, 2);
scene.add(grass, tree, sun, sky);

const camera = new T.PerspectiveCamera(40);
camera.position.set(0, 3.5, 12);
const orbit = new OrbitControls(camera, renderer.domElement);
orbit.target.set(0, 3.5, 0);
orbit.update();
let draw = () => renderer.render(scene, camera);
orbit.addEventListener("change", () => draw());
function resize() {
  renderer.setSize(innerWidth, innerHeight);
  camera.aspect = innerWidth / innerHeight;
  camera.zoom = Math.min(1, camera.aspect);
  camera.updateProjectionMatrix();
  draw();
}
await tree.ready;
addEventListener("resize", resize);
resize();
</script>
```

Run `npx vite` and open the local address it prints. Drag to turn the oak. Scroll to zoom into the crown. To inspect the bark, right-drag the trunk to the center first.

This oak has **8,600 leaves**. Change the seed to grow another oak. Change the age to see the same one grow. [See how leaves sit on twigs](https://github.com/DanielKillenberger/telperion/blob/master/docs/generator.md#twig-joints). Telperion 0.8.0 ships with 11 presets. [List them all](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#list-the-species).

## Plant a forest

Paste this just before `</script>`. It replaces the oak with a stand of spruce and moves the camera above the trees.

```js
import { ThreeForest } from "telperion/forest";

scene.remove(tree);
const models = [9, 14, 20].map(age => {
  const family = presetById("norway-spruce");
  family.age = age;
  const output = engine.build(family, {
    surface: "limbs", foliage: true,
    steps: { finest: 0.07 }
  });
  return { family, output };
});
const forest = new ThreeForest(models, { maps });
for (let i = 0; i < 48; i++) {
  const x = (i % 8 - 3.5) * 4 + 1.4 * Math.sin(i);
  const z = -Math.floor(i / 8) * 4 + 1.4 * Math.cos(i);
  const pose = new T.Matrix4().makeRotationY(i);
  pose.setPosition(x, 0, z);
  forest.plant(i % models.length, pose);
}
scene.add(forest);
camera.position.set(0, 17, 23);
orbit.target.set(0, 3, -10);
await forest.ready;
draw = () => {
  forest.update(camera, renderer.domElement.height);
  renderer.render(scene, camera);
};
orbit.update();
```

## Cut the oak

Start with the first page again. Paste this before `</script>` to saw off the crown and look down at the stump.

```js
const plane = {
  point: [0, 1.2, 0], normal: [0, -1, 0]
};
const pieces = await tree.cut([plane], "chainsaw");
for (const piece of pieces) {
  scene.attach(piece);
  piece.position.x += 10;
}
camera.position.set(0, 1.8, 0.8);
orbit.target.set(-0.09, 1.2, 0);
orbit.update();
```

Give a piece a physics body only when `piece.twigs` is zero. For grouped twigs, call `piece.fall(seconds)` each frame with the elapsed time since the last frame. [Cutting guide](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#cutting-a-tree).

## Use Unreal Engine

Download the Linux zip from [Releases](https://github.com/DanielKillenberger/telperion/releases) and unpack it into your project's `Plugins` folder. Enable **Telperion Botanical Trees** in **Edit → Plugins** and restart. Drag **Telperion Tree Actor** into a level and press **Play**. [Plugin guide](https://github.com/DanielKillenberger/telperion/blob/master/docs/unreal-plugin.md).

## Make a species

![A tree open in Tree Studio](https://raw.githubusercontent.com/DanielKillenberger/telperion/master/docs/readme/studio.webp)

[Open a cherry in Studio](https://telperion.killenberger.com/tree/yoshino-cherry/traits). In **All parameters**, set **Fruit set** to 100% and **Season advance** to about 0.4 to see ripe cherries. Choose **Tree actions → Add to library** to share your species.

For help from an AI, open [AI Fit](https://telperion.killenberger.com/tree/yoshino-cherry/fit) and choose **Start live session**. Add the displayed MCP URL to your client. Give it the session code and ask it to grow a tree. Keep the tab open to watch and take over. [Studio guide](https://github.com/DanielKillenberger/telperion/blob/master/docs/studio.md).

## Limits

Studio needs WebGPU. The three.js examples use WebGL. A three.js forest repeats its models and works best from above. The Unreal plugin is in beta for Unreal Engine 5.9 on Linux. A seed can grow differently after an upgrade. Open saved trees with `engine.open`.

[Release notes](https://github.com/DanielKillenberger/telperion/blob/master/CHANGELOG.md) · [C and Rust](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md) · [Build and contribute](https://github.com/DanielKillenberger/telperion/blob/master/CONTRIBUTING.md)
