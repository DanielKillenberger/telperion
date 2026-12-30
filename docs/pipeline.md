# The pipeline boundary

Every tree is built by `telperion_core::pipeline`. Its stages are private to it, so a second chain outside the pipeline does not compile (fn-158; `docs/principles.md`, How they are held). What the pipeline exposes is what may be called:

- **`pipeline::build(&Family, Request)`**, the one build, with its request and outputs. `pipeline::build_on_ground` accepts a local terrain height for spreading cane collars. `mesh::build` is the same build assembled into one mesh, and `mesh::drawn` is that mesh without the CPU wood surface, which is what the renderer uploads (fn-351). Both take the tree's box from the curve joined with the leaves' and flowers'.
- **`mesh::GrowthSession`**, the same growth held between years: `begin` a family for the greatest age it will reach, `grow_to` a year, `drawn` or `mesh_with_detail` at any age from the day the buds of its last year open until they open again, `tree` for the tree those are built from, `cut` and `set_occluders` on the way. The browser's grow-in and play-the-year, the C interface and the native film tools grow through it.
- **`pipeline::executor`**, the grown tree and its expansion as tools and tests reach them. Its callers are the renderer's examples and tests and the core's own examples and tests.

The first two are the native entry an engine links: `docs/native-entry.md` states its calls, what they return and what is promised.

The stages live in private modules of the pipeline (`crates/telperion-core/src/pipeline/{branching,foliage,surface,...}`). Their data stays public as types, through `pipeline::contract`, at the paths consumers already name (`telperion_core::foliage::Element`, `telperion_core::surface::SurfaceMesh`): the parameter groups a family is made of and the artifacts a build returns. A type is a contract; a function that builds one is a stage and stays inside. The rest of the crate reaches only the family's own checks (`validate_skeleton`, `build_element`, `canopy_rows`, `height`), re-exported to it by name.

## Typed stage inputs

`pipeline::build` reads the family once and hands each stage a narrow input:

| input | stage | rows |
|---|---|---|
| `GrowInput` | the skeleton | the physiology (`/traits`), the age, the seed, the season, the supernatural group, the flowering, the canopy |
| `PlanInput` | the element, the leaf plan, the leaf box | element, the grown tree's envelope, canopy, surface, seed, the twig placement, the leaf box |
| `SurfaceInput` | the rings and the wood | the envelope's height, surface |
| `LeafInput` | placement | envelope, canopy, seed, shell depth (checked, unread since fn-212 R2) |

`GrowInput` lends the family's groups to the one stage that reads them; the others are owned copies with no reference back to the family, so an expansion outlives it. Family-level values are derived there once: the resolved twig rows, the twig placement and the leaf box read from them, the height. A derivation that can fail is kept as its result and answered where its stage runs, so the error a request meets is the one it met before, in the same order. Values that live at a branch or a surface sample (internodes, curtains, sample positions) stay derived inside their stage, where their inputs exist (fn-152 `ASTRA-REVIEW.md`, finding 1).

## Stage 2: the closed-loop grower (fn-384)

The skeleton stage is `pipeline/grow` (private). It grows the family's `/traits` for `Family.age` whole years at the family's seed, one year at a time, then converts the grown wood into the pipeline's tree (`grow/convert.rs`). An age that is not a whole number of years, or is 0, is refused by name. Every stage past it reads the envelope of the grown tree (`grown_envelope`), and no family row stands in for it.

A year (`GrowthSession::step_year`, `grow/engine.rs`) runs the same passes for every species:

1. **Light.** The leaves deposit their area in a lattice of 0.5 m cells, and each living part reads the sky that reaches it (`grow/light.rs`), neighbours and walls included.
2. **Carbon in, shoots lost.** The light and the year's weather give the income. Upkeep is paid, buds age, and shoots in debt are shed (`grow/pass2.rs`). A lean year drops the shoots that cost most for what they earn (`grow/lean_year.rs`).
3. **Sinks.** Apices, laterals and sleeping buds are weighed for what is left (`grow/sinks.rs`).
4. **Growth.** One scale of growth is searched for that the carbon pays for, the new wood's thickness included: sapwood for the leaf above, and wood for the load (`grow/solver.rs`, `grow/mechanics.rs`). Where the income does not cover the standing tree, the deficit path takes its place (`grow/deficit.rs`).
5. **Bending.** The load the year added bends the wood and stays; the new ring lifts it (`grow/sag.rs`).

**Dead limbs.** `/traits/form/deadWoodYearsPerCm` keeps a limb the year gave up on the tree as dead wood (`grow/dead.rs`). A piece `d` cm thick stands that many years times `d` and falls with whatever bore it, so a limb wears back from its thin ends and a stub goes last. That the time goes with the thickness is our reasoning, not taken from a source. Dead limbs are a list of their own in the frame of the living limb that bears them. No pass above reads them, so the living tree is the same at every value; at zero the list is empty. They are laid on the tree last when it is drawn, as nodes marked `Node::dead`, and whatever reads the living tree passes them by (`Tree::living`). They bear no leaf, flower or twig. A saw meets them as it meets living wood: each keeps its yearly rings, so the stub shows its own face until its end has worn away. Their weight does not bend what bears them.

**The wall.** One rule in the grower is no cause. Past a set distance from the trunk, nearer high in the crown, a side branch all but stops, whatever its light, water and wood would let it do (`Wall`, `grow/pass2.rs`). It stands where `apicalControl` is over 0.55 and is whole from 0.72. Two shipped trees feel it: the Norway spruce nearly in full, and the silver birch in part, more or less by seed. The date palm's row is high enough, but it bears no side branch. It stays only as long as the spruce needs it: without it, and with its rows as they are, a spruce of 250 years is 43 to 48 m wide, and 13 to 17 m with it (four seeds, 27 Dec 2026). The widest of 5,436 spruces in the Austrian forest inventory is 16.4 m ([Buchacher and Ledermann 2020](https://www.mdpi.com/1999-4907/11/1/114)); trees grown in the open are wider, so whoever refits the spruce looks for a figure of those first.

A year is a state (fn-355): no pass reads the age asked for, so the tree at year y on the way to a later age is the tree asked for at y. `crates/telperion-core/tests/native_entry.rs` holds that for the oak at 20.

Fine shoots are carried as counts and laid out as twigs when the tree is drawn (`grow/twigs.rs`). Every random draw is a hash of the seed and the part's own key (`grow/rng.rs`), and powers and logarithms come from the pinned `libm`, so a native build and a Wasm build grow the same tree (`tests/parity.test.ts`). It all runs on the CPU: `Renderer::submit` uploads the built tree, and no tree is grown on the device.

## The executor interface

The interface hands tools and tests the grown tree, its prepared artifacts and the CPU steps that make them. It never hands them a stage to chain.

```text
executor::grow(&Family) -> Grown             the skeleton stage, and the inputs
executor::expand(Tree, &Family) -> Expansion  a solved tree the caller supplies, prepared
                                             as `grow` would prepare its own
executor::element(ElementParams) -> Element  the leaf element, built from its rows
Grown::expansion(self) -> Expansion          the shed leaf bases (fn-204) and the fronds'
                                             axes (fn-283) hung on stems and recruited branch tips,
                                             the element (validated), the twig placement,
                                             the shell depth checked, the leaf box
Expansion
  tree, element, reference                   the prepared artifacts
  wood_box(keep)                             the leaf box of some nodes
  stations                                   the leaf stations, with contact rings of their own
  curve                                      the wood as curves, which it is surfaced from (fn-208)
  wood                                       the wood the CPU sweeps
  mesh                                       the pipeline's own build of the whole tree
```

Each step is synchronous CPU work. `Expansion::mesh` is the pipeline's own build of the prepared tree, the one `mesh::build` returns.

`expand` takes a tree the caller already holds, for tests on hand-built trees, under the envelope that tree grew to. It builds no tree, and nothing outside the pipeline converts the engine's structure, so `expand` opens no second chain (fn-198). Expansion opens by hanging the shed leaf bases (fn-204) and each frond's axis (fn-283) on stems and recruited branch tips, as one tail, so a handed-in tree is clothed exactly as a grown one; a tree that already carries that tail is not clothed again.

