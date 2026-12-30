# telperion

A procedural tree generator with seeded specimens and named species presets. One Rust core grows every tree botanically, year by year, on the CPU; consumers choose surface meshes, instanced foliage, structural data or spatial fields. See the [changelog](https://github.com/DanielKillenberger/telperion/blob/master/CHANGELOG.md) for release notes.

## Where to import from

A tree is a family, a seed and an age. The family is a set of named numbers that describes a kind of tree, the seed picks one individual of it, and the age is in whole years. One core grows the tree; everything below asks that core.

| I want to | Import | Example |
|---|---|---|
| grow a tree, pick a species, move a tree in the wind | `telperion` | [grow a tree](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#grow-a-tree) |
| list the species without loading the engine | `telperion/presets` | [list the species](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#list-the-species) |
| draw one tree in three.js | `telperion/three` | [one tree](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#one-tree-in-threejs) |
| draw many trees in three.js | `telperion/forest` | [many trees](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#many-trees-in-threejs) |
| instance the trees myself in three.js | `telperion` with `steps`, then `buildThreeSteps` from `telperion/three` | [own instancing](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#instance-the-trees-yourself) |
| ask how much of a target the trees hide | `telperion/sight` | [line of sight](https://github.com/DanielKillenberger/telperion/blob/master/docs/sight.md) |
| ask what is wood, leaf or air in a place | `telperion/field`, and `telperion/field/voxelize` for cubes | [wood, leaf or air](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#wood-leaf-or-air) |
| use Unreal Engine 5.9 on Linux (beta) | the plugin's `TelperionTreeActor`, from the Linux zip | [Unreal plugin](https://github.com/DanielKillenberger/telperion/blob/master/docs/unreal-plugin.md) |
| use another engine, from C | `telperion.h`, built from this repository | [C and Rust](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md) |

In what a build returns, `surface` is the wood and `organ` the flowers and fruit. Everything else in this repository may change on any day: the Rust crates, the WebGPU renderer in `packages/render` and the site.

## Get it

| | Install | What it draws |
|---|---|---|
| **JavaScript** | `npm install telperion` | You get meshes and data. `telperion/three` turns them into a moving Three.js group (0.187 or 0.188) with the bark relief, leaf veins and crown light of Tree Studio. It draws peeling bark, the pores of smooth bark and flower stalks too. `telperion/forest` draws thousands of trees, and `telperion/sight` tells a game what they hide. |
| **Unreal Engine 5.9**, beta, Linux only | Not on npm. [Download the Linux zip](https://github.com/DanielKillenberger/telperion/blob/master/docs/unreal-plugin.md#install-the-zip-linux-from-070-on), from 0.7.0 on. | Trees that grow, sway, get cut and fall, with the bark and leaf materials of Tree Studio. |

Coming from 0.5.0? The same seed grows a different tree, and saved families need a small change: [move to 0.6.0](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.6.0.md). Coming from 0.6.x? Open the trees you saved with `engine.open`; the rest of most games stays as it is: [move to 0.7.0](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.7.0.md). Each seed grows a different tree of the same character.

## Your first tree

You need Node.js 20.19 or later. In an empty folder:

```sh
npm init -y
npm install telperion three@0.188
npm install --save-dev vite
```

Save this as `index.html`:

```html
<!doctype html>
<body style="margin: 0">
<script type="module" src="main.js"></script>
```

Save this as `main.js`:

```js
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "telperion/three";

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight);
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.AgXToneMapping;
document.body.append(renderer.domElement);

const scene = new THREE.Scene();
scene.background = new THREE.Color("#bcd3e6");
const sun = new THREE.DirectionalLight("#fff1dc", 4);
sun.position.set(20, 30, 15);
sun.castShadow = true;
sun.shadow.mapSize.set(4096, 4096);
sun.shadow.normalBias = 0.05;
Object.assign(sun.shadow.camera, { left: -30, right: 30, top: 30, bottom: -30, far: 100 });
const sky = new THREE.HemisphereLight("#cfe4ff", "#6b6350", 2);
const ground = new THREE.Mesh(new THREE.CircleGeometry(200), new THREE.MeshStandardMaterial({ color: "#66733f" }));
ground.rotation.x = -Math.PI / 2;
ground.receiveShadow = true;
scene.add(sun, sky, ground);

const engine = await TreeEngine.create();
function plant(id, seed, x, z) {
  const family = presetById(id); // a fresh copy: change what you like
  family.skeleton.seed = seed;
  const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true }), family);
  tree.traverse(part => { part.castShadow = part.receiveShadow = true; });
  tree.position.set(x, 0, z);
  scene.add(tree);
}
plant("oregon-white-oak", 7, 0, 0);

const camera = new THREE.PerspectiveCamera(40, innerWidth / innerHeight, 0.1, 500);
camera.position.set(0, 4, 23);
const controls = new OrbitControls(camera, renderer.domElement);
controls.target.set(0, 5, 0);
renderer.setAnimationLoop(() => {
  controls.update();
  renderer.render(scene, camera);
});
```

Run `npx vite` and open the address it prints. An oak stands on a meadow; drag to walk round it. Its bark and leaf patterns follow about two seconds after the tree.

**A small forest.** `ThreeForest` draws many trees and gives the far ones less detail. It is made for a camera above the trees. Add this import at the top:

```js
import { ThreeForest } from "telperion/forest";
```

Put this in place of the line `plant("oregon-white-oak", 7, 0, 0);`:

```js
// Three grown spruces are the models; every tree in the forest is one of them.
const models = [12, 25, 40].map(age => {
  const family = presetById("norway-spruce");
  family.age = age; // in years
  return { family, output: engine.build(family, { surface: "limbs", foliage: true, steps: { finest: 0.07 } }) };
});
const forest = new ThreeForest(models);
scene.add(forest);
for (let i = 0; i < 300; i++) {
  const x = (i % 20 - 9.5) * 7 + 2 * Math.sin(i * 5), z = -Math.floor(i / 20) * 7 + 2 * Math.cos(i * 3);
  forest.plant(i % 3, new THREE.Matrix4().makeRotationY(i).setPosition(x, 0, z));
}
```

and this line before `renderer.render(scene, camera);`:

```js
  forest.update(camera, renderer.domElement.height);
```

To look down on the trees, raise the camera with `camera.position.set(0, 30, 35)` and aim it with `controls.target.set(0, 0, -20)`.

The page stands still for a few seconds while the models grow. A game grows them in a worker, or before it starts. A faster picture at four levels of quality, and models that take less memory: [packages/three](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#many-trees).

- Other trees: `PRESETS.map(tree => tree.id)` lists them (`import { PRESETS } from "telperion"`), and `family.age` sets the age in years.
- TypeScript also needs `npm install --save-dev @types/three@0.188`.
- Thousands of trees, their cost and limits, shadows, wind, your own shaders and `WebGPURenderer`: [packages/three](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#many-trees).
- What a tree hides from a player: [line of sight](#line-of-sight).
- Only the meshes, without three.js: [below](#the-generator-on-its-own).

## Add yours, explore with me

The species we know are only landmarks in one continuous space of trees, and most of it nobody has looked at yet. Everyone is invited. [Open Tree Studio](https://telperion.killenberger.com) to explore known species alongside trees nobody has named. Ask for twelve others as often as you like. A phone shows two more sheets of prepared pictures before growing new trees on your device. You can ask for trees in blossom, umbrellas, red and gold ones or small ones only. Open one and go on from it. **More like this** takes small steps around it, and you may keep its crown, leaves, bark or flowers while the rest changes. **Further out** goes on in one direction, past the species we know, for as long as what grows is a tree. **Ages and siblings** shows it at six ages, and six more of its kind from other seeds, side by side. When you like an unnamed one, open **Tree actions** and choose **Claim this tree** to name it. It stands in the library as a find, not a species, with your name beside it and a link that opens this very tree. Your tree is then free for anyone to use, for anything and without naming you. **Keep it** holds one on your device without publishing it.

Prefer a tree you know? Use **Known species** in Explore and search by name. Open **Shape this tree** to change one by hand or with your own AI, then choose **Add to library** under **Tree actions** for a species you made.

Some trees cannot be grown yet. If something stops yours, choose **Can’t get the tree you want? Tell us** in Tree Studio, or [write a report](https://github.com/DanielKillenberger/telperion/issues/new?template=1-tree.yml). It asks for one reason: there is no setting for it, a setting does the wrong thing, or a setting stops too early. We test it and answer you there. If you only miss a tree and do not know what stops it, [tell us which one](https://github.com/DanielKillenberger/telperion/issues/new?template=3-idea.yml). What is really missing goes on our list of things to build. A report may wait, and we promise no date. [More about it](https://github.com/DanielKillenberger/telperion/blob/master/CONTRIBUTING.md).

## What the trees can do

In Tree Studio, choose **Backlight** or **Low sun** and look toward the sun through the crown. Under **Scene → Volumetric sunlight**, adjust fog density, height and forward scattering. Daylight and Overcast skip the volume pass. In Landscape, compare Warm sun and Morning Mist with Clear Noon. Both views spread bright highlights through four levels of bloom before tone mapping.

At major forks, the branch flares along the trunk and picks up its surface normal. The skirt below the limb starts with the parent's bark and blends into the limb's own bark, and the trunk's cambial ridges carry on into the bough. In Tree Studio, switch to clay to see the collar without bark shading.

Zoom in on the tips in Tree Studio or the Forest. Fine shoots follow the bend between their nodes and narrow into buds. Look for streaks along the wood, flecks of cork and broken scar rings even on smooth shoots. Some barks also have prominent lenticels. The fixed mesh export keeps its original leaf seats and ring layout.

To show several ages of peeling bark in Tree Studio, start with Silver Birch. In Bark, set the fresh colour with `peelRed`, `peelGreen` and `peelBlue`, then choose the early and late peel colours. Raise `barkShedding` from zero to reveal the transition to mature bark. With `peelCurl` at 1, try `plateStretch` at 0 for horizontal strips, 3 for patches or 16 for upright ribbons. `plateEdgeLift` controls the lip and its shadow. Use nonzero ridge and plate cell scales. Sheets narrow on medium branches and normally fade into shoot skin as the radius drops from 22 to 6 mm.

For fibrous shrub bark, try `matureRadius` at 0.004 m, `plateCellScale` at 0.005 m and `plateStretch` at 16. Peeling reaches full strength on a 4 mm radius cane and disappears at 1.5 mm. A zero `matureRadius` or a value of at least 0.022 m keeps the usual 6–22 mm fade.

`/traits/form/basitony` releases buds at the root collar and grows them on as further trunks, so a single seed grows a multi-stem clump such as hazel, river birch or a coppiced olive. Raise `/traits/form/basalStoolSpread` alongside basitony to let new canes take root across the crown. At 1 each cane bears its own weight at soil level. At 0 the existing clump keeps its shared trunk collar. `/traits/form/crownArrest` stops the leader near its release height and spreads the summit into radiating boughs, which gives the flat-topped crowns of baobab, umbrella acacia and stone pine.

For low shrubs, `/traits/form/heightScale` accepts values down to 0.25 m. This controls hydraulic resistance, so a plant can grow past that height. Raise `basalBudRelease` to shorten the first shoot of each renewal cane and encourage early side branches. Raise `basalDecumbency` to let those shoots start outward, then adjust `tropism` to guide them upward. Both new parameters default to zero.

On a branching tree with `/canopy/rosetteFronds`, raise `/canopy/branchRosette` from zero toward one to let vigorous branch tips bear crowns and dead-leaf skirts. Retained leaf bases follow the same tips even when living fronds are absent. The branches grow as before.

To grow a twice-divided leaf, set `/canopy/leafletCount` to at least 2 and `/canopy/rachisLength` above zero. Raise `/canopy/pinnaContinuation` from 0 to 1. Each leaflet narrows along its midrib and carries two ranks of smaller blades called pinnules. Try the [compound leaf settings](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#compound-leaves) in Tree Studio.

To grow a fan palm's leaf, one pleated blade split into fingers toward its edge, gather the leaflets with `/canopy/leafletFanSpread` and raise `/canopy/leafletJoin` from 0: at 0.5 the segments stay joined for half their length ([joined segments](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#joined-segments)).

Increase `/traits/roots/adventitiousRooting` from zero to let roots start on trunks and branches. Higher `aerialPersistence` lets them emerge farther above the soil and on spreading limbs. Raise `rootGravitropism` for hanging curtains or lower it for outward arches. Young roots stay thin until they reach the ground, then thicken into props. The three settings work even when the surface root plate is zero.

In Tree Studio, start with Yoshino Cherry, raise **Fruit set** and move **Season advance** from 0 to 0.55 to watch the petals fade and the ovaries swell and ripen. Increase **Old wood flowering** to let surviving buds on older stems and branches flower. Fruit load bends stalks. The shared renderer shades the ripening skin with sun-facing blush, mottling, fine pores and darker poles. Colour and cuticle roughness set the ripe finish. These controls also work on promoted detail trees in Forest. The legacy FFI and GLB export formats omit the new development attributes.

On thick wood, `/surface/cambialFluting` raises ridges that follow the tree’s own scaffold branches. Look near the root collar for strands that share a buttress, then separate and fade above different forks. `/surface/spiralGrain` bends those routes between their endpoints.

Water-storing trees use `/traits/wood/storageParenchyma` to swell the bole and raise shoulders where branches emerge. `/traits/wood/storageFocus` carries that response into the boughs. Shed branches leave callus on the surviving stem. Along each hydraulic path, the stored tissue builds an amphora profile: a broad lower bole that narrows below the primary arms. Where an old bough loses terminal vigour, it turns at a blunt knuckle and puts out a tuft of fine subterminal shoots. Mature storage boles also grow burls of different sizes, and folds form under heavily loaded limbs. At zero storage, every shipped preset grows byte for byte as before. See the [wood sweep](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md) for how the geometry reaches each renderer.

[Try Tree Studio and Valley Landscape](https://telperion.killenberger.com) in a WebGPU browser. Studio grows the tree in a Web Worker, so the page keeps drawing while the tree grows. Step one year either way beside **Age** or choose **Grow from here** and pause on a later year. **Grow In** replays from year 1. **Play Year** shows the seasons. Age, seed and parameter edits keep your camera in place until you choose **Reframe** or open another species.

On a phone the tree fills the screen. One bar at the bottom holds the age and opens **Grow**, **Light**, **Wind**, **View** or **Shape this tree**, one at a time, and the tree moves into the space each one leaves. **Hide controls** clears everything but the button that brings it back.

Use **Inspect LOD** in Valley Landscape or under **Scene → Lighting** in Studio. Press **L** to hold the last frame’s camera for detail selection, then move closer to inspect the wood and leaves. Press **L** again to resume. **LOD tier** colors Hero trees mint, Mid amber and Far violet, with alternating brightness across the wood’s rings and sides. **Foliage level** colors leaf mesh levels from blue to gold and the crown’s groups of leaves violet, pink and red, the widest last. **Wind activity** shows displacement from rest in blue through cyan and yellow to red (about 51 cm). **Off** restores normal shading. Wind and ongoing growth continue while selection is frozen.

Change a tree in Tree Studio and it is yours: choose **Add to library**, give it a name, put yours under it and pass one human check. It appears in the community library at once, with a link that opens it on any device. An AI client can prepare the tree and fill in the form; the check stays with you. It is then free for anyone to use for anything, without naming you (CC0 1.0). The library also opens trees from earlier releases, unless they used the retired trunk lobes or twist.

Connect your own AI to Studio and ask it for a tree by name, such as "make me a hemlock": it takes shape in your tab in a few minutes, look by look, on a computer with WebGPU. You can stop it, go back to any look or take over, and nothing is published until you do it.

An AI client connected through Studio's MCP session can also explore as you do: `find_new_tree`, `more_like_this`, `go_further_out`, and `claim_tree` once you have named one. To fit a species it calls `search_parameters` to find the rows that match a few words, and `get_parameters` to page through rows filtered by path, group or meaning. `check_tree` has a model that did not make the tree, real or imaginary, say where it differs, and names the parameters worth moving or what the engine cannot do yet.

https://github.com/user-attachments/assets/47c668ef-1174-4dfc-9d89-cf11f4834613

Every frame grown live by the engine, in one 35-second shot: a beech grows from seed to 40, then walks through species space at that age to a Norway spruce, a silver birch, an Oregon white oak and a date palm; the palm shrinks back to a seedling, crosses to the Laurelin, which grows to 80 and walks to Telperion. The corner map is species space on its first two principal components, which hold 64.4 % of the variance, and the dot is where the tree stands in it. Where the player does not show, the still opens the film: [![The oak at 40, a still from the film](https://github.com/user-attachments/assets/3b654cc5-e7c4-44c4-b32f-c46007fd703f)](https://github.com/user-attachments/assets/47c668ef-1174-4dfc-9d89-cf11f4834613)

## The generator on its own

```ts
import { TreeEngine, TELPERION } from "telperion";

const engine = await TreeEngine.create();
const family = structuredClone(TELPERION);
family.skeleton.seed = 7;
const tree = engine.build(family, { surface: true, foliage: true });
// tree.surface: the wood in chunks of at most 65,536 vertices, and bounds.
// A chunk is Float32 positions, Int16 oct-encoded normals and Uint16 indices
// local to it; draw each on its own. The decode, for a consumer of 0.1.4's
// arrays (fn-291 R4), is in docs/migration-0.2-wood-chunks.md.
// tree.foliage: one leaf mesh, twelve bytes a leaf - three Uint32 words with
// the reference box they decode against - and bounds. `leafTransform` rebuilds
// the sixteen column-major floats for a caller that wants them.
// tree.foliage.mask: the leaf's outline as a texture, where its margin is
// lobed or toothed; packages/three/README.md shows how to draw with it.
// tree.organ: the flowers, where the tree flowers (Yoshino cherry, Telperion, Laurelin) -
// one flower mesh and three Uint32 words a floret, decoded by `leafTransform`
// against their own reference box. When present, organ.development packs
// four bytes per placement, low to high, normalized by 255. Scale petals
// and stamens by byte 0 and skin (coords.x = 2) by byte 1. Byte 2 gives
// ripeness and byte 3 gives the share of stalk growth.
// (docs/migration-0.2-flowers.md).
engine.release(); // returned arrays are owned copies and remain usable
engine.dispose();
```

`ORDINARY`, `TELPERION` and `LAURELIN` come from Rust preset metadata. Parameters define the family; the seed selects a specimen. `PRESETS` contains the species a person chooses from; `ORDINARY` is the engine's neutral baseline, which `presetById("ordinary")` still resolves but no species list shows. `TWO_TREES` contains Telperion and Laurelin. The npm package ships this engine-agnostic generator (`telperion.wasm`, `telperion/presets`, `telperion/field`, `telperion/field/voxelize`, `telperion/sight`) with no runtime dependencies, and beside it one optional adapter, `telperion/three`, whose only dependency is Three.js as an optional peer. The reference WebGPU renderer and apps live in the [repository workspace](#build-and-develop). The native core uses pinned `libm` and `slotmap`; its optional `json` feature supplies the wire schema used by the Wasm binding.

A tree you kept as JSON opens with `engine.open`:

```ts
const family = engine.open(JSON.parse(text)); // a family, a Studio download or a library entry
const tree = engine.build(family, { surface: true, foliage: true });
```

Every tree saved with 0.6.0 or later, and every tree in the library, keeps opening through 1.x. It keeps its character, but not every limb and leaf, because the generator goes on improving. `open` returns all of today's parameters: one that is younger than the tree gets the value that draws the tree as it was, where `build` alone would take the default tree's. A tree that cannot be opened is refused by what stopped it.

For a block-based consumer, request occupancy read out to a grid, without constructing a wood surface or transferring render buffers:

```ts
const engine = await TreeEngine.create();
const tree = engine.build(family, { field: { n: 36 } });
const { n, cell, origin, answer } = tree.field!;
// 36 cells a side over the tree's box, cell i + n * (j + n * k) centred at
// origin + (i + 0.5, j + 0.5, k + 0.5) * cell, in metres.
answer.flags[0]; // wood = 1, foliage = 2, flowers = 4; zero is a valid empty cell
engine.dispose();
```

The grid is `telperion/field/voxelize`'s `grid` over the tree's own box, the one definition the field package reads too; `n` is a whole number from 3 to 256, and `{ n, limbOrder }` names limbs at that lateral order instead of the family's own. Each answer carries the cell's flags, its thickest wood radius, its leaf estimate, its owning limb and its florets (`flowers`, those whose seat lies in the cell, fn-316), as owned copies that outlive the next build, release and disposal. The field reads the leaf plan and resolves spray stations for active axils without returning leaves. A family the plan cannot describe is refused by name. `{ structure: true }` returns six f64 values per node (xyz, distal/proximal/base radius) and three u32 values (parent, branch, kind), and the roots in `roots`: five f64 values a station (xyz, half-height, half-width), run after run, with one past each run's last station in `ends`. The root parent is `0xffffffff`; kinds are structural 0, branch 1 and twig 2. An empty output selection still generates structure for diagnostics. Invalid inputs throw, and cap diagnostics distinguish incomplete growth from a finished tree.

For a tree that moves, ask for `motion` beside the meshes. The output then carries the core's wind and contact solver for that tree, the one the reference renderer draws with, and the limb every wood vertex, leaf and floret rides on:

```ts
const tree = engine.build(family, { surface: true, foliage: true, motion: true });
const motion = tree.motion!; // tree.surface.chunks[k].limbIds, tree.foliage.limbIds, tree.organ?.limbIds
motion.setWind(0.6, 45, 0.35); // strength 0..1, direction in degrees, gust 0..1
motion.setContacts([{ centre: [1.2, 3, 0], radius: 0.4, push: [0, -1, 0] }]); // a hand on a branch
const poses = motion.advance(performance.now() / 1000); // 20 floats a limb, the same array every frame
const tip = motion.deformPoint(7, motion.limbs[7].tipRest); // where limb 7's tip stands now
```

A pose is five `vec4`: the limb's rest pivot and inverse length, its moved pivot, the rotation its ancestors hand it, its rest axis, and its own bend as a rotation vector. `deformPoint(poses, limbId, restPoint)` is the cantilever those stand for, on the CPU, so a renderer, a collider and gameplay read one answer; `motion.limbs` gives each limb's rest chord, parent and order. `setWind(0)` is calm: the limbs stand at their exact rest poses and `motion.settled()` is true, unless a contact is still moving them. In Tree Studio a side branch also gets a pose of its own while a hand presses it; here it moves with the limb that bears it. A value outside its range is refused by name (`contact.radius = -1`). The solver lives in the engine that built the tree: building again on that engine, or releasing or disposing it, ends the motion and every call then throws, so a second moving tree takes a second engine. A build without `motion` is byte for byte the build it was.

For Three.js, `telperion/three` draws the tree and moves it ([packages/three](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md)). Three.js 0.187 or 0.188, the versions it is tested on, is its optional peer: a consumer who imports neither `telperion/three` nor `telperion/forest` needs no `three` installed.

```ts
import { buildThreeTree } from "telperion/three";

const group = buildThreeTree(tree, family); // a THREE.Group: bark meshes, instanced leaves and flowers
scene.add(group); // in plain colours; bark and leaf patterns follow in two to three seconds (group.ready)
group.setWind(0.6);
renderer.setAnimationLoop(ms => { group.updateMotion(ms / 1000); renderer.render(scene, camera); });
```

For many trees at once, `ThreeForest` from `telperion/forest` draws thousands and chooses each one's detail every frame. To instance them yourself, build with `steps: true` and take plain meshes from coarse to fine from `buildThreeSteps` ([how](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#many-trees)).

Migrating from 0.1.4 (for a consumer of the published 0.1.4 package, fn-257 R8b): `{ field: true }` is `{ field: { n } }`, and the field is the grid with its answers. The cube query (`tree.field.query(cells)`), the field's `bounds` and `snapshot()` are gone, and nothing replaces them: a page that queried a regular grid asks for its side, and one that queried its own cubes reads the cells of a grid fine enough for them.

In Studio, **Play Year** takes a grown tree through budburst, flowering, leaf expansion, autumn colour and leaf fall. Whole ages show the preset’s display phase. Yoshino cherry opens in spring and most trees open in summer. Advance `/bloom/seasonAdvance` by a fraction of a year to sample another phase. Sunny leaves turn first and dry before dropping. See [the parameter reference](https://github.com/DanielKillenberger/telperion/blob/master/docs/parameters.md) for timing and anthocyanin controls.

## The field package

`npm install telperion` also ships the slim growth-and-field package: the
`telperion/field` export grows the tree a family's parameters describe and
reads its occupancy out to the grid the call names, and
`telperion/field/voxelize` is an example reading of that grid as cubes; the
tree grows on the CPU, through `telperion.wasm`, as
`TreeEngine.build(family, { field: { n } })` above grows it, in a page, a
worker or Node, with or without WebGPU. `telperion/presets` holds
the shipped presets as plain data with no Wasm: `presetById(id)` gives a
preset's parameters to pass to either entry, which take parameters only, never
an id ([docs/migration-0.2-parameters.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.2-parameters.md)). Both are built by
`npm run build` into `dist`; both the main entry `telperion.js` (via
`core.js`) and `field.js` load `telperion.wasm` from beside themselves, so
a site serves that one Wasm file next to the JavaScript. Each
`new URL("./name.wasm", import.meta.url)` in `dist` is a literal, which
Vite, webpack and Rollup read as an asset and emit into a site's own build;
the core binary is also exported as `telperion/telperion.wasm` for a
bundler's `?url` import, passed as `source`. In Node each entry reads its
file from disk. [docs/field-package.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/field-package.md)
describes the entry point, the voxelizer's parameters, and the Node smoke.

## Line of sight

A guard looks for a player across a stand of birches. `telperion/sight` says how much of the player the trees hide: 0 is hidden, 1 is in the open. It counts the drawn wood, leaves, flowers and fruit, loads no Wasm, and a query costs about half a microsecond a tree, so a game can ask thousands of times a frame.

```ts
import { Matrix4, Quaternion, Vector3 } from "three";
import { TreeEngine, presetById } from "telperion";
import { ThreeForest } from "telperion/forest";
import { createSight, PlacedSight, SightForest } from "telperion/sight";

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const output = engine.build(family, { surface: "limbs", foliage: true, steps: true, structure: true }); // `structure` is for the sight
engine.dispose();

// The forest you draw: scene.add(forest), and forest.update(...) every frame.
const forest = new ThreeForest([{ family, output }]);
const trees = [[0, 0], [9, 4]].map(([x, z]) => forest.plant(0, new Matrix4().makeRotationY(x).setPosition(x, 0, z)));

// The same trees to ask: one sight a model, one placed sight a tree.
const sights = [createSight(output)];
const placed = trees.map(({ model, matrix }) => {
  const position = new Vector3(), turn = new Quaternion(), size = new Vector3();
  matrix.decompose(position, turn, size);
  return new PlacedSight(sights[model], position, turn, size);
});
const stand = new SightForest(placed); // make it again when a tree is planted, moved or felled

const guard = new Vector3(-15, 6, 0), player = new Vector3(15, 1.2, 1);
const seen = stand.visible(guard, player, 0.4); // 0 to 1, for a ball of 0.4 m
```

A `SightForest` asks only the trees the line meets, and takes rocks and walls of your own as well. A tree may have a height and a width scaled apart; draw such trees with [your own instancing](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#your-own-instancing), because `ThreeForest` is made for even scales. Wind is not included, and a tree that is cut or built again needs a new sight object. [docs/sight.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/sight.md) has the calls, the accuracy and the costs.

## Architecture

Every tree is grown year by year from its seed through one cycle, on one grower, on the CPU, and the tree at any year on the way to a later age is the tree asked for at that year ([docs/pipeline.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md), fn-355). The core uses pinned
pure-Rust `libm` for transcendental functions. Run
`npm run wasm:build && npx vitest run tests/parity.test.ts` to compare the
preset node buffers byte for byte across native and wasm targets. An earlier,
separate growth path was removed on 2026-10-02 (fn-181); [docs/growth-path.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/growth-path.md)
keeps its design and why it did not hold.

Rust can call `mesh::{build, drawn, GrowthSession}` and `pipeline::build` in `telperion-core`, without a promise that they stay as they are ([docs/native-entry.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md)); the pipeline's stages are private to it, so no stage is called on its own. The Wasm binding builds through the same pipeline; `src/browser` loads it and copies output arrays, the wood chunk by chunk. There is no TypeScript generator and no TypeScript renderer.

| Owner | Responsibility |
|---|---|
| `pipeline/grow` | Closed-loop physiological growth engine (`/traits`): continuous physiological age, voxel light field, carbon balance, pipe-model sapwood, living wood biomechanics, and annual `GrowthSession` unfolding |
| `pipeline/surface` | The wood as curves and as a chunked swept mesh: transported frames, lobes, twist, sockets, and portable `MotionRig` / `MotionHierarchy` metadata |
| `pipeline/foliage` | The leaf element, the leaf plan and its stations, conifer shootlets, and flowers |
| `pipeline/field` | Wood, foliage, and flower cell occupancy, independently of render meshes |
| `colliders` | Collision capsules fitted to the wood's curve along the trunk and scaffolds, a query no build runs unless asked |
| `presets`, `params`, `catalogue` | Named parameter sets, the wire, and every row's declaration |

Paths below `pipeline/` are in `crates/telperion-core/src`.

`crates/telperion-export` writes a grown tree as glTF 2.0 binary for game engines and DCC tools: the wood's CPU surface, the leaves, flowers and flower stalks instanced with `EXT_mesh_gpu_instancing`, a lobed or toothed leaf cut to its outline by an alpha texture, a skin whose joints are the scaffold limbs of `MotionHierarchy`, and the fitted capsules as nodes with `extras` (the layout is in the crate's documentation). `telperion.wasm` does not link it; Tree Studio loads it lazily on demand through its own browser Wasm worker (`crates/telperion-studio-export`). `cargo run --release -p telperion-export -- <preset-id> <out.glb>` writes a preset's tree.

To flower a natural tree, set `/bloom/flowering` between 0 and 1. Cherries flower along their young shoots instead of at the tips: raise `/bloom/lateralFlowering` to open the side buds there, as Yoshino cherry does. With supernatural effects enabled, an explicit flowering age value takes precedence, even at zero. Raise `/bloom/axillaryShare` to move flowering from the tips into distal leaf axils. The stalks rise above the leaf blade and paired flowers fan apart. For rosemary-like clusters, raise `/canopy/oppositeLeaves`, keep the rachis short and use two or three florets per cluster. All of these flowering parameters default to zero. A palm flowers from the axils of its fronds: raise `/bloom/flowering` and `/bloom/axillaryShare`, set with `/bloom/axilDelay` how old a frond is by then, and give the cluster its length with `/bloom/rachis` and its bare stalk with `/bloom/peduncle`.

A flower's stalk has a thickness of its own, `/bloom/pedicelWidth`, and widens under the petals into the cup they stand on. Stalk and cup have colours of their own under `/material/stalk*` and `/material/cup*`; `/material/stalkShare` moves them there from the shoot's colour, and both keep it while the fruit hangs. Raise `/bloom/pedicelVariation` for stalks of different lengths in one cluster, and `/bloom/spreadVariation` to turn a flat wheel of flowers into a loose umbel whose blossoms lean clear of one another. Raise `/bloom/stalkBranching` to fork the stalks into smaller ones, as rowan, elder and mango do; the cluster keeps its number of flowers, and those on one stalk draw together. Each petal is one smooth curved surface, drawn with more triangles the closer the camera comes.

Under `/bloom`, increase `corollaFusion` to grow a common tube beneath the lobes. Raise `bilateralSymmetry` to lift the upper petals and spread the lower ones. `lowerLipScale` emphasises or shortens the lower lip as symmetry increases. All three default to zero.

Studio and close Forest views shade petals with fine radiating veins, a softer wash of colour around the flower’s eye and a velvety sheen. The shader uses each floret’s seed and the petal’s direction, fading fine detail as the blossom recedes. [Flower output and shading](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.2-flowers.md) describes the data these views share.

Studio, the WebGPU forest and Unreal foliage share two seeded material controls. `leafFormVariation` varies blade proportions, sweep and folding. `leafChromaVariation` varies pigments with maturation and exposure to open sky. Both range from 0 to 1. Set both to zero to keep the original form and pigment laws. They reuse the existing instance seed and add no instance data or draw calls. Each shared template vertex carries one four-component local frame. A needle’s axis distinguishes its growth and colour from its neighbours on the same shoot.

`crates/telperion-render` draws that output on wgpu, and is the repository's reference WebGPU renderer and demo suite (not shipped in the npm package). It compiles to two targets from one code path: a Wasm module the apps load through `packages/render/render.ts`, which takes a family's parameters as every other entry does and generates and uploads inside its own linear memory, and a native offscreen target whose `headless` example writes a PNG at the hero pose and, on request, a GPU timing record. The renderer owns the whole scene - ground, sky, one sun and the single depth map it casts its shadow through, a 1.75 m person for scale, camera, physical hierarchical spring-damper wind (`windStrength`, `windDirection`, `windGust` on `SceneRow`) driven from the core's `MotionRig`, and the whole, bare, single-leaf and clay views - and it never names a species: only the headless entry point resolves a preset id. `beginGrowth(family)` advances a tree incrementally year by year and renders either full seasonal phenology (`draw(age)`) or smooth multi-year unfolding (`drawUnfolding(age)`). The same handle takes what stands in the tree's light and what is cut from it: `setObstacles` installs solid light occluders from germination, `cut` removes everything inside a region from the last year grown, limbs, twigs and leaves, and returns what went, and `pickWood` finds the wood a ray meets, at the place it is drawn, which is where `cut` takes it; Tree Studio's Scene tab edits both under **Obstacles & Pruning** and draws them as guides that are no part of the tree. Appearance is numbers, not textures: a material row on the family carries the bark and leaf colours, the bark's roughness, the hue and brightness ranges each leaf varies inside and how far the crown's interior is darkened, while a separate scene row carries the sun, the sky, the ground, wind, and the shadow controls; both reach the shaders as uniforms and no shader path branches on a species. Every lit pass, the forest's included, draws linear radiance into one float picture (`Rgba16Float`, one sample per pixel for browser forests, otherwise four when the adapter supports all the targets and one when it does not), lit by the sun and by the sky: the scene row's sky and ground baked into a 64-texel cube whose levels run from a mirror's view to diffuse light, rebaked only when the row's sky, ground or sun changes (`ibl.rs`). Ground, terrain, water, undergrowth, bark, leaves, and specular reflections all read the cube; a shared half-resolution depth prepass feeds Ground-Truth Ambient Occlusion (GTAO, applied strictly to indirect/IBL light) and short screen-space sun-ray contact shadows (`ssao.rs`). The post pass grades each lit frame (`hdr.rs`): a soft glow from whatever outshines a lit white surface and a neutral photographic daylight AgX tone curve, written as linear light the sRGB target encodes. The clay view draws the neutral room this renderer started as - no material, no sun, no SSAO, no tone map - so geometry can still be judged with nothing over it. The crown is not one draw: a compute pass reads every placement, projects the leaf element's extent to a pixel size and gives that leaf the coarsest level whose outline deviation projects under half a pixel, or the unseen bucket if it is outside the frustum; the renderer caches that selection when the camera holds the whole tree and issues one indexed indirect draw per level. A level is a subset of the element's own sections, so a coarse leaf's vertices are a fine leaf's and no placement, count or bound changes with the level drawn.

The live browser forest combines one offset sample per pixel with the previous view, checking depth and nearby colours. Its near shadow map can carry over for one short step in a gentle wind. The woodland mirror uses up to 480 × 270 pixels. At display size, the four-sample forest path resolves its graded samples across neighbouring pixels. The filter eases between two pixels on a moving camera, a pixel and a half in wind alone and zero when both stop. Larger backing images keep their Mitchell filter and offset captures use their own samples.

Studio and Landscape share a world-space wind field. Choose **Send gust** in Studio’s Wind section or beside Landscape’s wind slider to launch a three-second pulse, even in calm weather. **Wind field** toggles the travelling fronts while retaining the mechanical wind and contact response. Both WebGPU renderers expose `setWindField(enabled)` and `addWindEmitter(x, z, radius, strength)` in world metres. Advance `WebForestRenderer.setWindTime(seconds)` through the pulse. Studio’s `WebRenderer.frame()` advances time automatically. The reference renderer samples one 128×128 velocity texture in the colour and shadow passes and on the creek. In Rust, `MotionHierarchy::merge_schedule()` orders joints by cumulative tip travel. Use `mapping_for_error(metres)` or `mapping_for_count(k)` for the surviving ancestor of each run.

The sun writes one 2,048-square depth map with contact-hardening PCSS filtering (blocker search + distance-scaled Vogel-disk PCF, falling back to 3×3 box PCF when the sun angular radius is zero). Where a texel covers more than two pixels the search asks all round the place and wherever the filter would read; further off it asks eight texels, since a miss is too small to see there, and the two blend in between. A forest does without the closer search. Wood casters are a prefix of whole runs ordered by largest radius; foliage casters use a fixed placement stride at the coarsest level, scaling each retained surface by the square root of the stride about its centre, and move with the structural wind limbs. The connector stays fixed. The shared read offsets the receiver along its normal and treats taps outside the map as lit. The caster sets do not depend on camera selection.

The tree grows; no authored envelope shapes it. Each bud carries a continuous physiological age governed by `/traits` wood and form parameters, light read through the tree and a carbon balance decide which shoots live, and the crown's outline is the grown tree's. No species has a rule or a stage the others lack: an oak and a spruce are two sets of rows of the same table, and a walk between them changes the tree by degree. The leaf is a row too - lobe count, lobe depth and section roundness draw the outline, forward lean, lean rise and surface contact place it on its shoot - so there is no anatomy to switch between. A branch's section is the sapwood its leaf needs plus the heartwood it has kept.

Botanical and output changes have separate owners. A representative development exercise and the retained test mapping are in [the migration guide](https://github.com/DanielKillenberger/telperion/blob/master/tests/migration/README.md#changing-a-rule-or-an-output). Native mesh-free examples are exercised in `crates/telperion-core/src/suite/field.rs`; browser binding ownership and failure recovery are checked in `tests/browser/bindings.mjs`, and the page on a real GPU in `tests/browser/render.mjs`.

## Build and develop

The root package builds the generator from `crates/telperion-core/`, `crates/telperion-wasm/` and `src/`. The private `@telperion/render` workspace in `packages/render/` wraps `crates/telperion-render/` for the browser. Run npm commands from the repository root.

| App | Source | Path on the dev server |
| --- | --- | --- |
| Tree Studio | `apps/studio/` | `/`, and `/tree/<species>` for a known tree |
| What Telperion is | `apps/about/` | `/about` |
| Valley Landscape | `apps/landscape/` | `/landscape.html` |
| Field probe | `apps/field-probe/` | `/field-probe.html` |

Install Rust through rustup, then:

```sh
rustup toolchain install 1.98.1 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.128   # the version Cargo.lock pins
npm ci
npm run rust:build
npm run wasm:build
npm run render:build
npm run rust:test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
npm test
npm run typecheck
npm run build
npm run test:dist
npm run site:build
npx playwright install chromium
npm run test:bindings
npm run test:three
npm run test:render
npm run dev
```

The repository pins Rust in `rust-toolchain.toml`. The renderer build checks the installed `wasm-bindgen` version before generating the browser bindings.

- `npm run dev` builds both Wasm modules, checks the preset metadata and starts Vite for all four apps. `npm test` does the same preparation before running the tests. `npm run typecheck` builds the renderer bindings before checking TypeScript.
- `npm run build` writes the npm package files to `dist/`. The generator loads `telperion.wasm` beside `telperion.js` or `field.js`. Consumers need neither Rust nor the reference renderer. `npm run test:dist` checks the built package.
- `npm run site:build` writes Tree Studio, Valley Landscape, Gift, Use it and About to `dist-site/` for static hosting on Cloudflare Pages. The field probe is development-only.
- [Deploy the public library](https://github.com/DanielKillenberger/telperion/blob/master/docs/public-library-deploy.md) for instant publishing with Pages Functions, D1 and R2.

Flowering families can emit light through the numeric rows under `/supernatural/light`.
The studio supplies presentation seconds independently of season. Native callers use
`Renderer::set_time(seconds)`. A zero strength or a disabled group leaves the tree unlit
by its own flowers. Period and phase set the cycle length in seconds and offset in turns.
Depth controls the dip, and shape sharpens the peak. Below one second the dip fades
to steady light at zero. Below one metre per second the drop count fades to zero too.
Dew requires a target that supports additive blending. Native callers can check
`Renderer::frame_error()` after drawing. The still runner accepts `--time`
and `--beside` for a pair on shared ground, with
separate sun maps and two diffuse sources. For example, at the first crossover

```sh
cargo run --profile ci -p telperion-render --example headless -- \
  --preset telperion --beside laurelin --seed 1 --time 7 --size 1152x680 \
  --camera '{"azimuth":0,"elevation":-6,"fill":0.72,"targetHeight":0.47}' --out /tmp/pair.png
```

A still without a browser, from the same renderer:

```sh
cargo run --release -p telperion-render --example headless -- \
  --preset norway-spruce --seed 7 --view whole --out /tmp/spruce.png \
  [--timing /tmp/spruce.json] [--orbit] [--level <n>] [--scene <json>]
```

`--view` takes `whole`, `bare`, `leaf` or `clay`; the first three are lit and the last is the neutral room, which is how geometry is inspected with no material, sun or tone map over it. `--scene <json>` replaces the default scene row for the frame - the sun's azimuth, elevation and colour, the sky's zenith and horizon and the ground, plus the shadow controls - as the row's own JSON under the field names the panel shows (`{"sunElevation": 24, "skyHorizonBlue": 1.1}`, every field optional); an unknown field is refused with the list of the real ones and a value outside its range with the range it wanted. The default is the clear neutral day: the sun at azimuth 135 and elevation 30, `skyGlow: 0.6` (0–4), the glow round the sun as a multiple of the sun's colour; `groundDryRed/Green/Blue: 0.145/0.15/0.075` (each 0–1), the colour the ground turns toward in broad patches, by `groundVariation: 0.5` (0–1); and `hazeDistance: 500` (0–5000 metres), over which the floor beyond the subject fades into the horizon - the tree and the figure are never hazed. Each of glow, variation and haze at zero is off. The shadow defaults are `casterStride: 4` (1–64), `shadowFilterTexels: 1` (0–3) and `shadowNormalOffset: 1` (0–4). Offset uses the fitted world size of a map texel, and the wood is surfaced for the sun at half a texel's error; stride and kernel radius truncate to whole counts. Stride one keeps every placement, and filter radius zero keeps a single hardware comparison. A stride above the placement count legally empties that caster set. The material row is the family's, so it arrives with the preset. `--level <n>` holds every leaf of the frame at one level instead of letting selection choose, which is how a single level's cost is measured on its own. `--orbit` turns the camera one full revolution about the subject at the hero pose's elevation and distance while the timing session runs; the still beside it is always the hero pose, because the orbit is what is measured and not what is judged.

The same target walks between two presets:

```sh
cargo run --release -p telperion-render --example headless -- \
  --preset oregon-white-oak --to norway-spruce --seed 7 --frames 240 \
  --out /tmp/walk/frame.png
```

The material row also controls procedural surface detail: `ridgeScale` and
`plateScale` (0–1 metres), `furrowStrength` and `roughnessDetail` (0–1),
`veinScale` (0–32 pairs per blade), `veinContrast` (0–1),
`transmissionStrength` (0–1), linear `transmissionRed/Green/Blue` (each 0–1),
and `thickness` (0–8 optical depth). Studio, Forest and Unreal 5.9 share
one leaf calculation. Each point transmits the peak-normalized tint times strength
times `exp(-depth)`. Near-black tints fade smoothly to zero. Red-dominant
leaves absorb more green. Veins increase local depth, margins thin and woody
connectors block transmission. Each engine supplies its own light and shadows.
Studio and Forest return diffuse light from nearby foliage and the ground
to shaded blades. Curl keeps its shadow lookup on the casting surface.
Close-up stills and idle Studio views redraw when the wood needs larger
geometry buffers. Unreal reserves highlight headroom for strongly red leaves.
Round sections suppress
vein and margin tone. Ridge scale sets circumferential ridge spacing; plate
scale sets staggered scale height, bounded to 1.5–2 ridge widths so long
furrows still carry short scales.
Larger plate-to-ridge ratios deepen and lengthen the shouldered furrows.
Furrow strength independently narrows and shallows those gaps; zero keeps
the plates and flakes with narrow outlines. It defaults to one for older rows.
Flat faces have lifted lower edges and finer flakes derived from those same
two lengths. Zero ridge scale disables relief; zero plate scale leaves ridges
without cross-fissures. The young-wood fade spans diameters of two to five
ridge widths; relief continues strengthening with girth on mature runs.
Both axial distance and circumferential arc length supply pixel footprints.
Noise, plates and flakes fade to their means before becoming unresolved;
edge support expands with the footprint to suppress sharp normal harmonics.
The shading normal differentiates this filtered height at the fragment,
holding the footprint fixed, so changing the filter does not create relief.
Four subpixel shading evaluations integrate the normal's nonlinear lighting;
the geometry coverage and existing shadow lookup are unchanged.
These fields change how the wood is drawn, never the tree that grew.

Colour and cavity are numeric rows too. `fissureRed/Green/Blue` and
`crestRed/Green/Blue` (linear offsets, −1–1) tint the relief's lows and highs,
weighted by `fissureStrength` and `crestStrength` (0–1).
`barkMottleScale` (0–8 metres) and `barkMottleStrength` (0–1) vary colour
along the wood; the noise fades with its pixel footprint. `cavityStrength`
(0–1) cuts sun and ambient light in low relief and within one radius of the
ground, and in concave fork necks derived from the existing surface normals.
Disconnected crossing limbs do not gain a contact term. `bladeMottleScale` (0–32 noise cells per blade length) and
`bladeMottleStrength` (0–1) vary each blade with its placement's stable seed.
`marginWidth` (0–0.5 of the half-blade) adds `marginRed/Green/Blue`
(linear offsets, −1–1) at the sides and tip; `cuticleGloss` (0–1) narrows the
front face's one sun highlight, below. `skyOcclusionStrength` (0–1)
cuts the sky hemisphere by crown depth on wood and leaves, preserving ground
bounce; leaf interior darkening still multiplies the remaining ambient light.
All nineteen of those additions default to zero. Zero scale disables mottling;
zero width disables the margin. A needle stays matte and uniform through its row.

To fill out a leafy shoot, raise `/canopy/axillaryFlush` from 0 to 1.
A tuft of smaller blades opens in each primary leaf axil. Try it with
`/canopy/oppositeLeaves` at 1 for paired Rosemary sprigs or at 0 for spiral
needle clusters. [How the grower places fascicles](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#axillary-leaf-fascicles).

Branches and fine shoots share their response to light, gravity and bud
release. Set `/traits/form/shootMaxM` for potential extension and
`branchReadiness` for lateral buds. A slender shoot bends more under the
same load than a thick bough. The shoots of one branch differ in strength:
a few are long and stout, most short and thin. `twigDroopLo` and
`twigDroopHi` set the signed response as the shoot ages. Existing recipes keep their four
[fine-shoot modifiers](https://github.com/DanielKillenberger/telperion/blob/master/docs/parameters.md#traitsformtwigreachm).

For upright leafy wands, raise `/canopy/caulineStemShare` to move foliage from side twigs onto young stems. Raise `/traits/form/shootOrthotropy` to turn lateral shoots toward the sky. On needle shoots, `/canopy/leafSplay` opens mature blades while the tip stays cupped. All three start at zero. Try `/element/tipSharpness` at 0.02 for rounded ends. See the [rosemary study](https://github.com/DanielKillenberger/telperion/blob/master/crates/telperion-core/tests/rosemary.json).

For active evergreen shoots, raise `/canopy/apicalTuft` toward 1. The youngest wood tapers where retained leaves shelter the growing tip. Bare ends stay rounded, including bends beyond the last spray. On a shrub, try `/canopy/basalShedding` at 0.35. The bottom 7% of the plant sheds its shoot leaves and shoots gradually regain full foliage by 35% of the plant’s height. Both parameters start at zero.

In Tree Studio, set `/element/marginRoll` below zero to roll a blade's edges
under or above zero to roll them upward (−1 to 1). The inner half retains
the midrib and cup. Raise `/material/leafBackPubescence` from 0 to 1 to
silver the underside with a matte layer of fine hairs while keeping the
upper cuticle glossy. Both parameters default to zero.

Wood uses a rough diffuse response and a GGX highlight. `barkRoughness`
sets its base width. The darkest crevices reflect less light than the ridges.
A leaf's front highlight combines a sharper waxy cuticle with a broader
epidermal reflection. `cuticleGloss` narrows the highlight, and unresolved
surface variation broadens it again. A multiple-scattering approximation
returns some light lost between the microscopic facets. `barkReflectance`
and `leafReflectance` (0–1, default 0.04) set the normal-incidence reference
for Schlick Fresnel. Each surface gives up the reflected share of its
direct diffuse light. Below the relief, `barkGrainScale` (0–0.05 metres, a
cell) with `barkGrainStrength` (0–1), and `bladeGrainScale` (0–256 cells per
blade length) with `bladeGrainStrength` (0–1), vary the colour and tilt the
normal at the pixel and fade to their mean with the footprint like the mottle,
so distant wood and leaves converge to their smooth means. Zero grain leaves
both smooth.

Plates are the field's second primitive, and structure rather than tint.
`plateCellScale` (0-1 metres) is one plate's width across the run before girth
scales it; zero leaves the field the parallel ridges it was. `plateStretch`
(0-16) is how much longer a plate runs than it is wide, so an oak wears long
blocks and a pine short plates off one row, whether the bark peels or not. A furrow is where two
sites stand equally near, walled at a seventh of a plate's width and cut a
twentieth of it deep. `plateFurrowWidth` (0-1) widens the flat floor of that
furrow, up to a fifth of a plate's width, so a bigger plate carries a wider
furrow off the same row; zero leaves the hairline the network cuts between
two faces. The floor is integrated against the footprint like every other
band, and the mean the far path returns falls away with it. `plateDome` (0-1) raises a face from its own edge
towards its middle and `plateEdgeLift` (0-1) stands its rim off the furrow
beside it. `plateIdentity` (0-1) is how much of its own a plate keeps: how
proud it stands, how far it leans across its run, and the value and cast it
holds against its neighbours. The network is footprint-faded on both axes,
converging to a mean the colour range carries, so a distant trunk neither
aliases nor steps.

`weatheringStrength` (0-1) greys and lightens a plate face against the fresher
wood a furrow keeps, tinted by `weatheringRed/Green/Blue` (linear offsets,
-1-1). `orientationStrength` (0-1) with `orientationRed/Green/Blue` colours
the side turned away from the sun and the foot of the trunk - what damp growth
would look like, not damp growth itself. `directionalOcclusion` (0-1) walks
the height field towards the sun and darkens a furrow floor its own crest
stands over, which leaves the sun side of the same furrow lit; it adds no
light and changes no shadow map. `depthStrength` (0-1) gives the relief depth
beyond the shaded normal: furrowed bark on a trunk or limb moves the drawn mesh
by it, papery bark and twigs a traced ray. Close up and from across a meadow it
is the same relief, which fades only as the picture stops resolving it. All
fifteen default to zero, and with them at zero a document renders exactly as it
did before they existed.

Smooth bark is colour rather than relief. `lichenScale` (0-1 metres) is the
size of the cells lichen patches scatter over, and `lichenCoverage` (0-1) the
share of them holding one; a patch is a sphere cut by the bark's own surface,
so most show small and a few broad, over two octaves. `lichenStrength` (0-1)
covers the bark with `lichenRed/Green/Blue` (linear reflectance, 0-1).
`lenticelDensity` (0-400 rows a metre) and `lenticelLength` (0-0.5 metres,
the longest dash across the wood) lay short horizontal dashes;
`lenticelStrength` (0-1) is how far one shows and how deep a shallow groove it
cuts into the relief, and `lenticelTint` (-1-1) its value against the bark,
-1 black. `peelCurl` (0-1) turns the plate network into strips peeling across
the wood: they stretch up to four plates wide, lift at their lower edge, and
that share of them has peeled away to `peelRed/Green/Blue` (linear
reflectance, 0-1), the inner bark. Where `barkShedding` is above zero, what
it sheds takes the strips' place: as paper on bark that curls, and in flakes at
a `peelCurl` of 0. The share rides on the relief's own maturity, so the old wood
at the base peels and the young stem does not. All fourteen default to zero and
are footprint-faded to their means, and at zero a document renders exactly as it
did before they existed.

`barkMoss` (0-1) is how readily moss grows on this bark where the plant lives: 0
is none (a dry, sunny site, or bark that sheds), 0.5 a light green foot, 1 a
thick cover (a damp, shaded site). A family that does not state it has 0.5. Moss
keeps to the lower trunk and thickens on its shaded side, on upward faces and in
the valleys between roots.

`barkFibre` (0-1) is the share of long fibres in the outer bark. Cypresses,
junipers and redwoods have it: their bark splits along the grain and comes off in
long flat strips that lift at an edge. At 0, the default, bark breaks into plates
as before. Between the two the plates fade and the strips grow. A papery skin with
lenticels or peeling curls has no fibrous layer to tear, so there it does little or
nothing.

Foliage selection compacts each level in placement-index order. Equal-depth
leaf samples therefore resolve consistently when the same frame is redrawn.

`--to <preset>` renders a numbered PNG sequence instead of one still: `--frames <n>` frames, 240 by default, each the blend of the two families at the one seed, all of them at the hero pose the first frame's bounds fixed. `--out` names the sequence, so `--out /tmp/walk/frame.png` writes `/tmp/walk/frame-0001.png` onward with `transition.json` beside them, naming both presets, the seed, the size, the frame count, the rate of 24 a second and what the encoder did. When `ffmpeg` is on the path the frames are assembled into `transition.mp4` at that rate; when it is not, the run says so in one line and keeps the sequence, which is the artefact either way.

The same walk stated in seconds, eased, with the camera between the two trees:

```sh
cargo run --release -p telperion-render --example headless -- \
  --preset oregon-white-oak --to norway-spruce --seed 7 \
  --walk 12 --hold 2 --sweep 35 --size 1920x1080 --out .flow/evidence/fn25/whole/frame.png
```

`--walk <seconds>` gives the blend a length in seconds at 24 frames a second instead of a frame count, and eases it with a smoothstep so the walk leaves and arrives at rest. `--hold <seconds>` holds that many seconds of frames at each end, at the near family before the walk and the far one after it. `--sweep <degrees>` turns the camera that many degrees of azimuth across the whole sequence, holds included, so the shot keeps drifting while the tree stands still. A walk also changes what the camera is: instead of the first frame's pose held throughout, it eases between the two ends' own hero poses - what it looks at, how far back it stands and how high - so neither tree is framed for the other. `--view leaf` walks the same way on the leaf of each end. `--walk` and `--frames` are two ways to say one length and refuse each other; a walk of zero seconds, a negative hold, or a sweep outside -360 to 360 degrees is refused by the name of the flag. `transition.json` carries the walk, the hold, the sweep and the ease beside the frames.

```sh
node scripts/scenic-cut.mjs --out .flow/evidence/fn25/scenic.mp4
```

`scripts/scenic-cut.mjs` cuts a whole-tree sequence and a leaf sequence, both already on disk, into the one clip: a half-second crossfade from the first into the second, a light grade of contrast, warmth and a soft vignette, and one ffmpeg encode to 1920 by 1080 H.264 at 24 frames a second. It writes `scenic.json` beside the clip naming every input, the grade and the exact invocation, and it re-reads the finished file rather than assuming it. It renders nothing itself, refuses a sequence it cannot find by naming the path, and on a machine with no `ffmpeg` says so in one line and leaves the sequences standing.

`npm run test:bindings` holds the Wasm binding to its contract (`tests/browser/bindings.mjs`) in a plain headless Chromium, which needs no adapter at all; CI's `bindings` job runs it when one of its inputs changed. `npm run test:three` draws a moving tree through `@telperion/three` in the same Chromium, on its software WebGL 2, and holds the GPU's bend to `deformPoint` (`tests/browser/three-motion.mjs`), then checks that a tree merged into one mesh is lit like the tree it came from (`tests/browser/three-light.mjs`), and that two small trees' steps of detail look like the tree they stand for (`tests/browser/three-steps.mjs`); CI's `three` jobs run it. `npm run rust:test:wasm` runs the field package's browser suite (`tests/browser/field.mjs`), which grows its trees on the CPU in a browser worker: it needs Chromium and Playwright, and no CI job runs it. `npm run test:render` drives the page on hardware WebGPU: it needs a display, and skips with the renderer's own words when the machine offers no hardware adapter.

## Measurements and limits

Rendering is measured by the renderer's own GPU timing session - conditioning frames, warmup and measured samples, with a verdict that is `valid`, `unavailable`, `disjoint` or `contended`, and no millisecond figure at all unless the verdict is valid. A record carries `p50_ms` and `p95_ms` for the vegetation span (depth prepass, half-res SSAO, room, vegetation shading and HDR tone/composite on lit frames), `selection_p50_ms` and `selection_p95_ms` for the compute pass that chose the levels, `shadow_p50_ms` and `shadow_p95_ms` for the depth pass the sun writes its map in, `total_p50_ms` and `total_p95_ms` for the three added frame by frame and then ranked, `multisample`, the samples a pixel the frame was actually drawn at, `caster_triangles` and `caster_instances`, the wood triangles and foliage placements submitted to the sun, and `levels`, one entry per level with its tolerance in metres and the median instance count it drew, the last being the leaves no level drew. An orbit session adds `wall_p50_ms`, `wall_p95_ms`, `wall_max_ms` and `wall_frames`, the frame-to-frame wall clock of the loop that drew them. An invalid GPU record omits GPU percentiles and level medians; multisample and caster counts remain, and a valid wall series is reported independently. The adapter line identifies the comparison sampling mode (WebGPU reports the requested mode; native adapters are checked for linear filtering). The [FN22 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn22/REPORT.md) records the native and browser sessions for oak and spruce before level selection, the [FN23 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn23/REPORT.md) the same sessions after it, and the [FN14 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn14/REPORT.md) the same sessions again with the sun, its shadow map and four samples a pixel in the frame, each beside the stills they were measured on. The [FN27 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn27/REPORT.md) adds the coarse casters and filtered comparison: it closes fn-14's coarse-caster, browser-type and stale-view-documentation follow-ups, returns the native oak under 3.8 ms, and records the spruce with needle aggregation as its next performance step. Its visual verdicts remain with the owner. That is the rendering path, and it is unrelated to the rejected GPU query backend below, which was about generation and occupancy rather than drawing.

The [FN8 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn8/REPORT.md) owns the matched full-build measurements, binding costs, native observations, memory-domain limits and GPU results. CPU generation latency and GPU frame time are separate measurements. Wasm linear-memory capacity is a high-water allocation, not live heap or total browser memory; release allows allocator reuse and dispose allows host reclamation once references are gone. Scene replacement retains the previous tree until the new build succeeds, so transient coexistence matters.

The [FN12 generation report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn12/REPORT.md) records a **rejected
production GPU query candidate**. All cold workloads were slower and f32 contact
results differed from the f64 CPU reference. A giant 64³ resident query improved
locally, but did not qualify a complete lifecycle or the general precision contract.
Skeleton and field-construction GPU performance remain inconclusive; only their
CPU stages and code dependencies were examined. That experiment introduced no
production GPU query entry point. The rejected WebGPU implementation, runner and dedicated tests have
been removed. The report retains final timing and correctness evidence from Linux
Chromium 151 and an RTX 3080. The field snapshot and cube query its
[CPU reproduction tools](https://github.com/DanielKillenberger/telperion/blob/master/scripts/benchmarks/generation.md) read were removed in
0.2.0 (fn-257: the field is read out to a grid), so those tools are the report's
record and no longer run against the package.

Every tree grows on one grower, on the CPU (`mesh::build`, the main entry's
`TreeEngine.build`, the repo renderer's `setTree`); the device draws the built tree.

The archived [FN7 surface experiment](https://github.com/DanielKillenberger/telperion/blob/master/experiments/rust-surface-benchmark/REPORT.md) measured a narrower and older workload. Its numbers are historical, not a full-engine migration result. Further botanical realism and species visual QA remain future work. Bark and foliage are now judged lit - colour, sun, shadow and the crown's own depth, beside the reference photographs - and the clay view remains for judging geometry alone; procedural bark relief, leaf veins and two-sided leaf transmission are implemented, with owner judgments at the close-up scales still pending. Full lifecycle simulation is not implemented.

## License

MIT

Historical measurement payloads and the frozen FN7 implementation live in Git history. The reports link to their pinned archive. The remaining generation benchmark runners live in `scripts/benchmarks/` and write results outside the repository by default; the browser rendering runners retired with the Three.js stage. Retrieve the old evidence without changing this checkout:

```sh
mkdir -p /tmp/telperion-history
git archive 1922505a8a396d73b335974eabf6a9faf33ccd62 .flow/evidence experiments/rust-surface-benchmark | tar -x -C /tmp/telperion-history
```

## Species and reproducible specimens

The viewer's species selector lists Oregon white oak
(`oregon-white-oak`, *Quercus garryana*), Norway spruce (`norway-spruce`,
*Picea abies*), European beech (`european-beech`), silver birch
(`silver-birch`), date palm (`date-palm`), Yoshino cherry
(`yoshino-cherry`, *Prunus × yedoensis*), Scots pine (`scots-pine`,
*Pinus sylvestris*), weeping willow (`weeping-willow`, *Salix babylonica*)
and Japanese maple (`japanese-maple`, *Acer palmatum*), alongside Telperion
and Laurelin. Older links that name `ordinary` still open the engine's
baseline tree, which is no longer listed. Choose species independently of the unsigned
32-bit specimen seed; changing species preserves the seed. Within a stated generator revision and backend, family
parameters and seed identify the specimen; generated output may change as the
engine improves. Cross-revision byte equality is not promised
(see STRATEGY.md, Attributability). Different seeds vary structure and
placement, not species identity. Whole, bare-branch and single-leaf views
support inspection; the leaf view isolates one placed unit at generated scale.
Open `/?species=norway-spruce&seed=1` to load a full-foliage specimen directly.

Browser consumers can use `presetById('oregon-white-oak')` (from the main
entry or `telperion/presets`), set `family.skeleton.seed`, then pass the
family to `TreeEngine.build` or `growField`. In the workspace, the renderer
returned by `createRenderer` from `@telperion/render` takes the same family
in `setTree` and `beginGrowth`. These methods reject a preset id alone. Native
consumers use `Preset::OregonWhiteOak.parameters()` or
`Preset::NorwaySpruce.parameters()`. Unknown identities are rejected. Natural
presets disable the separate supernatural group; Telperion and Laurelin enable
it explicitly. Botanical lean and gravitropism remain independent.

Every leaf a tree grows is drawn, on the limb that grew it ([how](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#every-leaf-grown-is-drawn)).
Leaf and needle placement is a stage of the pipeline and private to it; a
native consumer takes the placed leaves from `pipeline::build`'s `leaves`
output ([docs/native-entry.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md)).

The [frozen botanical profiles](https://github.com/DanielKillenberger/telperion/blob/master/.flow/evidence/fn9/profiles.json) define mature
open-grown contexts, source-backed dimensional gates, contextual estimates and
unknown quantities. [References](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn9/REFERENCES.md) attribute the
photographs and research; [cross-seed QA](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn9/REPORT.md) records
remaining fidelity failures. A numeric pass alone is not botanical approval.

The [comparative botanical benchmark](https://github.com/DanielKillenberger/telperion/blob/master/.flow/evidence/fn19/REPORT.md) freezes twelve
mature oak/spruce specimens, structural distributions and matched anatomy views.
Its [record](https://github.com/DanielKillenberger/telperion/blob/master/tests/migration/README.md#comparative-botanical-benchmark-fn19)
separates collection failures, engineering inspection and pending independent
botanical assessment; the rig itself measured the Three.js renderer and is
retired with that renderer.
