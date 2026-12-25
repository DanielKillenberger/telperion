# Changelog

## Unreleased

On `master`, against 0.5.0. The next release is 1.0; npm still has 0.5.0.

### Breaking changes and migration

[docs/migration-1.0.md](docs/migration-1.0.md) has the full steps.

- **Seeds grow different trees.** Every shipped preset grows a different specimen at the same seed and age. The growth laws changed for all of them and most presets were retuned (#240, #241, #249, #299, #307, #316, #318). Stay on 0.5.0 if you need a particular tree again.
- **Saved families need old parameters removed (#259, #261, #264).** 79 parameters are gone: most of `/skeleton` and `/radii`, `/shellDepth`, `/canopy/divergence`, and `/surface/lobes`, `lobeDepth` and `twistRate`. The engine refuses a family that still carries one and names it. The migration guide has a function that converts a family. It keeps the ones that still count. `/surface/cambialFluting` and `/surface/spiralGrain` take the place of the three surface parameters.
- **Flowers open on a date (#307).** A saved family that flowers may show none until its date is converted, because leaves and flowers now share one calendar. The function in the migration guide does this.
- **`PRESETS` no longer lists Ordinary (#271).** Use `ORDINARY` or `presetById("ordinary")`, which still work. `PRESETS[0]` is now a different tree.
- **The leaf mesh is the uncut blade, and a mask cuts it (#232, #324).** The lobes of a leaf used to be cut into the mesh. Now the texture `foliage.mask` holds the outline. `telperion/three` applies it to the picture and the shadow, and GLB exports carry it as a texture on the leaf material. An oak leaf keeps its lobes and takes 60 triangles where it took 172. European beech and silver birch leaves now show their teeth. If you draw `foliage.positions` with your own material, [apply the mask](packages/three/README.md#the-leafs-outline), or the leaves are smooth ovals. The mask is `null` where the mesh already is the outline, as for needles. It adds about 0.1 s to the first build of a leaf; `mask: false` leaves it out.

### Unreal Engine 5.9 plugin (beta, Linux)

New since 0.5.0. Until 1.0 you build it from this repository; 1.0 brings a Linux zip that needs no Rust toolchain. The plugin is off by default: switch it on under **Edit > Plugins**. A project that already used the plugin from this repository must do so once too. See [docs/unreal-plugin.md](docs/unreal-plugin.md).

- **Trees that grow, bend and fall (#228).** `ATelperionTreeActor` grows any shipped preset or a blend of two at runtime. Wind, pushes, axe strikes, pruning and felling move the same limbs, and boughs come to rest on the ground.
- **Procedural bark and leaves (#237, #242, #251, #311, #322, #323).** The default materials use the same formulas as Tree Studio and ship no image textures.
- **Your own species (#313).** `LoadFamilyJson`, `LoadFamilyJsonFile`, `SetParameters` or the component's **Family Json Path** grow a species exported from Studio, MCP or `tune`. Input it cannot use is refused with the reason, and the current tree stays.
- **Many trees in real time (#309, #310).** 48 trees with wind, ray-traced shadows and Lumen drew at about 39 FPS at 1080p on an RTX 3080. `SetSeason` changes the season without rebuilding the tree, and moving colliders push wood and leaves aside.
- **Cherries in bloom at a distance (#336).** Flowers far away are drawn with fewer triangles and the crown keeps its density. A forest view with a cherry in full bloom went from 71 to 43 ms a frame at 1080p on an RTX 3080.
- **Growth on screen (#312, #315).** `StepGrowthYearAsync` builds the next year on a worker thread. `SetGrowthProgress` moves leaves and shoots through the year. The largest frame at a year change fell from 213–219 ms to 37–53 ms. `GrowthYearsAhead` builds several years before they are shown, so a fast time-lapse does not wait for a big tree.
- **Autumn and motion (#315).** Leaves write motion vectors, fall one by one with their shadow, and take their autumn colour against the light. Blossoms hang on stalks.
- **Far trees keep their twigs.** Each coarser level of the wood draws the branches and twigs with fewer sides and rings, so no leaf hangs in the air. A 30-year-old oak has about 452,000 wood triangles up close and 38,000 from 40 m away. In the C interface `telperion_mesh_wood_level_count` and `telperion_mesh_wood_level` give these levels.
- **Needles keep their shape.** A pine or spruce shoot is drawn with its needles until they are about a pixel wide, where it used to turn into a plain stick from about 3 m. A conifer a few metres away costs 2 to 5 ms more a frame.
- **No hitch when leaves open.** A tree no longer rebuilds all its leaves when they start or stop opening. In a forest of 31 trees that took 90 ms.
- **`FoliageLodPixelError` is about broad leaves only**, and the same picture now needs a number a third higher: the default went from 4.8 to 6.4. If you set your own value, about 4/3 of it looks the same. The number is now in real pixels. Needles, scales and flowers keep to a pixel or two of their own.

### npm package

- **Fruit and developing flowers (#276, #307).** `organ.coords` and `organ.development` give each flower's petal size, fruit size, ripeness and stalk growth. `telperion/three` draws all four. With `WebGPURenderer`, pass `three/tsl` as an option: `buildThreeTree(output, family, { tsl })`.
- **Light in the crown (#338).** `telperion/three` shades a crown as the Studio does: light shines through leaves and petals, the inside of the crown is darker, and wood takes its colour from its age. It uses your scene's own lights, shadows and fog, with `WebGLRenderer` and, given `{ tsl }`, `WebGPURenderer`. `crownLight: false` turns it off. Wood geometry now has a `color` attribute, and wood, leaves and flowers an `aShade` one; flowers also have `aAlong`. A material of your own keeps working and may read them. `foliage.skyVisibility`, `organ.skyVisibility` and each chunk's `barkAges` hold the numbers for your own shader. See [the package's README](packages/three/README.md#light-in-the-crown).
- **Bark and leaves up close.** `telperion/three` draws the Studio's bark ridges, furrows and moss, and a leaf's veins, mottle, margin, wax and felt, with `WebGLRenderer` and, given `{ tsl }`, `WebGPURenderer`. A worker bakes two small maps for each species after the tree is built. The tree stands in plain colours until then, and `tree.ready` says when it is complete. `maps` sets the maps' size or turns them off. If you merge the tree's meshes into one, build it with `merged: true`. Wood has a new `aBark` attribute, leaves have `aAlong` too, and it holds two numbers where it held one. In the package, each chunk's `barkChart` and `output.maps` hold the same for your own shader, and `bakeMaps` bakes the maps. See [the package's README](packages/three/README.md#bark-and-leaves-up-close).
- **Peeling bark, pores and flower stalks.** `telperion/three` draws the pores of birch and cherry bark, bark that curls or is shed, and the stalks, cups and hanging clusters of flowers in their own colours. The shaders for these are two files of their own, fetched only for a tree that has them. `organ.stalks` holds the measures and colours of the stalks. `organ.indices` now ends with the triangles of the rachis where a species has one: a shader has to lay them, and until then they have no area.
- **A forest in one object.** `ThreeForest` from the new entry `telperion/forest` draws thousands of whole trees. It chooses each tree's detail every frame from its size in the picture, and trees can be planted, moved and felled one at a time. See [many trees](packages/three/README.md#many-trees).
- **Line of sight.** The new entry `telperion/sight` tells a game how much of a target the trees hide, from 0 to 1, against the drawn wood, leaves, flowers and fruit. It needs no Wasm and no Three.js, and costs about half a microsecond a tree. It answers for one tree, a placed one or a whole stand. See [line of sight](docs/sight.md).
- **Whole trees at a distance.** Build with `steps: true`, and `buildThreeSteps` in `telperion/three` gives the tree as plain meshes from coarse to fine, to instance in a game. A 40-year-old spruce seen from 400 m is 3,300 triangles where it was 170 million, and keeps its height, outline and density. See [how to draw many trees](packages/three/README.md#many-trees).
- **Distant trees as bright as near ones.** A far spruce in `telperion/three` and `telperion/forest` showed too much bark and was lit wrongly. Nearly all of its steps are now within 10 % of the tree's own brightness, with the sun and against it, and the worst is 13 % off. Before, they were up to 15 % too bright and up to 18 % too dark. The pine got darker: with the sun behind you it is at 87 to 94 % of the tree, where it was at 95 to 98 %, and against the sun at 90 to 96 %, where it was at 92 to 99 %. The [README](packages/three/README.md#your-own-instancing) lists the steps still past 10 %.
- **Three.js 0.187 and 0.188.** `telperion/three` draws the same tree on both, with both renderers, and `WebGPURenderer` draws it in a browser without WebGPU too. On 0.188 the shader did not compile before. The peer range is now `>=0.187.0 <0.189.0`, the versions the tree is tested on. A `LightProbe` lights nothing on 0.188, by Three.js's own choice.
- **Leaf coordinates (#232).** `foliage.coords` holds two blade coordinates for every leaf vertex.
- **Aerial roots stay planted (#278).** `deformPoint` and `telperion/three` hold the foot of a prop root still while its branch moves.

### Species

- **Four new trees (#227).** Yoshino cherry, Scots pine, weeping willow and Japanese maple. With them, 11 species and the Ordinary baseline ship.
- **Oregon white oak (#241).** The crown is upright, broad and lobed at ages 40 and 80, where it used to be sparse around a few poles.
- **Cherry flowers (#316).** The Yoshino cherry carries flowers of their real size on their own stalks. The median width went from 41 to 32 mm, petals of one cluster almost never cut through each other, and side buds of young wood flower too.

### Growth and geometry

- **More difference between seeds (#249).** Seeds of one species now differ in vigour, branching, lean, clear trunk height and yearly growth.
- **One law for branches and twigs (#225, #240, #299).** Twigs extend, fork and steer as branches do, with bends at their nodes, collars and tapered tips. Close views draw more wood triangles than before.
- **A year in the tree's life (#307).** One yearly clock opens flowers, grows leaves, sets fruit, and colours and sheds leaves. `/bloom/displayPhase` sets the time of year a whole age shows, and `/bloom/seasonAdvance` moves it.
- **Fruit (#276).** Nine parameters set flowering on old wood, fruit set, growth, ripening time and skin.
- **Tall broadleaved crowns (#238).** `apicalRelaxHeightM`, `sympodialOrderDecay` and `crownClearStrength` under `/traits/form` let main boughs fork while finer branches stay calm.
- **Multi-stem trees and shrubs (#255, #288, #296, #298).** `basitony` grows more stems from the root collar and `basalStoolSpread` roots each on its own. `basalBudRelease`, `basalDecumbency` and `shootOrthotropy` shape low shrubs. `caulineStemShare` puts leaves directly on young stems. `heightScale` now goes down to 0.25 m.
- **Flat-topped crowns (#258).** `/traits/form/crownArrest` stops the leader near its final height and spreads the top into radiating boughs, as in baobab, umbrella acacia and stone pine.
- **Water-storing trunks (#250, #254, #262, #263, #268).** `/traits/wood/storageParenchyma` and `storageFocus` swell the trunk, narrow it below the main arms and raise shoulders, burls and folds.
- **Old boughs (#265).** A bough that loses its tip turns at a blunt knuckle and puts out a tuft of fine shoots.
- **Fluted and twisted trunks (#261, #264).** `/surface/cambialFluting` raises ridges that run from real roots to real branches, and `/surface/spiralGrain` winds them.
- **Aerial roots (#278).** `adventitiousRooting`, `aerialPersistence` and `rootGravitropism` under `/traits/roots` grow hanging roots that become props once they reach the soil. Palm stems no longer fold into a cuff at the ground.
- **Leaf and branch arrangement (#244, #245, #246, #273, #277, #298).** New parameters grow opposite pairs, flat conifer sprays and scales, palmate leaves and fan palms, twice-divided leaves, rosettes on branch tips, and needles that open with age.
- **Fan leaves that split part of the way.** `/canopy/leafletJoin` keeps neighbouring segments of a divided leaf joined for a share of their length, so a fan palm's leaf is one pleated blade with fingers.
- **Leaves sit the way their species says.** A grown tree now reads `upward`, `outward`, `forwardLean`, `leanRise` and `cauline` under `/canopy`, which it used to ignore, so a weeping willow's leaves hang. `/canopy/upward` reaches down to -4 for leaves that hang straight. Every broad leaf has its own placement in `foliage.leaves`, where a whole shoot of leaves had one; the number of leaves and of triangles stays the same, except where `cauline` lies between 0 and 1, which now bares some twigs.
- **Flower stalks that fork.** With `/bloom/stalkBranching` above 0 the stalks of a cluster bear smaller stalks, as in rowan, elder and mango, and the head breaks up into groups. A cluster holds any number of flowers; `/bloom/florets` used to stop at 64. No shipped preset forks yet.
- **A cluster moves as one in the wind.** In Studio and `telperion/three` each flower used to follow the limb nearest to itself and could pull off its cluster's axis. All of them now follow the limb the cluster sits on. This changes how Telperion and Laurelin move; at rest they are the same.
- **Leaf edges (#232, #289).** `palmate`, `serrationDepth`, `serrationCount` and `marginRoll` under `/element` shape rays, teeth and rolled edges.
- **Tubular and two-lipped flowers (#281).** `corollaFusion`, `bilateralSymmetry` and `lowerLipScale` under `/bloom`.
- **Joined forks and roots (#266, #270, #275, #283, #311).** Limbs, fine shoots and main roots meet the wood they grow from without a seam.
- **A cut leaves nothing behind (#326).** `GrowthSession::cut` removes every twig, leaf and flower that starts inside the region. A twig that crosses the edge ends there in a flat face, as a cut limb does. Twigs used to keep their full length, up to 1.9 m past the cut. The Unreal plugin and exports show the same cut tree.
- **A dead stem end bears no leaves.** A stem that has stopped growing used to keep a full tuft at its end, so shrubs and trees with leaves in tufts showed stray leaves at the foot. The end is now bare wood, as on a dead branch. Cut a plant with many stems and no cut stem keeps a tuft; only the leading one used to lose it. A quiver tree carries about 10 % fewer leaves, a dragon blood tree about 8 %, and palms with one living stem are unchanged.
- **Limbs in one piece (#318).** A limb used to be drawn as a row of stepped sleeves where its shoots bend, most visibly on the Scots pine. Each limb is now one smooth piece on 11 of the 12 presets; the date palm had no such steps. Close views no longer drop limbs.
- **Even spacing on conifer twigs (#297).** Shootlets are spread by twig length and reach the tip.
- **Round needles keep their thickness (#327, issue #320).** A round needle built from two columns (`sectionRoundness` of 0.5 or more, `crossSegments` of 2) used to fold flat onto itself, with a hard jump of shade along it. It is now an open half shaft with two sides and a keel. The Scots pine uses it.

New parameters that a preset does not use change nothing there. [docs/parameters.md](docs/parameters.md) lists all of them.

### Studio and Forest materials and light

- **Bark (#230, #233, #242, #282, #311, #323).** Furrows, plates, fibres and torn edges come from a stress model of the bark. One relief shapes the trunk's outline and its shading, and it lasts until the picture no longer resolves it. The Oregon white oak's furrows are 53 mm deep on a mature trunk, at every distance. Moss, runoff and soil splash follow the tree's shape.
- **Peeling bark (#280, #282).** `/material/exfoliation` and six colour parameters show several ages of peeling bark and narrow the sheets on smaller branches.
- **Leaves (#232, #242, #251, #260, #289, #308).** Every leaf has its own pose, outline and colour. Light through a leaf depends on its pigment and thickness. `leafFormVariation`, `leafChromaVariation` and `leafBackPubescence` are under `/material`.
- **Autumn against the light (#314).** A backlit autumn leaf glows in its autumn colour. It used to glow green.
- **Flower stalks and cups (#322).** `/material/stalk*`, `/material/cup*` and `/material/stalkShare` give a flower's stalk and cup their own colours. The Yoshino cherry's are dull red. In Studio and Forest, stalks now catch the sun on the side that faces it.
- **Petals and fruit (#279, #284).** Petals show veins, a warmer throat and a soft sheen. Fruit shows wax, russet and shadow.
- **Shade inside the crown (#235).** Each leaf's light comes from the real leaves around it. Studio has Daylight, Overcast, Backlight and Low sun.
- **Sky, sunbeams and bloom (#234, #286, #290).** Neutral daylight colour, soft contact shadows, sun shafts through the crown and a four-level glow.

### Studio and Forest speed and motion

- **Smooth growth (#256).** Studio grows the tree in a Web Worker. Growing the 80-year Oregon white oak went from 33.3 to 57.2 FPS on an RTX 3080. Frames over 50 ms fell from 242 to 21 across seven measured scenes.
- **Landscape (#285, #306).** The valley with 1,024 trees went from 22.6 to 44.0 FPS in the browser and uses about 100 MiB less graphics memory. A gust travels across trees, shadows and water.
- **Distant conifers (#224, #314).** Norway spruce and Scots pine keep their needles' area with distance and have a new middle level of detail. A view of eight conifers went from 12.4 to 6.85 ms. Their shoots no longer thin out where one shape fades to the next.
- **Distant crowns keep their cover.** A tree seen from afar hides as much sky as it does close up. At 80 to 320 px the Oregon white oak used to lose 15 to 22% of its cover and the Norway spruce gained 11 to 45%. Simpler leaves are now as large as the leaf they stand for, also in the npm package, exports and the Unreal plugin. Far leaves in Studio and Landscape are also no longer darker than near ones.
- **Push a branch (#243, #321).** In Studio, a branch follows the hand at once with its shoots and leaves, bends by its length, thickness and wood, and springs back. Fine twigs bend from their base.
- **Felling (#227).** A tree in Landscape can be cut and falls onto the slope against its neighbours.
- **LOD inspection (#287).** Press **L** to hold the detail levels while the camera moves on, and colour them by level or wind.

### Studio, library and gift apps

- **Every library tree opens and turns in the browser.** A shoot of thousands of needles had nothing to draw between its finest mesh and a card, so four species took the graphics processor away and about thirty turned at a few frames a second. Shoots, compound leaves and flowers now have steps in between, each hiding as much sky as the finest and wearing its colour. A crown is drawn as before at rest and turns in the Studio at rates listed in the pull request. When a machine still cannot draw a tree, the page says so in plain words, and **Retry build** or another tree starts afresh.
- **Studio on a phone (#317).** The tree has the screen. One bar at the bottom holds the age and opens one sheet at a time, and the tree moves into the space that is left. **Hide** clears it all. On a phone of 390×844 the resting controls cover 16% of the screen, down from 62%.
- **Export and collision shapes (#222).** Studio exports a `.glb` and shows the fitted collision capsules.
- **Exported flowers have stalks.** A `.glb` of a tree in bloom holds each flower's stalk, forks included, its cup and the axis of its cluster, in the colours of `/material/stalk*` and `/material/cup*`. Every flower used to float. A skinned file keeps a whole cluster on one joint. Files of flowering trees grow: a Yoshino cherry with 131,000 flowers went from 26.0 to 36.4 MB. Trees without flowers export as before. In Rust, `telperion_export::Scene` has a new field, `bloom`: pass `&family.applied().bloom`.
- **Exported Laurelin and Telperion keep their leaf colours.** A `.glb` of either had dark brown leaves. They are now green and dark green, as in Studio. The silver under Telperion's leaves, the bright edge of Laurelin's and the glow of the flowers are still missing. In Rust, pass `&family.applied().material` as `Scene::material`.
- **Obstacles and pruning (#223).** Place obstacles, schedule cuts and replay how the tree grows around them.
- **Links (#236).** Every Studio view has its own address, with Back, Forward and Share.
- **Growth controls (#274).** Step one year either way, or grow on and pause. The camera stays on its branch.
- **Your own tree in the library (#325).** A changed tree shows **Add to library**. The form asks for two names and has a default licence, and the new tree gets a link to copy. The library also opens trees stored by earlier releases, with today's shading and leaf curl. A tree that used the retired trunk lobes or twist is refused, with the parameter to use instead.
- **Library and Tree Space (#252, #305, #329).** The library updates while it is open and shows pictures of the drawn tree, with broad leaves as broad leaves, old bark and autumn colour. The Tree-Space map blends the three nearest trees.
- **MCP (#257, #267).** `search_parameters` finds parameters by a few words, and `get_parameters` filters and lists groups.
- **An independent check of a tree (MCP).** `check_tree` has a model that did not make the tree, real or imaginary, look at three specimens. It names each fault with the parameter moves worth trying, or the gap in the engine, and gives no verdict. `try_parameters` grows a parameter at its ends and between. `file_engine_gap` turns a proven gap in the engine into a GitHub issue once you agree. It replaces `draft_engine_gap_issue` and the `report-engine-gap` prompt.
- **Species lists (#269, #271).** Lists show the 11 species without the Ordinary baseline. Studio says "parameters" throughout.
- **Gift trees (#300 to #304).** A private link lets someone design a tree in words, carve a face into its trunk and plant it in the valley.
- **Deployment (#272).** CI deploys the site with its library database and the MCP relay from the same commit.

## 0.5.0

13 Dec 2026 · Against 0.4.0.

### npm package

- **Wind and contact solver, and `telperion/three` (#212).** The solver moved from the reference renderer into `telperion-core`. Adding `motion: true` to a build's outputs (for example `engine.build(family, { surface: true, foliage: true, motion: true })`) adds `limbIds` beside the requested wood, leaves and florets, and returns `output.motion`, a `TreeMotion` with wind, contacts, poses and `deformPoint`. The new optional export `telperion/three` turns a `TreeOutput` into a Three.js group and bends its stock materials and shadows by those poses (WebGL only). `three >=0.187.0` is an optional peer dependency. Against #212's base, a build without `motion` matched byte for byte. `telperion.wasm` grew 5.7% from linking the solver.

### Growth and geometry

- **Visible surface roots, flare ridges and buttresses (#204).** Seven `/traits/roots/*` rows grow collar-driven surface roots with forks and sculpt the lower trunk into root-aligned buttress ribs. This runs in the one wood pipeline on the CPU and both GPU wood paths. Seven presets now show roots; the Date palm stays dormant. Against #204's base, a family with zero root rows matched byte for byte.
- **Crown maturation and self-pruning (#219).** `/traits/form/apicalRelax` (0 to 1, default 0) eases apical control toward lateral parity as a tree nears `heightScale`, broadening the mature crown and sparing the young leader. `crownClearFrac` now clears the lower bole to its share of any height, no longer stopping at 4.2 m. No shipped preset sets `apicalRelax`. The birch and beech change only in years when their clear height passes 4.2 m; the other six presets kept their bytes in #219's preset digests at the ages it measured (up to 80 years).
- **Notched petal tips (#217).** A positive `/bloom/petalNotch` forms two rounded shoulders around a central cleft, up to half the petal length. Zero keeps the original point, and shipped preset geometry is unchanged.
- **The Two Trees of Valinor regrown (#207).** Telperion grows rising silver limbs with dark leaves and open white flowers. Laurelin grows golden arches with long pendant flower horns and gold-rimmed spring leaves. The two no longer share one beech architecture. Three new rows, each neutral at zero, drive it: `/traits/form/limbLift` recovers branch pitch in shade, and `/supernatural/light/lustre` and `/supernatural/light/throat` add reflected and concentrated flower light.

### Materials

- **Height-graded bark and wider shoot radius (#220).** `/material/shootRadius` now reaches 2.0 m instead of 0.1 m. `/material/upperBarkHeight` and `/material/upperBarkSpan` blend the mature lower-bole bark into upper bark over a span of height, in both wood shaders. Both rows are dormant at 0, and no shipped preset sets them.

### Reference renderer, apps and workspace

- **Tree Studio reorganised (#205).** The drawer tabs are now Trees, Blend, Sculpt, All Traits, AI Fit and Scene, with an orientation strip and sectioned panels. A desktop tab-bar overflow and a hidden Fit panel showing through on Explore are fixed.
- **Colour pickers (#206).** Every RGB triple in Studio is one colour picker with linear-to-sRGB conversion, signed offsets, optional overrides, HDR scene lights and a single reset.
- **Push branches (#209, #218).** Drag across a bough to brush it aside and watch it spring back; Orbit restores camera drag. Push now also works on a Blend tree. Edit in Sculpt from Blend cites each blended wood row as its source instead of prompting for one.
- **Two Trees live view (#210).** A Two Trees action in the Studio header draws both trees on one canvas with a light-cycle strip (play, scrub, speed, phase jumps), Frame both and a picker for any two shipped presets. Back to Studio restores the earlier tree, view and camera.
- **Hosted Remote MCP (#208, #211).** Start live session in AI Fit gives a code and an MCP URL. Any MCP client can then inspect, fit, view, capture and publish the live Studio tree through 16 Studio tools, relayed by a Cloudflare Worker with one Durable Object per session. Captures are no longer blank, Studio shows AI connected after the first successful call, and publish reports an incomplete draft as such.
- **Engine-gap reports (#213, #216).** The `report-engine-gap` skill and MCP prompt guide an assistant to prove that a species or form is unreachable. The `draft_engine_gap_issue` tool is the MCP server's 17th tool. It drafts the issue as Markdown, a one-click GitHub link and a `gh issue create` command that files without a missing label.

## 0.4.0

13 Dec 2026 · Against 0.3.0.

### Growth and geometry

- **Old trees hold their crowns (#193).** Permanent creep now reaches a bounded equilibrium, and lateral reaction wood keeps its posture independently of `whorlStrength`. Shared-path renewal and lateral elongation balance the crown, so a 250-year Norway spruce no longer weeps or grows a bare spire. With seed 42, its bare spire fell from 10.46 m to 0.17 m. The 250-year Date palm stands upright. GPU curve walks now match the CPU's rounding of ring side counts.
- **Side-lit stems lean toward open sky (#201).** The light field's nine-ray sky cast also reports which side of the sky is open. Apices turn toward it by the share of their light seeking that `phototropism` adds. A beech in an alcove of solids leans out from its first years. Against #201's base, trees under an open sky keep their bytes, and all eight presets' artifact digests match.
- **Coarse-detail foliage on short forked shoots (#200).** Families with short twig reach (`twigReachM` below 0.36 m) now keep their sub-forks at coarse detail. With `twigReachM` 0.05 m and `twigForkProb` 0.94, the 14 mm floor kept 1.7% to 5.5% of the full-detail sprays at ages 8, 25 and 50; it now keeps 100%. Every needle still sits on real wood. Against #200's base, all 48 measured node and foliage hashes of the eight presets match.

### Native core and crates

- **Environment and damage response (#195).** `GrowthSession::set_occluders` takes convex solids that cast sky shade on all nine rays. `GrowthSession::cut` removes the wood inside a convex region and leaves a wound. In later years, the family's traits decide whether it sprouts, a lateral takes the lead, or the tree dies. Against #195's base, an uncut tree with no occluders grows byte for byte as before. This is native only; there is no Wasm or web surface.
- **Collision capsules and glTF/GLB export (#189).** `telperion_core::colliders::fit` fits capsules along the trunk and scaffold runs. The new native `telperion-export` crate and CLI write a glTF 2.0 binary with the wood, instanced leaves and flowers, an optional skin on the scaffold limbs and the capsules as node extras. Every shipped preset's export passes Khronos `gltf-validator` with 0 errors and 0 warnings. The exporter is not part of `telperion.wasm`.
- **Species tuning harness (#194).** `tune` (`crates/telperion-tune`) is a JSON command line for moving a species by hand. It checks a row change before growth, grows and measures every seed, draws a contact sheet and records each step in a session. It calls no model. See `docs/tuning-harness.md`.

### npm package

- **Two Trees' light rows (#186).** Families gain 13 `/supernatural/light` rows covering emission colour and strength, reach, haze, a cycle period, phase, depth and shape, and falling dew. Telperion and Laurelin carry tuned values. Natural presets carry zeros. A family on the wire without `light` reads as no light.

### Reference renderer, apps and workspace

- **The Two Trees' light (#186).** Telperion's and Laurelin's flowers light their bark, leaves, air and ground. The silver and gold trade places over a 28-second cycle, and dew falls in still air. `set_time` seeks without rebuilding. The native `headless --beside` flag draws both trees in one frame at `--time`.
- **Interactive limb contact (#191).** `Renderer.setContacts` takes spheres with a push. The wind solver bends each limb they reach by that limb's compliance, frequency and damping, then lets it spring back in wind or calm. Forests take world-space spheres per resident tree. With no contacts, every limb pose is bit-identical.
- **`@telperion/three` (#190).** A private workspace package in `packages/three/` turns `TreeOutput` into a Three.js group: one bark mesh per wood chunk, plus instanced leaves and flowers coloured by the family's rows.
- **Studio Tree-Space Explorer (#196).** The Explore tab blends two shipped trees on a slider or three on a triangle and lists each trait that moves. Take into Dials carries the blend into Studio for editing and sharing.
- **Public Tree Preset Library (#198).** Studio can publish a specimen and open community specimens beside the eight built-in presets. A single Cloudflare Pages Functions POST stores it in D1 and R2 and returns a public link straight away. Uploads are rate-limited and size-checked.
- **Studio Fit (#199).** Fit accepts notes, URLs and photos. Its branching timeline shares history with manual edits. Locally, it pairs a signed-in coding agent through `tune` over a loopback bridge. On the public site, it signs in to OpenRouter with PKCE. API keys are optional and stay in session storage.
- **Site deploys from CI (#202).** A successful `Tests` run on a push to `master` triggers a Cloudflare Pages deployment of the tested commit's demo site. It stays static-only until the Library's D1 database is configured.
- **Retired the species onboarding pipeline (#197).** The `telperion-jev` crate, the `catalogue/` records and their CI suite are gone. The eight presets build and test without them. Studio still opens saved looks. The `catalogue:check`, `catalogue:pages` and `species:*` scripts are removed, and `npm test` now runs Vitest directly.

## 0.3.0

13 Dec 2026 · Against 0.2.1.

### Breaking change to the npm API

- **`telperion` now ships only the engine-agnostic CPU generator, presets and spatial field.** Extracting `telperion-render` cut the npm package size by 65%. The package no longer exports `createRenderer`, renderer types or `./telperion-render.wasm`. Use your engine to draw the generated meshes and foliage, or build the reference renderer from this repository.

### Workspace

- The WebGPU bindings and shared viewer tools moved to the private `@telperion/render` workspace in `packages/render/`. Four apps now consume the workspace packages independently in `apps/studio/`, `apps/landscape/`, `apps/grove/` and `apps/field-probe/`.

### Growth and geometry

- Rust `GrowthSession` instances can exchange crown summaries each year. The grower's `LightField` uses Beer–Lambert attenuation to account for neighbouring trees competing for canopy light.
- Seeded changes in stem curvature and gradual bud recruitment give individual trees distinct silhouettes as they grow. Branch attachments follow bends, and irregular wood cross-sections give limbs a more organic, less rubbery shape.
- **Every needle and leaf spray grows from real wood (#188).** Sprays attach directly to woody shoots, removing floating conifer needle combs, sub-twig parenting drift and phantom zero-wood spans. At age eight no spray base is left outside the wood in any of the 7 carried presets; the largest exposed gap was 272.42 mm before (Telperion and Laurelin). On the eight-year Norway spruce it fell from 46.39 mm to 0 mm at full detail and from 618.56 mm to 0 mm at the 14 mm detail floor.

### Reference WebGPU renderer and demos

- **Valley Landscape** streams up to 1,024 distinct trees across sculpted terrain in ecological groves. A shared GPU curve arena holds the wood. Foliage detail varies continuously with the view as clusters refine and leaf geometry blends between levels. Foreground twigs stay visible through live growth at every age.
- **Photorealistic materials.** Procedural 3D bark combines bevelled Voronoi plates, parallax occlusion mapping (POM) and horizon self-shadowing. Filtered fibres preserve grain at walking distance, and four-point quadrature smooths coarse mip levels. Dual-lobe transmission lights translucent leaves from behind.
- Browser WebGPU now uses sRGB canvas views. The [matched grove comparison](.flow/evidence/photoreal-bark-and-materials/SUMMARY.md#live-canvas-comparison) measured **MAE 0.00/255** against the native render.
- **Tree Studio** removes the age cap, previews real generated trees on preset cards and lets you save and share trees. `npm run site:build` builds the static demos for Cloudflare Pages.
- **Friendly WebGPU recovery card (#187).** Studio, Landscape and Grove replace raw `wgpu` backend errors with a recovery card: an in-app browser warning, guidance to use the latest desktop Chrome or Edge, or Safari 26+, a hardware acceleration checklist, a Copy page link button and collapsible technical details.
- **Social previews and favicon (#185).** `telperion.killenberger.com` pages carry 1200×630 OpenGraph and Twitter cards made from real Telperion renders, and a botanical SVG favicon.

## 0.2.1

Against 0.2.0 (tagged 6 Dec 2026).

### Fixed

- **Removed the artificial `32,000` foliage instance cap (`fn-389`).** Mature and ancient trees (European beech, Silver birch, Norway spruce, Telperion, Laurelin, and old oaks) now emit their true botanical spray counts bounded only by caller `/canopy/maxInstances` or real memory (`try_reserve_exact`), eliminating oversized sprays on previously clamped crowns.
- **Restored S1 supernatural scale invariance (`fn-389`).** Scaling a tree through `/supernatural/scale` (`0.1×` to `100×`) now keeps the leaf count constant and scales spray area by exact `s²` across both foliage placement and direct field planning.

### Added

- **Stratified whole-tree foliage prefix ordering (`fn-389`).** Leaf crowns (with lockstep motion owners) are emitted in deterministic 3D Morton + coprime golden-ratio order so any prefix `0..k` covers the whole crown evenly.
- **Area-preserving foliage prefix LOD (`telperion-render`, `fn-389`).** `Renderer::set_foliage_prefix`, automatic lossless distance prefix slicing, aligned frustum culling, and clamped shadow caster stride skip tail selection threads and reads at distance without changing close-up output.
- **Static coarse wood prefix (`telperion-core`, `fn-389`).** `Curve::coarse_prefix(min_radius, error_m)` extracts watertight closed static tube meshes (`CoarseWood`) for runs above a radius cutoff, ready for multi-tree forest tiers.

## 0.2.0

Against 0.1.4 (tagged 25 Sep 2026).

### What changed in the trees

- **Closed-loop physiological grower (`/traits`).** 0.1.4 drew a crown inside an authored envelope by space colonization. 0.2.0 grows every tree year by year from its seed on the CPU through one closed-loop physiological grower (`pipeline/grow`): buds carry a continuous physiological age (`pa`), an occupancy-voxel light field and carbon/respiration balance decide shoot extension and shedding, and pipe-model sapwood plus heartwood lay down girth (`fn-384`, `fn-385`). The legacy `telperion-space` crate and `/space` rows are removed.
- **Living wood biomechanics.** Branching junctions carry organic buttress/collar transitions, conifer shoots emit needle-bearing lateral shootlets, and cantilevered limbs sag and creep gradually across years under green-wood modulus of elasticity (`moeGpa`) and seasonal leaf load (`fn-388`).
- **Incremental annual growth & smooth unfolding.** `mesh::GrowthSession` and `WebRenderer.beginGrowth(family)` step year by year through the single pipeline with both four-season phenology (`draw(age)`) and smooth multi-year time-lapse unfolding (`drawUnfolding(age)`) that elongates new shoots without blinking leaves (`fn-387`, `fn-388`).
- **Physical wind & portable `MotionRig`.** Every build emits a compact, renderer-agnostic `MotionRig` / `MotionHierarchy` (structural limbs, parent chain, cantilever stiffness, leaf/organ bindings) derived from the grown tree (`fn-388`). `telperion-render` drives it with a consumer-owned hierarchical spring-damper wind solver (`windStrength`, `windDirection`, `windGust` on `SceneRow`) using rigid cantilever pivot rotation and petiole-hinged leaf flutter — compacted to 384 structural limbs so even Laurelin steps in ~0.07 ms/frame CPU.
- **2,048-square shadows and warmer daylight shading.** Upgraded the sun depth map to 2,048×2,048 with 5×5 PCF filtering, warm-sun / sky-fill leaf shading, backlit subsurface translucency, and frustum-cached compute leaf selection (`fn-383`, `fn-386`).
- **One grower, on the CPU.** The GPU grower and device expansion are deleted; every entry grows on the CPU natively and in Wasm, and the GPU only draws (`fn-353`).
- **Ring sides by width.** The CPU wood mesh cuts each run with the fewest sides that stay within 0.2 mm of the circle, capped at `radialSegments` (`fn-362`).
- **European beech preset** beside the seven presets shipped in 0.1.4 (eight total: Ordinary, Oregon white oak, Norway spruce, European beech, Silver birch, Date palm, Telperion, Laurelin).
- **Flowers** on flowering presets (Telperion and Laurelin) delivered as `tree.organ` beside `tree.foliage`.
- **Fast Wasm generation & slim downloads.** Removing `telperion-space` and migrating to the closed-loop grower cut `telperion.wasm` by >30%, `presets.js` by 55%, brought the field growth-path download down to ~263 KB Brotli, and grows mature presets in Wasm in ~24–220 ms (oak ~97 ms, birch ~87 ms, palm ~24 ms, spruce ~221 ms in `growField` + `voxelize`).

### Added

- **Native entries**: `telperion_core::mesh::{build, drawn, GrowthSession}` and `telperion_core::pipeline::build` (`docs/native-entry.md`).
- **Portable wind physics metadata**: `MotionRig` / `MotionHierarchy` on `TreeMesh` / `Outputs` (`fn-388`).
- **Renderer wind & unfolding controls**: `windStrength`, `windDirection`, and `windGust` on `SceneRow`, plus `Growth.drawUnfolding(age)` (`fn-388`).
- **`telperion/presets`**: the eight shipped presets as plain data with no Wasm (`fn-317`).
- **`telperion/field` & `telperion/field/voxelize`**: slim CPU growth-and-field package for grid/voxel consumers.
- **`decodeNormals`** for chunked oct-encoded wood normals (`fn-291`).

### Removed

- The legacy `telperion-space` crate, `pipeline/space`, `/space` preset rows, and `SPACE_SETTINGS`.
- The GPU grower and device expansion (`setTreeGpu`, `admission`, `preparePrograms`, `programs`, `prepareField`, `FieldError`).
- 0.1.4's growth path (`TreeEngine.buildSpecimen`, `importSpecimen`, `Specimen*`, `buildSpecimen`, `seekSpecimen`).
- The field's cube query (`tree.field.query`), `bounds`, and `snapshot()`.
- Flat wood mesh arrays (`surface.positions`, `normals`, `indices`) in favour of 65,536-vertex chunks (`surface.chunks`).
- Preset ids at generation/render entries (every entry takes a `Family` parameter object).
- Retired rows: `/fidelity`, `/growth`, `/skeleton/habit/stems` (and `stem*` siblings), and `/canopy/shortShoot*`.
- `Submitted.woodVertices` and `Submitted.woodTriangles` (the WebGPU renderer sweeps wood directly from the curve).

### Breaking changes, and what a caller does

- **Start from a 0.2.0 preset.** Families saved for 0.1.4 carry retired `/growth` or `shortShoot*` rows and are refused by name; clone a 0.2.0 preset from `presetById(id)` (or `telperion/presets`) and edit its fields.
- **Pass parameters, not an id**, to `TreeEngine.build`, `growField`, `setTree`, and `beginGrowth`: [docs/migration-0.2-parameters.md](docs/migration-0.2-parameters.md).
- **Read the wood in chunks**: [docs/migration-0.2-wood-chunks.md](docs/migration-0.2-wood-chunks.md).
- **Ask for the field by its side**: `{ field: true }` is `{ field: { n } }`, and the cube query has no replacement (see README).
- **Flowers** arrive as `tree.organ` beside `tree.foliage`: [docs/migration-0.2-flowers.md](docs/migration-0.2-flowers.md).
- **Drop `/fidelity`**: [docs/migration-0.2-fidelity.md](docs/migration-0.2-fidelity.md).
- **Grow through `beginGrowth`** where 0.1.4 called `buildSpecimen`, drawing seasonal playback with `draw(age)` or multi-year time-lapse with `drawUnfolding(age)`.
- **Expect different trees at the same seed.** Seeds identify a specimen within one generator revision; 0.2.0 specimens differ from 0.1.4.

### Known limits

- **Browser memory ceiling.** Single-tree Wasm generation shares 32-bit linear memory; very high-age or extreme custom parameter tables are refused cleanly by name before trapping.
- **Camera jump close.** When the camera jumps from far to close in one frame, the first frame renders with the previous selection level and the next frame is whole (`fn-258`).
- **Future scope.** Multi-tree forest rigs, whole-tree distant LOD prefixes, environment/damage response (`fn-16`), external engine plugins (`fn-17`), and additional real species (`fn-56`) remain post-0.2.0 work.