`docs/growth-path.md` keeps the lessons of the separate growth path.

## The field (fn-257 R8)

The field is a consumer of the drawn stage's output, as the renderer is: it reads the drawn tree's records and writes them into a grid, and no stage, format or index of its own stands between the records and the grid. A field request names its grid (`FieldRequest`: `n` cells a side over the tree's box, and the limb order); the grid is `field::Frame`, the one definition the pipeline and the site's voxelizer (`src/field/voxelize.ts` `grid`) read: `n - 2` cells span the box's longest axis, centred in x and z, one empty cell below. A side outside 3 to 256 is refused by name before any work.

The field reads the drawn tree (`pipeline/field.rs`): each solved node's tapered sweep from its parent, and each leaf-bearing record of the leaf plan (`Plan::descriptors`, a frond's leaflets as oriented boxes) with its station count and limb system. Every record writes the cells it reaches by the cell rule (`field/splat.rs`); `Outputs::field` is the grid, one `Occupancy` a cell. A family the plan cannot describe is refused by name, never placed for its field. The field needs the drawn tree, so without the `geometry` feature it is refused. It is the site's field (`src/field/index.ts`, `docs/field-package.md`), built on the CPU by `TreeEngine.build(family, { field })` in `telperion.wasm`, with or without WebGPU; there is no `cut` and no coarse route.

## Branches and fine shoots

During annual growth, the carbon solver prices extensions and stores the
fine shoots as counts. `grow/shoot.rs` supplies extension, expected lateral
buds, the launch frame and steering to both the structural proposal and the
final realization. Righting, light, the shoot's own weight and its wander add
up to one steady pull, per metre of new wood. The heading follows the exact
course of a shoot under that pull all along its length (`shoot::course`): it
nears the pull's direction and never swings past it, however long the year's
shoot, and a short or weakly pulled shoot turns by pull times length. The
gravity response falls to half at 40% of the primary diameter and approaches
zero on thick wood. Positive values bend a shoot down.

The shoots of one branch differ in strength (`grow/strength.rs`). Most are
weak and a few strong, and a strong one is long and thick at once. Each draws
its strength from its own key; the light it grows into and its place on its
bearer move the odds. A shoot that leads is held to its
species' length and strays little; one that follows strays by half its mean. It
leads as far as it rises half way along, as its uprightness and its weight turn
it, or as far as its outer half stands out beyond the limbs of the crown,
whichever is more. So the spread makes no tree taller, and a sapling hardly
wider. A fork's length is a share of the mean
bearer's, or long shoots would bear long forks and
those longer ones again. No row sets this, and no shoot is shorter than one
that can hold its leaf.

Conversion inserts a parent station at the bud, independent of the launch
angle. Stations within 0.4 mm share one joint. A fine fork starts from
the exact indexed node of its parent. When the requested wood floor exceeds
a primary's base radius, the primary contributes a single straight support
with no internode walk, secondary forks or terminal blooms. The foliage
packer reads the ends of that same edge.

## Flowers (fn-216)

The conversion keeps flowering tips in `Tree::blooms`. Natural shoots use `/bloom/flowering`. When supernatural effects are enabled and any age override is present, the largest explicit share wins, including zero. The same lineage draw recruits the shoot at any seating share.

At `axillaryShare` zero, the cluster continues the tip. As it rises, the tip recedes and distal leaf stations develop their own clusters. The carried spray packer records the full set of eligible stations before prefix thinning. The leaf’s upper normal and blade direction set the angle of emergence. A solitary floret turns toward the upper face. Paired florets fan across the blade. The longer the petals relative to their stalks, the more crowded florets spread apart and the less they expand. Larger clusters turn toward the usual golden spiral. Composite sprays carry opposing axils across the local axis as `oppositeLeaves` rises. Each cluster rests around its own seat. With active axils a field waits for those stations, even without a leaf output.

Independently, `/bloom/oldWoodFlowering` recruits surviving dormant buds on aging wood into `Tree::wood_blooms`, where the swept bark gives each bud its seat. `/bloom/lateralFlowering` recruits the unspent side buds along young shoots into the same list (`pipeline/grow/wood_buds.rs`), as a cherry flowers on last summer's wood. A side bud opens over a window a tenth as wide as its share, so few of the open ones stand half open at any share. All of them use the same inflorescence in `pipeline/foliage/bloom.rs`.

A crown of fronds has no shoot tips and no leaf axils of its own, so its clusters stand in the axils of its fronds (`pipeline/foliage/frond_axils.rs`), in `Tree::wood_blooms` too. `/bloom/flowering` times `/bloom/axillaryShare` is the chance that a frond's axil bears one, and it bears at most one. The axil is ready once the frond is `/bloom/axilDelay` of a frond's life old and opens in the next flowering window. It stays where the frond stood while the crown grows on above it, so above a delay of 1 a cluster hangs below the living fronds. The number a crown bears follows from the fronds it makes in a year. With a window of a whole year (`lasts` and `stagger` 1) a crown carries clusters of every age at once, as a coconut does. A crown cut off its stem takes its clusters with it. `/bloom/peduncle` leaves the first part of any cluster's axis bare. The fruit bends that axis as a beam of its length and thickness, and it keeps the bend of the most it has carried.

Within a cluster `pedicelVariation` gives each stalk a length of its own. `spreadVariation` moves the stalks from one cone at `spread` to directions spread inside it (`bloom/umbel.rs`), and settles them apart until the petals of neighbours stand clear. `stalkBranching` lets a bud of little vigour grow from its nearest stronger neighbour's stalk instead of from the axis (`bloom/fork.rs`), so the stalks fork into smaller ones. The number of flowers stays the same, and a smaller stalk leans towards its bearer's flower, so that a head breaks up into groups. A bud forks only where its own stalk still heads outwards from the cluster. The keys come from the shoot's lineage. The stalks are `pedicelWidth` thick and end in a cup three times that. The renderer draws a stalk thinner than a pixel as it draws a thin twig, one pixel wide at the coverage it has. Every level of the element is cut from one smooth sheet per petal (`bloom/petal.rs`), and states how far its triangles stand from that sheet. The round of the stalk and its cup come in with the levels that are near enough to show them; a level farther off draws fewer, wider stamens. Lineage and floret index key opening time, size and fruit set. The annual phase is the fractional age plus `/bloom/displayPhase` and `/bloom/seasonAdvance`, wrapped at one. Winter starts at zero and summer peaks at 0.5. The session passes this phase through `Request::season` and the static pipeline samples it at a whole age. During autumn each leaf retains its full-canopy sky exposure and sag until abscission, so a neighbour falling cannot change its timing. Retained ovaries grow and ripen as petals fade. Their volume and lever arm bend the cluster and individual pedicels under load.

The flower element can join its petal bases in a shared tube (`corollaFusion`). The plan shapes the upper and lower lobes with `bilateralSymmetry` and `lowerLipScale`. Together, fusion and bilateral symmetry arch the dorsal lobes and bend the exposed filaments. Expansion uses the bilateral weight to orient the lower lip toward gravity. At zero the existing free petals keep their original posture.

The flowers are a second foliage (`Outputs::organ`, `TreeMesh::organ`), none where nothing flowers, so a tree that flowers nowhere keeps its bytes. They are one step of the drawn stage over the tree it converts (`pipeline/drawn.rs`), and `Renderer::submit` uploads them beside the leaves. The renderer draws them with the leaf shader under a copy of the frame's block carrying the petals' colours (`/material/bloomFront*`, `bloomBack*`), no veins, margin or mottle, and the florets' own box. The optional `development` attribute stores petal scale, skin scale, ripeness and stalk emergence as four normalized bytes per placement. Skin vertices have coordinate x = 2. They share the floret draw and use the ripe material and cuticle roughness. Solid skins cast sun shadows in the single-tree view and on promoted Forest trees. In the single-tree view flowers alone add no shadow draw. The CPU entry returns them as `organ` beside `foliage`, with `organReference` in the diagnostics (`docs/migration-0.2-flowers.md`).

