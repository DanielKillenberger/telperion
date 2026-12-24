# Changelog

## Unreleased

What 1.0 brings against 0.5.0. [Moving from 0.5.0 to 1.0](docs/migration-1.0.md) has every change your code may need, with code before and after.

### You may have to change something

- **A seed grows a different tree.** The growth laws and most presets changed; stay on 0.5.0 where one particular tree must not change (#240, #241, #249, #299, #307, #316, #318).
- **A saved family must be converted.** 78 parameters are gone and the engine refuses a family that still has one, by name; the guide has a function that converts it (#259, #261, #264).
- **Flowers open on a date.** Leaves and flowers share one calendar, so an unconverted family may show no flowers (#307).
- **The leaf mesh is the uncut blade and a mask cuts it.** `telperion/three` does this for you; your own material must apply `foliage.mask` (#232, #324).
- **`PRESETS` starts with another tree.** Ordinary is no longer in it; `ORDINARY` and `presetById("ordinary")` still work (#271).
- **Fruit needs `{ tsl }` under `WebGPURenderer`.** Without it a Yoshino cherry throws when it is drawn, and the error shows the call to write (#276, #367).
- **A push bends a bough less.** The same `push` moves a bough's tip a little under half as far, because boughs now resist by their thickness (#321).
- **Two MCP tools are renamed or replaced.** `get_dials` is now `get_parameters` (#257), and `file_engine_gap` takes the place of `draft_engine_gap_issue` (#346).

### Slower, larger or not done yet

- **Growing takes about twice as long.** On an M3 Max with other work running, both versions in turns, `engine.build` with wood and leaves took 2.0 to 2.8 times as long for five of the seven trees that 0.5.0 had: the oak 106 ms instead of 52, the spruce 501 instead of 181.
- **Trees have more triangles.** The same five trees have 1.7 to 2.7 times the wood triangles.
- **The download is larger.** `telperion.wasm` went from 1.05 to 1.51 MB (390 to 602 KB compressed), and `telperion/three` from 13 KB to about 160 KB, plus 42 KB for trees with flowers or marked bark.
- **`telperion/three` costs more a frame.** On an RTX 3080 at 1200×1200, light in the crown took up to 3 ms more, bark and leaf patterns up to 4 ms under WebGL and 10 ms under WebGPU, a cherry's stalks 2 ms (#338, #343, #348).
- **Two versions of three.js.** `telperion/three` accepts 0.187 and 0.188, the versions it is tested on. 0.5.0 let every later one in (#364).
- **No detail levels in three.js yet.** `telperion/three` draws every tree in full at every distance, so it suits a few trees, not a forest.
- **No wind under `WebGPURenderer`.** The tree stands still there, as in 0.5.0.
- **Two Studio times stay behind 0.5.0.** On the desktop, switching to the Norway spruce takes 1.05 s instead of 0.61, and a fresh Yoshino cherry 1.39 s instead of 1.19 (#353).
- **Some library trees turn slowly.** 19 took more than 50 ms a picture on an M3 Max when it was last measured, the slowest 100 (#339).
- **Telperion and Laurelin do not glow in three.js.** They do in Studio.
- **Their exports miss some light.** A `.glb` lacks the silver under Telperion's leaves, the bright edge of Laurelin's and the glow of the flowers (#362).
- **Unreal is a beta for Linux only.** There is no Windows or macOS build.

### Studio

- **Smooth growth.** The tree grows in a worker, so the page keeps drawing (#256).
- **Fast opening.** Growth starts at once and shaders compile only when a tree needs them (#353).
- **Heavy trees open and turn.** Shoots and flowers have detail levels between the finest mesh and a card, and a lost graphics device is explained in plain words (#339).
- **Studio on a phone.** The tree has the screen, one bar holds the controls and **Hide** clears them (#317).
- **Growth controls.** Step a year either way, or grow on and pause, with the camera staying on its branch (#274).
- **Links.** Every view has its own address with Back, Forward and Share (#236), also when an AI client chooses the tree (#359).
- **Obstacles and pruning.** Place obstacles, schedule cuts and watch the tree grow around them (#223).
- **Push a branch.** A branch follows the hand with its shoots and leaves, and springs back (#243, #321).
- **Gusts.** Send a gust that travels across trees, shadows and water (#285).
- **Light.** Daylight, Overcast, Backlight and Low sun, with neutral colour, soft shadows, sunbeams and glow (#234, #235, #286, #290).
- **Bark.** Ridges, furrows, plates and moss are one relief that shapes both outline and shading and lasts with distance (#230, #233, #242, #282, #311, #323).
- **Leaves and flowers up close.** Leaves have veins, their own pose and colour, and light through the blade; petals and fruit have their own finish (#232, #251, #260, #279, #284, #308, #342).
- **Clean leaf tips.** A narrow leaf ends in its own point instead of a cut strap (#332).
- **Autumn against the light.** A backlit leaf glows in its autumn colour, not green (#314).
- **Valley Landscape.** The valley of 1,024 trees went from 22.6 to 44.0 pictures a second on an RTX 3080 (#306), distant conifers keep their needles (#224, #314), and a cut tree falls onto its neighbours (#227).
- **Inspect LOD.** Press **L** to hold the detail levels while the camera moves on (#287).
- **Plain words.** Studio says "parameters" throughout, and lists show species only (#269, #271).
- **Gift trees.** A private link lets someone design a tree in words, carve a face into it and plant it in the valley (#300 to #304).

### three.js

- **The Studio's light.** Light shines through leaves and petals, the inside of a crown is darker, and wood takes its colour from its age (#338).
- **Bark and leaves up close.** Bark has ridges, furrows and moss, leaves have veins, mottle and wax, drawn in about two seconds after the tree appears (#343).
- **Peeling bark, pores and flower stalks.** Their shaders load only for a tree that has them (#348).
- **Leaves with their real outline.** Lobes and teeth are cut in the picture and in the shadow (#324).
- **Fruit and opening flowers.** Petals, fruit, ripeness and stalks follow the season (#276, #307).
- **Both renderers.** All of this works with `WebGLRenderer` and, given `{ tsl }`, `WebGPURenderer` (#338, #343, #348).
- **Options.** `crownLight`, `maps` and `merged` turn the light off, set or drop the patterns, and prepare a tree for merging into one mesh (#338, #343).
- **A flower cluster moves as one.** Its flowers no longer pull off their axis in the wind (#358).
- **`WebGPURenderer` without WebGPU.** It draws the trees in a browser that has only WebGL 2 too (#364).

### npm core

- **New trees.** Yoshino cherry, Scots pine, weeping willow and Japanese maple (#227).
- **Better trees.** The Oregon white oak has a broad, lobed crown (#241) and the cherry flowers of their real size (#316).
- **Seeds differ more.** Seeds of one species differ in vigour, branching, lean and clear trunk (#249).
- **One law for branches and twigs.** Twigs extend, fork and steer as branches do, with bends and tapered tips (#225, #240, #299).
- **A year in the tree's life.** One clock opens flowers, grows leaves, sets fruit, and colours and sheds leaves (#307).
- **Shade decides.** A shoot in deep shade does not flower (#335), and a plant in a lean year drops its costliest shoots before it dies (#333).
- **Crowns.** New parameters for tall and flat-topped crowns, several stems and low shrubs (#238, #255, #258, #288, #296, #298).
- **Trunks.** New parameters for water-storing, fluted and twisted trunks, shoulders, burls and old knuckles (#250, #254, #261 to #265, #268).
- **Roots.** Aerial roots grow into props (#278), and main roots join the trunk without a seam (#311).
- **Leaf arrangement.** Opposite pairs, conifer sprays and scales, palmate and twice-divided leaves, and rosettes (#244, #245, #246, #273, #277).
- **Fan leaves.** `/canopy/leafletJoin` makes one pleated blade that splits part of the way (#340).
- **Leaf edges and flowers.** Teeth, rolled edges and felt (#232, #289), and tubular and two-lipped flowers (#281).
- **Flower stalks.** They have their own colours (#322) and can fork, and a cluster may hold more than 64 flowers (#358).
- **Bark parameters.** Peeling in several ages (#280, #282), and moss that follows the species with `/material/barkMoss` (#341).
- **Clean joints.** Forks, limbs and fine shoots meet without steps or gaps (#266, #270, #275, #283, #318).
- **Clean needles.** Shootlets are spread evenly to the tip (#297), and round needles no longer fold flat (#327).
- **A cut leaves nothing behind.** Twigs, leaves and flowers inside the cut region are gone too (#326).
- **TypeScript with `module: nodenext`.** The package's types compile there too, and `@types/three` is named as an optional peer (#367).
- **More data for your own renderer.** Sky share, bark age and position, leaf and flower coordinates, flower development, stalks and root stations (#232, #276, #331, #338, #343, #348).

[docs/parameters.md](docs/parameters.md) lists every parameter. A new one that a preset does not use changes nothing there.

### Unreal Engine 5.9 (beta, Linux)

New since 0.5.0. It comes as a zip that needs no Rust ([docs/unreal-plugin.md](docs/unreal-plugin.md), #328).

- **Trees that grow, bend and fall.** Any shipped preset or a blend of two grows at runtime; wind, pushes, axe strikes, pruning and felling move the same limbs (#228).
- **The Studio's materials.** Bark, leaves, moss and stalks use the same formulas and ship no image textures (#237, #242, #251, #311, #322, #323, #344).
- **Your own species.** Load a family exported from Studio, MCP or `tune`; input it cannot use is refused with the reason (#313).
- **Many trees.** 48 trees with wind, ray-traced shadows and Lumen drew at about 39 pictures a second at 1080p on an RTX 3080 (#309).
- **Seasons without a rebuild.** `SetSeason` changes the season at once (#309), and leaves fall one by one with their shadow (#315).
- **Growth on screen.** The next years are built on a worker, and leaves and shoots move through the year (#312, #315, #336).
- **Things push through.** Moving colliders push wood and leaves aside (#310).
- **Far trees keep their twigs and needles.** No leaf hangs in the air; a pine 5 m away takes about 11 ms a frame, an oak 6 (#355).
- **Cherries in bloom at a distance.** Far flowers are drawn with fewer triangles and the crown keeps its density (#336).

### Exports

- **Export from Studio.** Studio writes a `.glb` and shows the fitted collision capsules (#222).
- **Leaves with their real outline.** The outline is a texture on the leaf material, as in three.js (#324).
- **Whole limbs and clean cuts.** Exports show the same limbs in one piece and the same cut trees as Studio (#318, #326).
- **Flowers with their stalks.** A `.glb` of a tree in bloom holds each stalk, its cup and the axis of its cluster. The file grows with them: a Yoshino cherry went from 26.0 to 36.4 MB. In Rust, `telperion_export::Scene` has a new field, `bloom` (#361).
- **Telperion and Laurelin keep their leaf colours.** Their leaves were dark brown in a `.glb`; they are green and dark green, as in Studio. In Rust, pass `&family.applied().material` as `Scene::material` (#362).

### Library and MCP

- **The library.** It holds [COUNT] species, updates while it is open and shows pictures of the drawn tree (#252, #305).
- **True pictures.** Cards show broad leaves, old bark, autumn colour, roots and a flat foot (#329, #331).
- **Your own tree.** **Add to library** asks for two names and gives you a link; trees from earlier releases still open unless they used the retired trunk lobes or twist (#325).
- **Tree Space.** The map blends the three nearest trees (#252).
- **Find a parameter.** `search_parameters` takes a few words, and `get_parameters` filters and lists groups (#257).
- **An independent check.** `check_tree` has the tree judged by a model that did not make it; it compares each part with a photograph before it answers (#346, #363). `try_parameters` grows a parameter at its ends (#346).
- **Report a gap.** `file_engine_gap` files a GitHub issue once a gap in the engine is proven and you agree (#346).
- **One deployment.** The site, its library and the MCP relay go live from the same commit (#272).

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
