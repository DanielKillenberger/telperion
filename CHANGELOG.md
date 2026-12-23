# Changelog

## Unreleased

Not yet released. This section lists #255 to #268 and #320. Other merges since 0.5.0 are not listed here yet.

### Growth and geometry

- **Basal reiteration (#255).** `/traits/form/basitony` (0 to 1, default 0) releases buds at the root collar and grows them on as further trunks by degree, so a single seed grows a multi-stem clump such as river birch, hazel or a coppiced olive. At 0 the row is dormant, and no shipped preset sets it.
- **Determinate crown arrest (#258).** `/traits/form/crownArrest` (0 to 1, default 0) relaxes apical control near the tree's release height, stops the leader and spreads the summit into radiating codominant boughs. The crown ceiling flattens into the umbrella and tabular forms of baobab, umbrella acacia and stone pine. At 0 the row is dormant.
- **Amphora storage profile (#263).** Annual storage allocation under `storageParenchyma` and `storageFocus` builds a broad lower bole that narrows below the primary arms, and keeps the mechanical taper of every living fork.
- **Bough knuckles and dieback tufts (#265).** Old boughs lose terminal vigour locally, turn at blunt knuckles and release clusters of fine subterminal shoots through the same annual bud competition. With zero storage, all 12 shipped presets keep their bytes.
- **Round needles with two columns (#320).** A Scots pine needle folded flat onto itself: it had no thickness edge-on and its shade jumped along its length. It is now an open half shaft, two sides and a keel. The other 11 presets keep their bytes.

### Materials and surface

- **Bark relief, one shape near and far.** Furrowed bark is cut once: the drawn mesh carries it on trunks and limbs, and the traced ray only what the mesh leaves. The dotted lines, spikes and black slits close to an oak are gone, its furrows run on from the trunk into the roots, and they fade only as a pixel grows as wide as they are. Smooth and papery barks are unchanged. The Oregon white oak's `/material/depthStrength` goes from 0.5375 to 1, so its bark is 53 mm deep from furrow to ridge on a mature trunk, now at every distance. The Unreal plugin's finest wood follows the same rule, and its bark material (graph 5.7) reads the mesh's share from the fraction of `UV1.y`; the limb there is `floor(UV1.y + 0.5)`, as the docs have it. `telperion_mesh_wood_relief_shares` is new in the C API.
- **Per-leaf blade and pigment variation (#260).** `/material/leafFormVariation` and `/material/leafChromaVariation` (0 to 1) vary each leaf's blade proportions, sweep, fold and pigment response from the existing instance seed. They add no instance data or draw calls, and Studio, the WebGPU forest and the Unreal materials read them.
- **Cambial fluting and spiral grain (#261, #264).** `/surface/cambialFluting` and `/surface/spiralGrain` replace the retired periodic `/surface/lobes`, `lobeDepth` and `twistRate` rows. Ridges follow vascular strands that run between real root collars and scaffold exits. Studio refuses them by name with their replacement paths when it opens a library tree.
- **Branch shoulders and callus knots (#262).** Storage-weighted shoulders rise where branches leave the stem, and shed lateral sites heal as callus on the surviving wood.
- **Seamless branch junctions (#266).** Structural exits are welded to the parent by a fillet skirt. The skirt blends from the parent's bark material into the limb's own and carries the trunk's vascular phase into the bough, on the CPU, Hero and Forest paths.
- **Burls and compression wrinkles (#268).** Mature storage boles grow asymmetric callus clusters of different sizes, and partial folds weighted by load form under heavy limbs. The fine detail is shaded in the material and adds no polygons. At zero storage, all 12 shipped presets match byte for byte.

### Parameters

- **75 dead legacy rows retired (#259).** 67 `/skeleton/*` rows, 7 `/radii/*` rows and `/shellDepth` that no stage read are gone, and the catalogue went from 476 to 401 rows. `telperion.wasm` shrank by 15,585 bytes (1.27%). The five `/skeleton/bias/supernatural/*` writhe rows were found to be live and stay. Studio drops the retired keys when it opens a library tree that still carries them, and the Wasm binding refuses them.

### Reference renderer, apps and workspace

- **Every library tree opens and turns in the browser.** A shoot of thousands of needles had nothing to draw between its finest mesh and a card, so four species took the graphics processor away and about thirty turned at a few frames a second. Shoots, compound leaves and flowers now have steps in between, each hiding as much sky as the finest and wearing its colour. A crown is drawn as before at rest and turns in the Studio at rates listed in the pull request. When a machine still cannot draw a tree, the page says so in plain words, and **Retry build** or another tree starts afresh.
- **Studio growth in a Web Worker (#256).** Tree Studio grows the tree and prepares its buffers in a Web Worker and reuses GPU buffers on the render thread. On an RTX 3080, growing the 80-year Oregon white oak went from 33.3 to 57.2 FPS. Across seven measured scenarios, frames over 50 ms fell from 242 to 21.
- **MCP parameter search (#257).** The Studio MCP bridge adds `search_parameters`, which ranks live rows against a few words with group, changed-only and active-only filters. `get_parameters` filters case-insensitively on several words, and its first unfiltered page lists the groups.
- **Your own tree in the library.** A changed tree shows **Add to library** in the top bar and on the phone. The form asks for the tree's name, yours and a licence with a default, and keeps what was typed through every refusal. The new tree is shown in the library with a link to copy. Trees stored by earlier releases open again and keep their flowers and leaves (`library/hydrate.ts`).
- **Studio on a phone.** The tree now has the whole screen. A slim top row and one bottom bar rest over it, sheets open one at a time from the bar, and **Hide** clears them all. At 390×844 the resting controls cover 16% of the screen, down from 62%. `Stage.setFree` stands the tree in the part of the canvas the controls leave free and glides there. The desktop layout is unchanged.
- **Studio wording.** Studio calls the values on the panel parameters, never dials.
- **MCP relay deploys with the site.** `deploy-site.yml` now also deploys the `telperion-mcp` Worker (`workers/mcp/wrangler.mcp.toml`) on every green `Tests` run of a `master` push and on dispatch, with the same Cloudflare secrets as the Pages deploy.
- **Public library binds production D1.** `wrangler.toml` names the provisioned `telperion-library` D1 database, so `deploy-site.yml` deploys the site with `functions/` and its D1 and R2 bindings instead of the static site alone.
- **Ordinary leaves the species lists.** Studio's preset cards, Library, Tree Space and Two Trees, the MCP `list_presets` tool and the Library seed list the eleven real and legendary species. `ORDINARY` and `presetById("ordinary")` stay as the engine's neutral baseline, and older `?species=ordinary`, `/tree/ordinary` and `?tree=ordinary` links still open it. The Side Wall and Topped Trunk scenes now grow the European beech.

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