## Detail levels of a shoot, a compound leaf and a flower

`foliage/steps.rs` completes the ladder of every element built of small parts (needles, scales, leaflets). Where a level draws more than four times the triangles of the one before, it puts steps between them: each part as one six-cornered blade, then half as many, each wider. A step with more than two thirds of the finest level's triangles is left out. Three rules hold every step to the finest level:

- It hides the same sky, seen from six sides. The width is fitted until it does.
- Its `deviation` is how far a part's outline leaves its own, or the width it gained on either side if that is more, counted double on a long needle. `select.wgsl` draws the coarsest level that stays under half a pixel.
- It keeps the finest level's mean colour. Each blade faces as its part does, its edges turned out as far as that plant's own needles, scales or leaflets are round (`turns` in `crates/telperion-materials/src/frame.rs`), and as many show their upper side alone, or their underside alone, as the finest parts do (`leaf_front`). `crates/telperion-render/tests/element_steps.rs` measures the plant alone, before black ground: within 6 % over three suns, and within 8 % under each. The coarsest step of a leaf of 24 leaflets is further off, 7.5 % and 9 %.

The coarser levels of a flower follow the same rule (`bloom/cover.rs`): its petals are sized to hide the finest petals' sky, and its stamens are fewer and wider, never left out. The finest level and the far card stay as grown. No species, parameter or tree size is named anywhere in it.

## Evergreen shoot tips and basal shedding

During expansion, `canopy.apicalTuft` reduces the terminal radius of free shoots up to 25 mm in radius where retained foliage shelters the tip. At full strength a covered tip ends at 8% of its solved radius. Bare ends stay rounded. The curve, swept leaf seats and both GPU uploads read this wood. Bud length scales with that same radius. Young leaves tuck forward, and composite sprays contract toward the tip along their supporting span. Connected axes, roots and shaped sections keep their original ends.

For a nonzero tuft share, the carried spray packer checks fit and shedding at full botanical density before the sweep. It records the farthest surviving attachment on each span without packing any instances. Taper fades in over the last fifth of the span and reaches full strength in the last tenth. A bare bend past the last peg counts toward the exposed length. This keeps the profile independent of the display prefix. Twig runs check the retained stations in the last tenth of their terminal segment. Direct field-only builds skip this pass unless active axillary flowers need the same tucked seats as the drawn tree. Geometry-disabled builds keep the solved wood and skip the pass.

`canopy.basalShedding` sets the shedding zone as a fraction of grown height above soil. The first fifth of that zone is bare. A smoothstep raises retention to one at its upper edge and surviving leaves expand from 35% to full size. The decision uses the original station key and ordinal before detail selection. Twig plans, predictions and placement share the decision. Carried sprays use their fitted seat, and the carried field samples the gradient across its estimated span counts without constructing a blade. The compact station format cannot represent these adjustments. Frond crowns and short-shoot clusters retain their own rules.

## The wood's curve (fn-208)

The wood is handed over as curves, not triangles (`telperion_core::surface::Curve`, `Expansion::curve`). The surface is drawn from them, by the GPU at the screen's error (fn-208) or by the CPU at a stated view and error. Every tree produces the curve from its solved skeleton by the sweep's own steps (paths, samples, frames), so its wood has one path to the screen.

| Table | Per | Holds |
|---|---|---|
| `points` | ring the sweep stands | centre, radius (girth with the run's easing and the flare, a shaped run's extent, or a root run's vertical half-height `b`), distance along the wood from the root, and the parallel-transported frame (`normal × binormal` is the tangent) |
| `runs` | run of the sweep, widest first (stem/branch runs, then surface root runs) | first point, count, whether it stands on the root (`trunk`), whether it is a root (`root`) and has an elevated origin (`aerial`), parent run index, the cell a shaped run is drawn as (an index into `sections`), its largest radius |
| `clusters` | up to `CLUSTER` (32) points of one run, neighbours sharing an end | a sphere round every ring (lobes included), largest and smallest radius, and for each of `LEVELS` ring levels (level `k` keeps every `2^k`-th point) the most a left-out ring stands off its kept neighbours, monotone; none, and no fillets, where `Request::curve_tables` is off, as in the npm package, which draws nothing from the curve |
| `sections` | shaped run | the cell (`tree::Section`) the tree keeps, stood on the wood as it is drawn: moved out by the flare under it. The palm's leaf bases |
| `collars` | primary surface root (`0..=16`) | `TrunkCollar` (`dir_x, dir_z, sharpness, amplitude, rise`) sculpting the lower trunk into root-aligned buttress ribs; empty when `plate == 0` |

A young shoot's jogs would fold the bark of the stout wood round it. `surface/shoulders.rs` spreads each bend that is too sharp for its girth over the rings beside it, on every run but fronds and leaf bases, until none is left: from 35 mm in radius on, in full from 55 mm, and further on a trunk than on a limb. A limb starts where its bearer is drawn (`surface/joints.rs`), and `tests/bark_folds.rs` holds the result over many trees.

On stems with water-storing tissue, `grow/storage.rs` retains the station, direction, radius and year of a shed lateral while its bearer lives. The local share of stored tissue in each cross-section weights the response at these wounds, dormant buds and live branch exits. `surface/shoulders.rs` raises a patch of wall facing each exit or wound and tapers the departing limb out of the shoulder. The CPU mesh and the GPU curve share these stations and their bark distances. The Hero and Forest shaders evaluate the periodic site profile and its two derivatives in `cambium.wgsl`. TMW1 v18 carries the leaf element whole, with the sections its shapes change over by, run sites, branch and primary-root fillets, the flag of a run a cut ended, and seven local bark-relief values, the ridge spacing last. TPK1 v19 carries the same element, that directory when present, compact motion joints and the wood and foliage owners that index them. A tree with neither stored tissue nor fluting has no cambial sites. Its major forks still have collars.

For the view-dependent Curve, `surface/curve/fillet.rs` samples 32 meridians around each structural exit against its profiled parent. A sample records the crossing distance, support, position, normal, tangent and signed vascular relief. Header word 7 stores the attachment radius on the parent. The last word of each meridian packs the parent’s axial offset, grain angle and local radius. The inherited field, support and contact distance use periodic monotone cubic Hermite interpolation with shared endpoint slopes. Hero stores each 2,080-byte table in 19 section rows. Forest directory words 4 and 5 locate the same 65 packed rows relative to the tree tail. Fine branches with a first free radius at or below 25 mm allocate no table.

For a fine shoot, `Curve::shoot_links` finds the bearer span from the attachment's distance along the wood and checks whether a child continues the axis. The free-end bit belongs to the run. Hero reuses the implicit level-zero word and Forest places one relative word per run after the detail directory. At resolved exits, the adaptive CPU tessellator and `shoot.wgsl` sample the local bearer frame, including gravity oval and helical furrows. The approximation excludes the parent's individual relief sites. Within 1.8 child radii of the wall, the shoot flares and turns its normal toward the parent. The GPU also blends bark charts there. Very short and grazing exits reduce the effect.

The fine sweep interpolates girth monotonically between stations. Below 18 mm radius, resolved shoots drift slightly between stations, swell at scar bands and carry a rotating two- and three-lobed cross section. The frame follows the drift, which vanishes at stations and socket contacts. A free end narrows into an ovoid bud over up to six radii of the final span. Its rounded pole lands on the original leaf seat. An end that a cut left (`CurveRun::cut`) has no bud. It is as wide and stands where the whole limb was drawn there: the cut reads that from the tree before any wood goes (`surface/outline.rs`, asked by `grow/whole.rs`), and its face keeps it beside the wood (`CutFace::drawn`), so it holds as the stub grows on. A shoot cut while it was still growing out has no such note: it is drawn to the next ring it had, and ends on the way there (`Tree::past`). Its face is a mesh of its own, `Curve::cut_shape` with `CutShape::maker`, and holds the tufts, ridges, steps and splinters the tool left. It comes in levels three times as coarse from one to the next, each made a piece at a time. The bark's own strip closes the last thirty-second of the way out to the outline. The error budget changes sampling density while preserving the aspect of resolved buds. A short clear span attenuates the collar. A continuing axis up to 25 mm in radius rounds inward to its original seat. If a shoot turns back and starts beyond the seat, an outward dome covers its cut base. Forest uses the same landmarks in its count and emission passes. Both renderers project filtered fibres, cork flecks and broken scar marks onto the young bark using the same angular frame and axial distance. These are surface marks. They do not add nodes or alter leaf placement. The fields perturb the normal, pigment and roughness alongside the material’s lenticels. They fade into mature relief over radii of 4–15 mm and lose contrast as the pixel footprint grows. The fixed mesh export keeps the original sweep and node indexing.

The CPU tessellator and `fillet.wgsl` draw the skirt from the parent tangent back to the ordinary child surface over 0.9 branch radii. At full support the child inherits the parent's normal and crest pattern. Between 0.45 and 2.25 radii it returns to its own vascular routes. Each run keeps its wind attachment and triangles. The welded skirt crossfades between parent and child cylindrical bark charts, including displacement, pigment, roughness, occlusion and normal perturbations. On active vertices only, the three coordinate and radius words are tagged by a radius word ≥ 2³³. Decode with `bark_charts` in the vertex stage before interpolating either angle as a unit circle. A radius-only reader such as the Forest caster uses `wood_radius`. Ordinary vertices and negative-radius cut faces retain the original layout. The weld is an approximation between sampled contacts, before wind and material displacement.

The surface builder uses each scaffold’s basal area as a proxy for the flow it carries. `surface/vascular.rs` projects the exit into the bearing stem’s transported frame. The ridge begins near the root collar facing that sector, or in the exit sector itself on an unbuttressed stem. A bough grows its own routes from the socket. As the bearing branch narrows at an outlet, the builder reduces the strand’s area weight and broadens its crest. The trunk keeps its full weight and concentration. Across a supported collar the parent field gives way to those routes over 2.25 child radii. A run without qualifying laterals has no independent vascular ridges. Each route bends with the lateral’s early turn and signed `/surface/spiralGrain`, meets the exit and fades smoothly above it. Bark coordinates follow the full helical grain through the fork.

These rows share the site directory. Negative concentration identifies a strand. Its eight floats carry start angle, angular travel, bow, fork distance, fade span, area weight, negative concentration and length. The CPU sweep, CPU tessellator and both GPU paths sum a narrow angular crest C and its wider bed B for each outlet. With strength F = `/surface/cambialFluting`, the added radius fraction is `0.36 F smoothstep(0.06, 0.24, r) × 1.36 (C − 0.46 B)/(0.32 + B)` and is zero on surface roots. Even overlapping ridges stay below 36%. The analytical derivatives include axial routing, fork fade and taper. Material furrows retain the complementary weight `1 − F` and their 28–115 mm activation interval. Forest reduces subpixel relief with the existing screen-space fade.

### A tree's first years

A tree begins as its seed can pay for it: three leafy shoots, on a stem just long enough to carry them by the measure every later shoot is born with, and nothing in reserve. A spruce's first stem is 6 cm, an oak's 10. All growth after that is paid for by its own leaves.

### How limbs come to hang

A limb leaves the trunk at the pitch its kind grows at, and no parameter says how it hangs when it is old. Each year `bend_year` (`grow/sag.rs`) asks what the limb carries more than last year, leaves included, and bends the wood that is there to bear it. The bend stays, because the next ring is laid round a limb already bent. The new ring pulls as it matures and turns the limb back towards the pitch it was laid at, with full strength once it stands 30 degrees off. A limb whose rings still widen therefore holds itself up; one that starves sinks. The trunk follows the same law and turns upright.

Three wood parameters set it: `limbMoeShare` (how stiff limb wood is beside the stem's), `creepRatio` (how much further it gives over the years) and `reactionStrain` (how hard a new ring pulls). The formula is that of a branch widening under load, by [Van Rooij and others 2023](https://doi.org/10.24072/pcjournal.308). The pull is one number for every tree, stems and limbs alike: the mean difference between tension wood and the wood opposite in 36 leaning tropical trunks, tabled by [Thibaut and Gril 2021](https://doi.org/10.24072/pcjournal.48); a conifer's compression wood comes to about the same. That it stops rising at 30 degrees was measured on leaning sugi by [Yamashita and others 2007](https://doi.org/10.1093/aob/mcl270). How much green limb wood gives over many years was not found measured, so that one is by eye.

### Shrub root crowns

`basitony` releases basal shoots. `basalStoolSpread` preserves their bud bank and shifts support from the parent stem to the soil. The first half of the range lowers the insertion to grade. The second spreads the rooted buds radially using each bud’s keyed orientation and the species’ annual shoot scale. In both solver trials and committed years, only the remaining bearer share contributes to the parent’s pipe area and bending moments. Each grounded cane starts a motion hierarchy at its own collar.

The seedling and new basal canes share two form parameters. `basalBudRelease` shortens the first year’s shoot while preserving the root crown’s bud supply. A seedling’s first stem is usually shorter than that already. On the first extension, the carbon estimate and the growth proposal use the same increase in bud readiness. The earliest possible insertion shifts toward the base. `basalDecumbency` tilts the opening shoot in its keyed azimuth. Later flushes respond to ordinary gravitropism and light. Both shares default to zero. The hydraulic height scale now extends down to 0.25 m, with seed variation bounded separately below and above 2 m. Below 2 m the ground clearance for lateral branches and fine shoots scales with the hydraulic height scale. A fully decumbent stem retains its wood radius as clearance when bending under load.

`pipeline::build_on_ground` takes a local elevation callback in metres. Supply zero at the central collar. It moves each spreading cane and its descendants together before clothing and surfacing. Aerial roots on spreading shrubs reach the local soil. The central root plate stays level even when the tree also grows aerial roots. Ordinary builds use level ground.

### Adventitious roots

In Stage 2, `pipeline/roots/aerial.rs` reads the posed span, age and order of each living internode when `/traits/roots/adventitiousRooting` is positive. The grower retains the endpoints of newly formed wood before annual creep. Roots follow that original path near the ground and the current pose at the socket. Each candidate draws from the segment lineage and its own station. Rooting declines exponentially with height and order, more slowly at high `aerialPersistence`. An emerging root leaves its bearing edge, then turns toward gravity at a rate controlled by `rootGravitropism`. At first contact with the height callback, elongation gives way to burial and secondary thickening. Round sections share the coarse-root budget with the basal laterals, preserving the basal section law.

Each elevated `RootRun` identifies the bearing edge and fraction. Its bark distance begins there and the corresponding curve can receive a fillet. These roots contribute no basal collars. Cluster bit 6 on roots, Hero ring bit 8, forest mesh run bit 2 and Forest segment bit 7 on roots distinguish the round section from the oval below. Forest reads bit 7 together with root bit 3. The mask `flags & 136` yields 136 for aerial roots, 8 for surface roots and 128 for crown shoots with private links. A grounded prop uses a passive copy of its bearer’s wind pose and twig flex in the existing buffer. Its fourth bend component gives the height over which displacement fades to zero at the ground. The original bearer row remains free. Zero initiation skips all candidate and allocation work.

### Surface roots, flare ridges, and buttresses (`visible-roots-flare-and-buttress`)

Collar-driven lateral roots and their area-conserving forks (`a_child² + a_parent² = a²`, until the coarse-root wood no longer pays for them and they thin away) are laid out at the end of Stage 2 (`pipeline/roots.rs`) from the trunk's grown collar radius `r0` and `/traits/roots/*` (dormant when `plate == 0`), stored in the side table `Tree::roots` so `Tree::nodes` and every clump, stem, flare, and foliage reader stay unchanged. Primary laterals satisfy `Σ a_k b_k² = plate · r_wood³`, or the smaller plate the coarse-root wood pays for (`Tree::root_plate`), against the structural wood collar radius `r_wood = r0 · collar.wood_radius` (identically `r0` when `storageParenchyma == 0`, preventing parenchyma-swollen outer collars from inflating anchor volume or hiding surface roots inside a drum skirt; bounded by `coarseRootRatio` shoot volume in the collar's own tissue, `Collar`, `cambial-storage-parenchyma`) along space-locked plan paths keyed by `(seed, k)` against a terrain-height callback `ground_y(x, z)` (defaulting to flat `|_, _| 0.0`). Each primary lateral records its exit azimuth, presence, collar width `a_k`, collar height `b_k`, and grown reach (`RootCollar`), while `Tree::root_wood_radius` carries `r_wood` internally into Stage 3 buttress normalization (`surface/buttress.rs`).

To grow the trunk itself into its roots rather than attaching roots to a circular bell skirt, Stage 3 (`surface/buttress.rs`) computes `Curve::collars` (at most `MAX_TRUNK_COLLARS = 16` `TrunkCollar` descriptors) and continuously transfers circular `flareRadius` excess out of the inter-root valleys (`valley_flare_radius`, identically `flareRadius` when `plate == 0`) into root-aligned buttress ribs (`M(y, θ) = sqrt(Σ_k (A_k · (1 - clamp(y/h_k, 0, 1))² · exp(κ_k (cos(θ - θ_k) - 1)))²)`). All wood emitters — CPU static sweep (`surface/build.rs`), CPU view tessellator (`tessellate.rs`), standalone GPU (`curve_walk.wgsl` + `curve_emit.wgsl`, carried in the `Config` uniform buffer), and Landscape forest GPU (`forest_curve.wgsl`, packed immediately before the trunk's first point under `FLAG_TRUNK_COLLARS = 16` with lower-trunk span refinement) — evaluate this same formula and its exact analytical angular and vertical derivatives `(∂M/∂θ, ∂M/∂y)` with zero new GPU storage buffers and zero extra per-point words. Above `max(h_k)` and on dormant trees (`collars` empty), modulation is identically zero.

In the wood curve, root runs carry one free flag bit (`CurveRun::root`, cluster bit 4, record bit `ROOT = 128`, forest segment bit `FLAG_SURFACE_ROOT = 8`): root-flagged rings are exempt from the `y = 0` ground clamp so tips bury cleanly underground, and for collar laterals and their forks all emitters recover half-width `a = clamp((r - y) / 0.6, r / 32, r)` and oval load `(r / a)² - 1` from the stored vertical half-height `r = b`. A shaped run's ring is the cell's own (`Section::vertex`). The bark's usual coordinates are `(along, θ)`; for roots, the curve advances `along` by the longer of the centre and dorsal chords through the collar bend while preserving the root's own crisp local normals and longitudinal bark coordinates (no root-side cylindrical warping). Inset stations descend along the primary's own plan and the round section undulates before its phase-dependent descent buries the terminal cap. The standalone wood shader fades branch-socket contact near ground level where a flaring trunk would otherwise produce a dark band. Forks inherit the parent's relative burial so a submerged split cannot sprout a detached bright tip.

On the GPU a point is 32 bytes (`CurvePoint::pack`, `POINT_WORDS`; host decision 8):
- float32 centre, non-negative radius (bit 31 carries the MSB, bit 4, of 5-bit `sky_visibility`) and distance along;
- the frame's two vectors, octahedral at 23 bits a component, with bits `28..31` of word 7 carrying the low 4 bits (`0..3`) of 5-bit volumetric `sky_visibility`.

A ring drawn from a packed point stands within 1e-6 of its run's radius and two float32 units of its position from the exact one. A test measures this for every preset (`curve/tests.rs`).

`Curve::tessellate(&Viewer, error, budget)` is the CPU reference of the surface at the screen's error (fn-208, host decisions 2, 3 and 5). It surfaces the curve for one view within `error` pixels:
- **Ring level:** each cluster keeps the coarsest ring level whose error stands under half the budget at its nearest depth.
- **Pieces:** a curved stretch between kept rings is cut along its Hermite curve until its chords sag under that half (`Lθ/(8m²)`).
- **Sides:** each ring takes the fewest sides, `3·2^k`, whose polygon stands within the other half (`ceil(π / acos(1 − e/ρ))`). When the curvature factor `b` exceeds one, require at least `2π sqrt(ρ b / (8e))` sides as well. With active cambial depth `c` and faded material-furrow depth `f` (`depth = c + f`), the combined flute factor is `(1 + c · 1.48 · (9 + 1)² + f · (5 + 1)²)/(1 + c + f)`, reducing to `1.0` where both radial weights are zero. On round runs multiply it by `1 + load (normal.y² + binormal.y²)` to bound the projected ellipse. Shaped cells have their own profile and omit this multiplier.
- **Normals:** analytic, from the tube's radial direction, the lobes' turn and the radius's slope along the curve.
- **Bark coordinates:** `(along, angle)`, as the sweep's.
- **Budget:** a budget of triangles coarsens the error by 2, 4 or 8 and reports the scale; past that it refuses by name.

It is camera-dependent by definition, and reads only the curve.

A cluster the view touches is surfaced whole, so some of its wood stands beside or behind the eye. A depth therefore counts as at least a share of the distance to the eye (`Viewer::depth_share`): a half, or less where the frustum's corner stands shallower, so wood in view always keeps its own depth.

The sweep's rings drawn from the curve alone are the sweep's own, to the bit, for every values preset, the palm's shaped cells included: that is what shows the curve carries the whole wood.

### The renderer's one wood path

The curve is the renderer's only wood (host decision 20). `TreeMesh` carries it beside the reference build's `SurfaceMesh`, `Renderer::submit` uploads it, and nothing else of the wood reaches the device; the CPU mesh stays for tests and for consumers without a GPU.

The CPU mesh cuts every ring of a run with one count of sides, the count its widest drawn ring `r` needs (fn-362, host): the fewest `n`, three at least, whose polygon's flat, `r (1 − cos(π / n))`, stands within `FINEST` (0.2 mm, the thinnest wood drawn) of the circle, and never more than the surface's grown-ring cap (`max(radialSegments, 36)` when `/surface/cambialFluting > 0`, else `max(radialSegments, 20)` on grown trees, or `radialSegments` in direct `surface::build`, further capped by `Request::wood_radial_cap` when Studio Export requests `Balanced` or `Light`). At 20 that is 3 sides at 0.25 mm, 7 at 1.5 mm, 12 at 5 mm and 20 from 1.5 cm on, so trunks and limbs are cut as before and a twig is not cut like a trunk. A run never changes its count between rings; a child run joins its bearer by its sunk socket ring whatever either's count. The curve keeps no count: the GPU cuts each ring by the view's error, above.

The CPU mesh is written in chunks of at most 65,536 vertices (`SurfaceChunk`, fn-291), so every index fits 16 bits and no buffer needs one long run of memory. Runs fill a chunk in table order until the next does not fit; a run longer than a chunk splits at ring boundaries into pieces that repeat three rings, and its last piece repeats the first ring and the bottom cap too, so the chunks laid end to end draw the run's triangles in its order. A chunk keeps three f32 a vertex of positions, its unit normal folded onto the octahedron in two snorm16 (`surface::encode`, within 1e-4 radians), its bark coords in two unorm16 (the distance along over `SurfaceMesh::along`, the angle over a turn, each within half a code) and `u16` indices local to it. The CPU entry returns the chunks with positions, normals and indices; the coords stay in the core (`docs/migration-0.2-wood-chunks.md`). Each frame the renderer surfaces it twice, for the camera and for the sun's map, in one compute pass that the timer's fourth pair stands around (`surfacing_p50_ms`):

1. `measure` counts each cluster at the four error scales, and `choose` takes the finest that fits the view's budget.
2. `count` and a three-pass scan give every cluster its offsets.
3. `rings` walks each cluster into ring records: a ring's point, sides and form, and where its vertices and indices go.
4. `emit` writes every ring's vertices and indices, four lanes a ring, by an indirect dispatch.
5. `draws` writes the two indirect draws, tubes and ribbons.

The width that gets a shoot onto the sample pattern and the width that
colours the picture can differ. In a four-sample lit view, `ribbon.wgsl`
records the excess over physical width. For a gathered twig, all the wood
in its box counts toward that physical width. The strip stores its excess
in the bits of the normal that a tube uses for the root valley. Four
more bits on each of two normal components give the position across
the whole strip, even where two levels share it. On dead wood the
physical radius determines whether the sides are visible. The larger
radius that gives it mature bark affects the material alone. The wood
shader measures how far the real strip crosses the pixel and sends that
area minus one in the colour's alpha. `hdr_post.wgsl` shares the area
between the samples hit and estimates the light behind them from a free
sample in the pixel or a neighbour. If none is visible, the wood stays
opaque. Depth and shadow sampling keep the rasterised width.

Furrowed bark has one relief (`bark-relief-that-is-clean-close-and-lasts-with-distance`). A point of the bark stands `bark_relief_metres * height` off the smooth wood along its normal, `height` read from the bark atlas. `bark_mesh_share` says how much of that the mesh carries: all of it on furrowed wood too stout to bear leaves, none on twigs, papery bark and ridges under 5 mm, which keep the traced ray. The ray cuts only what the mesh leaves, so no furrow is cut twice. Vertices stand four pixels apart and never closer than 5 mm (`bark_mesh_spacing`); the height is read at the atlas level as wide as that spacing, and past half a ridge the mesh hands the relief to the shaded normal by degree. No distance in metres takes part. The sides and pieces double as the eye nears, so vertices nest. Rings and stretches of a cluster that stand outside the view are cut eight times coarser. A view past its budget keeps the relief at scale 2, spaces it twice as wide at 4 and leaves it to the ray at 8. In the forest a segment of 512 vertices or more is emitted in slices of four rings by a second indirect dispatch, because one workgroup walking a whole trunk segment held the frame at 1 m. The shaded normal is the smooth wood's plus the atlas's slope. The sun's map holds the smooth wood, and the bark shades itself by its march towards the sun. A curve whose bark carries relief (`Curve::sine_furrow`) drops the coarse mesh's sine lobes, in the drawn mesh and in the fillets cut against it, since a skirt fitted to lobes nobody draws stands proud of the trunk. A skirt reads its bearer's bark through `Curve::bark_chart`, where the bearer draws it, the flare's fan towards its roots included, and stands no lower than the bearer until it has left it (`bark_skirt_lift`). The screen's occlusion and the bark's own see the same furrow, so the deeper holds, not their product (`bark_probe`); a furrow's shaded wall takes light from the sunlit wall across it (`bark_bounce`).

A view's budget is its pixels times a bound a pixel on rings, vertices, tube indices and ribbon indices (host decision 19, `curve/target.rs`). A view past its budget is drawn at a coarser scale and reports it. Points, records, vertices and indices are each bound in two slices of at most WebGPU's default 128 MB, so the same passes bind in a browser (host decision 21).

### Near trees off the page's thread

A browser forest draws each near tree in full detail in one of 16 slots, and two things about them are worked out in workers so that the page's thread only hands bytes over.

Their detail: `WebTreeWorker.refineHero` answers with a packet (`forest/wire/detail.rs`) whose arrays are already the card's bytes: the wood, the crown leaf by leaf and its groups. A tree packed with its detail (`packTree`, `takeHero`) is drawn once for both. The page passes it to `submitHeroMeshBytes`, or to `stageHero` for the next year of a tree that grows, and each picture writes at most an upload budget of it (`set_upload_budget`; the browser's is 2 MB) into a spare slot. The tree keeps its coarser state until the detail is whole and posed, then changes in one picture (`forest/streaming/staging.rs`). The 17th slot's memory is the price.

Their sway: `NearWind` (`packages/render/near-wind.ts`) carries one request at a time to a worker that steps every near tree's limbs, and the answer is drawn from the next picture on (`forest/near_wind.rs`). The picture, its shadows and contacts read that one pose. A late answer covers all the time since the last, so the sway never runs slow, and a tree's generation keeps an answer from another tree that took its slot. `NearWind.settle()` waits for the pose of the exact clock, for a still that repeats. A renderer nobody sends away, the native one among them, steps the sway itself as before.

## Steps

`Request::steps` asks for the whole tree as plain meshes from coarse to fine (`pipeline/steps.rs`), for a consumer that instances thousands of trees and cannot choose detail a leaf at a time. The npm package hands them out. Studio and Unreal draw from the curve and the element's own levels and do not read them.

A step has one length, its `error`: the size of its groups in metres, 0.1 m times powers of √2 up to four tenths of the tree. The placements are halved box by box until no box is larger than that. Where leaves hide a box it may be wider, by `√(0.5 / s)` and at most twice, `s` being the share of the sky its best lit leaf sees: that is also how often a view reaches it. Each box becomes one piece, the element's coarsest level that still has the element's shape with its largest parts alone, as many as the leaves of the box share out, laid along the group from end to end. It takes the face of one of 32 of its leaves, the one with which all pieces so far show closest to what their leaves do, to eight sides and to the sky (`steps/crown/balance.rs`). Wood thinner in radius than a twelfth of a group joins in too, as one stick a box; stouter wood is swept in tubes that stray at most a twenty-fourth. Each step is then solved to the tree's own cover, from four sides on 384 by 384 samples: the width of the sticks and that of the pieces together, until the step covers what the tree does and as much of what is seen is wood. Bark is far darker than leaves, so a step that shows more of it is a darker tree. The tree's own cover is exact, a line of sight against every leaf's finest mesh, and one line in four also asks whether a leaf stands before the wood.

A step wider than an eighth of the tree (`Step::far`, `pipeline/steps/far.rs`) is for a tree under some 45 pixels tall and has a hundred pieces or a few hundred, too few for one that shows too much to a side to be made up for by the rest. Four things differ. Its pieces have no vertex inside their outline, and a box of twigs is one stick however thick, laid along the run with the most wood, so that a trunk in it stays a trunk. A box with less leaf than a pixel, a sixth of the step's length square, is one with its nearer neighbour: such are the tips of the longest shoots, and a weeping willow has thirty of them. Its boxes of leaves are 0.84 times as wide, and leaves widen those of the twigs they hide by 2.7 times as much, one pair for every tree, fitted so that spruces of 12, 30 and 60 years and a birch, an oak and a pine of 40 end at 200 triangles or fewer. And what the step covers from straight above is held within it: the faces are chosen to show the sky more or less until it covers what the tree does, then the widths are solved again, twice in turn, on a quarter of the samples. A finer step takes that measure of the sky from the step made before it. The light of these steps strays further than theirs; the README of `telperion/three` names by how much.

The forest renderer draws its far crowns by the same rule (`steps/levels.rs`, `crown_levels`). It can pick detail part by part of the view, so it asks for the groups of one crown at doubling sizes, each lying in one of the next, and draws a group as one leaf of the crown's coarsest mesh, stretched along its own three axes to where the group lies. Each size is solved so that its groups cover what the crown's own leaves do. Wood has no part in it. The finest is as many groups as a tree far off may have leaves; a tree near by keeps every leaf below them. `arena/cluster.rs` stores them and `forest_foliage_select.wgsl` goes from a group to those in it while the group grows from 4 to 5.5 pixels wide at the finest, and to twice that where a forest begins: its detail factor (`ForestRenderer`'s `coarser`) widens the groups and what a leaf's shape may be off by together, and may change between two frames. In the woodland the two widths can differ. A distant broad leaf can lose some of its shape before it joins its neighbours. Even at a factor of 1 the woodland draws larger groups low in the crown between 26 and 34 m and beyond, keeping the sprays high against the sky fine. The mirror sees broader groups through the ripples. The leaflets of a divided leaf are all kept, however many they are, and their groups count as at least three times as wide as a leaflet is long, so that a frond keeps its rows until a leaflet is about a pixel broad. The fewer leaves a crown has, the less coarser it is drawn: from 20,000 leaves down to 2,000 the factor goes evenly, by ratio, back to 1; a tree's flowers and its fruit are counted by themselves. A leaf that divides into blades counts here as its area in leaves of 25 cm², from one up to as many as it has blades (`worth`, `arena/foliage.rs`). A near tree too is drawn as finely as at 1, from twice the size at which it became one, and on the way there by degree (`foliage_select/pass.rs`, `seen`). A tree whose full mesh arrives keeps the same groups, and they open into their leaves as its detail glides in, so no two crowns stand in one place. `forest/far_cover.rs` holds five species at 25 to 200 m, and two on their way to full detail, to 0.95 to 1.05 of what the full tree hides of the sky at a detail factor of 1, and to bars of their own at the factor a forest begins with, on pictures that paint every leaf and twig black. That full tree is no truth by itself: it draws thin twigs wider than they are, and from 50 m on it drops them. So a tree fails only if it misses its bar, on the same side, against both that one and the full tree drawn at 400 pixels a metre or more and brought down to the same size. The crown is parted once for every size, and a coarser group adds up the finer ones it holds. The levels still take 0.05 to 0.25 s of one core for a tree of 40 to 50 years, so whoever streams trees packs them off the render thread (`HeroMesh::packed`, `packTree`, `growPacked`). A growing year that the next soon replaces is solved on fewer samples (`CrownRequest::passing`); the year a tree stops at is solved in full.

A tree far off draws none of its wood under 14 mm in radius run by run. Those twigs are gathered as a step's are (`steps/twigs.rs`, `twig_levels`): in each box the longest twig stays as it grew, in its own bark, and so does all it grows from, down to the stouter wood (`steps/shoots.rs`): no twig hangs loose at any size. What is kept in a box is drawn as wide as all the twigs there. A twig keeps its bends too: it is drawn in as few straight parts as stray from it by a thirty-second of its box at most in the finest size, a pixel at 14 m for a tree of 13 m, and by a twelfth in any other, 1.25 pixels where its size is first drawn. The boxes come in five sizes, each twice the last, the finest a sixty-fourth of the tree's longest side. Half a twig's width is a twelfth of its box at most, and a box whose twig would be wider is halved. All twigs of a size are then widened by one factor, none past that twelfth, until they and the stouter wood cover what all the wood does. A box whose twig would need more is halved too. `curve_arena/twigs.rs` stores one in 16 bytes behind the tree's points, and `forest_twig.wgsl` draws it as a flat strip of four corners. A size gives way to the next finer while its boxes grow from 11 to 15 pixels wide, and the widths of the two add up to one throughout. Only a near tree's packet has the finest size (`hero_detail.rs`), which comes in over the first quarter of the way to its own twigs; a tree near by that has no such packet yet is drawn by boxes of a thirty-second, and its twigs stray by more than a pixel or two there. A near tree's own twigs come in as the gathered ones go, and the two add up to what the full tree draws. That is wider than its twigs are, so a tree more than 64 to 160 pixels tall has its gathered twigs as wide. A gathered twig is drawn further back than it lies, by its box's width times the square of the share leaves have of all that the tree hides, since the twigs it stands for have their own leaves before them. The twigs of the widest boxes also join the wood that shadows and reflections are drawn from (`forest/tree/shade.rs`). `forest/far_cover/twigs.rs` holds five trees of many twigs, and a cypress, to the cover and the colour of the full tree, seen closer or from the same camera, and walks away from one to find no step.

A far tree's flowers are grouped by that rule too (`forest/tree/blossom.rs`). Its petals and its fruit are each a crown of their own beside the leaves', since each has its own stage of growth, and that stage is their size. Fruit that ripen far apart make up to four crowns, each of one ripeness. They lie in the leaves' arena and are chosen and shadowed as leaves are. Each is drawn by a row of its own behind the trees' rows (`gpu_table/blossoms.rs`), with a material that carries the petals' colours in the leaf's fields, and shaded by `forest_flower.wgsl`. A tree without flowers has none of this. The stalks are in neither crown, so far off they are not drawn. When a tree gets its near place, the flowers grow in as the groups shrink.

Beside the steps lies one more wood, the `twigs`, for a tree too close for its finest step: `ThreeForest` draws it with the tree's own limbs of 1 cm radius and more, so that no near tree draws every ring of every twig. It gathers all thinner wood in groups of 2.5 cm by the rule above, and each run of it begins at the last point that still belongs to the limb, so no gap opens between the two.

Six rules give a piece the light of its leaves, all found by measuring. It is turned as one leaf of the group is and not as their mean, because a mean of many leaves lies flatter than the leaves a viewer sees. A strip of needles keeps its own look square to the shoot and takes the lean along it of one needle's face (`steps/facing.rs`): needles lean along their shoot, so on a hanging one half of them look up at the sun. Across itself it turns from side to side as far as the needle does, which is round where the strip is level (`Facing::turn`): lit as a level face it was a mirror to the sun. It is never folded deeper than the leaf itself, or its smooth normals would point where no face does. It has the gloss, the sheen, the thickness and the tint of the leaf's own maps, as their mean, and shows its upper and its under side as often as the leaf does (`output.steps.leaf`, `packages/three/surface.ts`): a closed needle never shows the paler inside. And it carries the shade its leaves throw on each other, which one piece cannot throw on itself. Leaves strewn `d` deep cover `1 − e^−d` of their place, so `layers`, what the leaves cover each alone over what the piece covers, is `d / (1 − e^−d)`. From opposite sides an eye and a sun both reach `d e^−d`, a share `layers − d` of what is seen. Leaves are not strewn so: a needle's neighbours on its own shoot are too near to shade it in a game's shadow map, and a conifer lets two to three times as much sun through. So that share only says how the shade is spread over the pieces, and how much there is of it is counted. Each of the pictures the cover is solved on, at half its samples a side, also says of how many of the leaves seen nothing else on their line shades them (`Cover::lone`), once for the tree and once for the step's pieces, and the pieces take from the sun what the tree's leaves do and they do not (`Tree::lit`, `steps.rs`). What lies nearer than a shadow map's bias, taken as 5 cm (`SHADOW_BIAS`, `steps/cover.rs`), shades nothing. The share a piece lets through is the fourth byte of a normal, and `tree_within` (`shaders/crown_light.wgsl`) dims a light by it as the eye leaves the light's own side: fast at first, since a leaf's shadow is no wider than the leaf and shows at once, and in full where the two stand opposite. The forest renderer still takes the share of leaves strewn evenly for each of its groups (`CrownPiece::lit`), so its far conifers are too dark against the sun. Its strips lean too (`steps/facing.rs`, `blade_normals`): it draws one mesh for every shoot, so each strip runs from one lean to another over its length, as far apart as its needles' are.

What a leaf covers, here and in the forest's groups and the coarser meshes of a leaf, is what lies inside its drawn outline (`foliage/margin.rs`), not the mesh that carries it: many small lobed leaves close more of each other's gaps than a few large ones, and steps solved on the plain mesh left a maple up to a quarter thinner. A step for three.js is the one exception (`cuts_steps`): where its coarse leaf mesh spills no more than 5 % past the outline, as a birch's does, the step is drawn with that mesh whole and has no mask, because three.js reads the outline once a pixel and would take the rim of a small leaf away twice. It is still solved by the outline, and what spills makes it 1 to 1.5 % too full just under the limit. The forest's groups are always cut. Only how wide the twigs are gathered still goes by the plain meshes.

`steps/tests/sun.rs` holds what the sun reaches of a step beside what it reaches of the tree, looking at both in depth from the eye and from the sun. `steps/tests.rs` holds height, outline, cover and the share of wood from eight sides that were not solved on, for five species and four young trees; bare ones it holds in height and cover, and prints their outline, since a twig is thinner than its samples. `tests/browser/three-steps.mjs` holds height, outline, cover and brightness in pictures: of two small trees in the steps seen from near, and before a release of a bare tree and the grown ones in every step, the steps wider than an eighth of the tree from overhead as well.

In Studio and the forest, the fraction of sky a leaf sees governs its
indirect light at every level. `leaf_access` in `canopy.wgsl` gives the
open directions sky light and the others light filtered through nearby
leaves. The direct beam has its own shadow and transmission.

## Why not a resolver

fn-152's review (`.flow/evidence/fn-152-one-parameter-table-the-generator-flows/ASTRA-REVIEW.md`) rejected one `resolve(&Family)` for every derived value: values live at the family, the grown tree, a branch and a surface sample, and requests skip outputs nobody reads. Typed inputs at the family's lifetime and ordinary functions below it keep each derivation where its inputs exist, and the executor interface is the one door tools and tests use.

## Tests

Tests of a stage's implementation are private test modules of the crate, `crates/telperion-core/src/suite/`, compiled only into its own test binary. They name the crate as its consumers do (`telperion_core::...`, through `extern crate self`), and under `cfg(test)`, which no other crate sees, each contract module carries its whole stage; no feature opens the stages to another crate. Tests that need only the public build stay in `crates/telperion-core/tests/`. Stage functions no production path calls any more are compiled for the suite alone.

## Compound leaves

A leaflet can continue as a secondary rachis, or pinna. On a Yoshino cherry, try `leafletCount = 26`, `rachisLength = 0.26`, `leafletPitch = 70` in the canopy and `length = 0.08`, `width = 0.016` in the element. Raise `pinnaContinuation` in the canopy toward 1 to see the smaller blades open along both sides. The longer the leaflet relative to its width, the more pairs it can initiate.

The default of zero keeps each leaflet whole. A carried shoot uses its undivided leaf to allocate sites, so division leaves the attachment sites and wind owners in place. A mature frond places one pinna at each original leaflet site. Both share the existing detail levels and blade material. Cards, single blades, leaves without a rachis, whole fronds beside leafy shoots, spiny leaves and crowns with juvenile strips keep the original blade.

### Joined segments

A fan palm's leaf grows as one folded sheet that comes apart along its folds. `leafletJoin` in the canopy (0 to 0.95) is the share of the segments' length that never does. On a leaf gathered with `leafletFanSpread` and fanned with `leafletFanArc`, set it to one less the published depth of the split: 0.5 for a blade split half its length, 0.25 for one divided three quarters of the way. Fit the element's `width` so that neighbouring segments just meet where they come apart, about `length × join × arc in radians ÷ leafletCount`; a wider segment only folds deeper.

At zero every segment is its own blade. Above it a rosette's leaf is one placement of one closed sheet, drawn by `foliage/joined.rs`, and a grown shoot's compound leaf carries the same sheet on its petiole. The leaf plan, the light field and growth still read the segments one by one, so the join changes neither light nor growth; a count of planned leaves therefore counts segments, and a count of drawn ones counts fronds. One tree draws one sheet, turned, bent and sized frond by frond, so every frond shares one pattern of fingers. Where `pinnaContinuation` divides the leaflets, they stand free along the frond and the join acts one order down: it is the share of each small blade that stays grown together with its neighbours along the leaflet's midrib, as on a male fern. At full division those blades are then one closed sheet, which the renderer does not bend blade by blade. The join is dormant on cards and in mixed crowns.

## Every leaf grown is drawn

The grower counts each limb's leaf, and the tree is drawn with that leaf (`grow/foliage_pack/limb.rs`). No leaf moves to another limb, and what is drawn stays within 2 % of what is carried (`tests/leaf_drawn.rs`).

- **How many.** A limb has as many shoots as its leaf fills, rounded up. A twig too short for a whole shoot holds a smaller one, and the limb takes more shoots to make up for it. None grows past its species' own size.
- **Where.** For needles, every length of living twig bears one shoot before any bears two, and the rest stand by length. Where a limb has less leaf than twig, its shoots shrink, down to 0.7 of their length, to cover more of it. Shoots that share a stretch of twig are turned about it by the golden angle; in a flat spray they bank at different angles instead.
- **How large.** Leaves in the sun are smaller than leaves in the shade, and a sunlit limb has more of them.

Four rows leave leaf out on purpose: `apicalTuft` keeps it small at the tips, `cauline` and `basalShedding` bare twigs, and short twigs have room for less than a whole shoot. The grower still counts that leaf, which is an open point. The smaller blades of `axillaryFlush` go the other way: they stand beside the leaf that is counted and are not counted themselves.

## Foliage on young stems

The `caulineStemShare` canopy parameter shifts leaf bearing from lateral
twigs to the actual chords of live stems. A chord keeps its full share
through 10 mm radius, tapering to zero at 36 mm. Leaf longevity limits
the eligible years. The existing shaded collar exclusion still applies
above 22 mm radius in low light. Without cauline shoots there is no
transfer.
On eligible stems the same transfer shortens pairs of lateral twigs
together, including their forks. The spatial field splits its estimate
between lateral pairs and direct chords with the same transfer.
Flowering tips from both
kinds of wood share the branch lookup used by axillary buds.

The form parameter `shootOrthotropy` biases buds on the upper side of a
branch toward the sky. It strengthens upward turning of growing laterals
and lets evergreen twigs keep rising. Downward buds emerge closer to
horizontal and the branch socket moves from the parent's tip toward
the bud's actual position. Basal emergence keeps its own lean.

On spiral and opposite needle shoots, `leafSplay` opens mature needles
toward 80 degrees from the axis while the youngest approach 30 degrees.
This applies to composite needle shoots, with no change to rosettes
or individual broad blades. Below 0.2, `element.tipSharpness` rounds
the contour while keeping support for analytically cut margins.
The smallest value is 0.02.

## Axillary leaf fascicles

`/canopy/axillaryFlush` grows a short axillary shoot (brachyblast) at each
primary leaf station. Its three progressively smaller blades fan from the
same seat. They reach 75%, 62% and 48% of primary size at full expansion.
The primary spacing and azimuth follow the existing phyllotaxis parameters.

A leaf stands by one law (`foliage/station.rs`, `axis`): it points straight
off its twig, plus `forwardLean` along the twig, plus `leanRise` along it on
the upper side alone, plus `outward` away from the trunk, plus `upward`. A
broad shoot's leaves each have a place of their own, so each follows the law
where it stands. The needles of all shoots share one mesh, so they follow it
on a level shoot that heads away from the trunk (`spray.rs`, `needle_axis`).
`cauline` is the share of the leafy twigs that bear leaves, drawn per twig
from its key. Turning a leaf never moves the base of its petiole.

On needle-scale composite shoots, `oppositeLeaves` blends the spiral toward
pairs spaced about 9 mm apart. Each node turns a quarter turn and carries
the same small azimuth offset for both leaves. The first pair straddles
local X at the axillary flower seat. The upper face turns toward the shoot
tip. Appression and planar fans recede as pairs develop. The last partial
blade shrinks before removal, with the spiral's original seed keys kept
for surviving blades. For linear sprays the share allocated by span length
rises from zero at a target-to-blade area ratio of 7.5 to the opposite share
at 12. This uses the undivided blade even with axillary flush. Full tiles
share the available wood evenly. A lone tile seats distally. The leaf
section still controls roll. Single leaves retain their separate pairing rule.

At expansions of at least `f32::EPSILON` (below this the float mesh cannot resolve the blades), station placement, reservation and the field plan
count three extra blades per retained station. Each uses the station's
distal motion owner and ground contact solver. Carried crowns count each leaf
of a broad shoot, and a needle shoot as one. They allocate sites from the original element and draw a seeded fan within
the shared leaf geometry, so the entire tuft moves with its primary. The
flush fades as `rosetteFronds` rises to one, and defaults to zero.
