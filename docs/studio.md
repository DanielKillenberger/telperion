# Tree Studio

## Add yours, explore with me

The species we know are only landmarks in one continuous space of trees, and most of it nobody has looked at yet. Everyone is invited. [Open Tree Studio](https://telperion.killenberger.com) to explore known species alongside trees nobody has named. Ask for twelve others as often as you like. A phone shows two more sheets of prepared pictures before growing new trees on your device. You can ask for trees in blossom, umbrellas, red and gold ones or small ones only. Open one and go on from it. **More like this** takes small steps around it, and you may keep its crown, leaves, bark or flowers while the rest changes. **Further out** goes on in one direction, past the species we know, for as long as what grows is a tree. **Ages and siblings** shows it at six ages, and six more of its kind from other seeds, side by side. When you like an unnamed one, open **Tree actions** and choose **Claim this tree** to name it. It stands in the library as a find, not a species, with your name beside it and a link that opens this very tree. Your tree is then free for anyone to use, for anything and without naming you. **Keep it** holds one on your device without publishing it.

Prefer a tree you know? Use **Known species** in Explore and search by name. Open **Shape this tree** to change one by hand or with your own AI, then choose **Add to library** under **Tree actions** for a species you made.

Some trees cannot be grown yet. If something stops yours, choose **Can’t get the tree you want? Tell us** in Tree Studio, or [write a report](https://github.com/DanielKillenberger/telperion/issues/new?template=1-tree.yml). It asks for one reason: there is no setting for it, a setting does the wrong thing, or a setting stops too early. We test it and answer you there. If you only miss a tree and do not know what stops it, [tell us which one](https://github.com/DanielKillenberger/telperion/issues/new?template=3-idea.yml). What is really missing goes on our list of things to build. A report may wait, and we promise no date. [More about it](https://github.com/DanielKillenberger/telperion/blob/master/CONTRIBUTING.md).

## Growth, seasons and detail

[Try Tree Studio and Valley Landscape](https://telperion.killenberger.com) in a WebGPU browser. Studio grows the tree in a Web Worker, so the page keeps drawing while the tree grows. Step one year either way beside **Age** or choose **Grow from here** and pause on a later year. **Grow In** replays from year 1. **Play Year** shows the seasons. Age, seed and parameter edits keep your camera in place until you choose **Reframe** or open another species.

On a phone the tree fills the screen. One bar at the bottom holds the age and opens **Grow**, **Light**, **Wind**, **View** or **Shape this tree**, one at a time, and the tree moves into the space each one leaves. **Hide controls** clears everything but the button that brings it back.

Use **Inspect LOD** in Valley Landscape or under **Scene → Lighting** in Studio. Press **L** to hold the last frame’s camera for detail selection, then move closer to inspect the wood and leaves. Press **L** again to resume. **LOD tier** colors Hero trees mint, Mid amber and Far violet, with alternating brightness across the wood’s rings and sides. **Foliage level** colors leaf mesh levels from blue to gold and the crown’s groups of leaves violet, pink and red, the widest last. **Wind activity** shows displacement from rest in blue through cyan and yellow to red (about 51 cm). **Off** restores normal shading. Wind and ongoing growth continue while selection is frozen.

In Studio, **Play Year** takes a grown tree through budburst, flowering, leaf expansion, autumn colour and leaf fall. Whole ages show the preset’s display phase. Yoshino cherry opens in spring and most trees open in summer. Advance `/bloom/seasonAdvance` by a fraction of a year to sample another phase. Sunny leaves turn first and dry before dropping. See [the parameter reference](https://github.com/DanielKillenberger/telperion/blob/master/docs/parameters.md) for timing and anthocyanin controls.

## Share a tree or connect an AI

Change a tree in Tree Studio and it is yours: choose **Add to library**, give it a name, put yours under it and pass one human check. It appears in the community library at once, with a link that opens it on any device. An AI client can prepare the tree and fill in the form; the check stays with you. It is then free for anyone to use for anything, without naming you (CC0 1.0). The library also opens trees from earlier releases, unless they used the retired trunk lobes or twist.

Connect your own AI to Studio and ask it for a tree by name, such as "make me a hemlock": it takes shape in your tab in a few minutes, look by look, on a computer with WebGPU. You can stop it, go back to any look or take over, and nothing is published until you do it.

An AI client connected through Studio's MCP session can also explore as you do: `find_new_tree`, `more_like_this`, `go_further_out`, and `claim_tree` once you have named one. To fit a species it calls `search_parameters` to find the rows that match a few words, and `get_parameters` to page through rows filtered by path, group or meaning. `check_tree` has a model that did not make the tree, real or imaginary, say where it differs, and names the parameters worth moving or what the engine cannot do yet.

## Light and bark

In Tree Studio, choose **Backlight** or **Low sun** and look toward the sun through the crown. Under **Scene → Volumetric sunlight**, adjust fog density, height and forward scattering. Daylight and Overcast skip the volume pass. In Landscape, compare Warm sun and Morning Mist with Clear Noon. Both views spread bright highlights through four levels of bloom before tone mapping.

At major forks, the branch flares along the trunk and picks up its surface normal. The skirt below the limb starts with the parent's bark and blends into the limb's own bark, and the trunk's cambial ridges carry on into the bough. In Tree Studio, switch to clay to see the collar without bark shading.

Zoom in on the tips in Tree Studio or the Forest. Fine shoots follow the bend between their nodes and narrow into buds. Look for streaks along the wood, flecks of cork and broken scar rings even on smooth shoots. Some barks also have prominent lenticels. The fixed mesh export keeps its original leaf seats and ring layout.

To show several ages of peeling bark in Tree Studio, start with Silver Birch. In Bark, set the fresh colour with `peelRed`, `peelGreen` and `peelBlue`, then choose the early and late peel colours. Raise `barkShedding` from zero to reveal the transition to mature bark. With `peelCurl` at 1, try `plateStretch` at 0 for horizontal strips, 3 for patches or 16 for upright ribbons. `plateEdgeLift` controls the lip and its shadow. Use nonzero ridge and plate cell scales. Sheets narrow on medium branches and normally fade into shoot skin as the radius drops from 22 to 6 mm.

For fibrous shrub bark, try `matureRadius` at 0.004 m, `plateCellScale` at 0.005 m and `plateStretch` at 16. Peeling reaches full strength on a 4 mm radius cane and disappears at 1.5 mm. A zero `matureRadius` or a value of at least 0.022 m keeps the usual 6–22 mm fade.

## Crowns, shoots and roots

`/traits/form/basitony` releases buds at the root collar and grows them on as further trunks, so a single seed grows a multi-stem clump such as hazel, river birch or a coppiced olive. Raise `/traits/form/basalStoolSpread` alongside basitony to let new canes take root across the crown. At 1 each cane bears its own weight at soil level. At 0 the existing clump keeps its shared trunk collar. `/traits/form/crownArrest` stops the leader near its release height and spreads the summit into radiating boughs, which gives the flat-topped crowns of baobab, umbrella acacia and stone pine.

For low shrubs, `/traits/form/heightScale` accepts values down to 0.25 m. This controls hydraulic resistance, so a plant can grow past that height. Raise `basalBudRelease` to shorten the first shoot of each renewal cane and encourage early side branches. Raise `basalDecumbency` to let those shoots start outward, then adjust `tropism` to guide them upward. Both new parameters default to zero.

On a branching tree with `/canopy/rosetteFronds`, raise `/canopy/branchRosette` from zero toward one to let vigorous branch tips bear crowns and dead-leaf skirts. Retained leaf bases follow the same tips even when living fronds are absent. The branches grow as before.

To grow a twice-divided leaf, set `/canopy/leafletCount` to at least 2 and `/canopy/rachisLength` above zero. Raise `/canopy/pinnaContinuation` from 0 to 1. Each leaflet narrows along its midrib and carries two ranks of smaller blades called pinnules. Try the [compound leaf settings](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#compound-leaves) in Tree Studio.

To grow a fan palm's leaf, one pleated blade split into fingers toward its edge, gather the leaflets with `/canopy/leafletFanSpread` and raise `/canopy/leafletJoin` from 0: at 0.5 the segments stay joined for half their length ([joined segments](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#joined-segments)).

Increase `/traits/roots/adventitiousRooting` from zero to let roots start on trunks and branches. Higher `aerialPersistence` lets them emerge farther above the soil and on spreading limbs. Raise `rootGravitropism` for hanging curtains or lower it for outward arches. Young roots stay thin until they reach the ground, then thicken into props. The three settings work even when the surface root plate is zero.

On thick wood, `/surface/cambialFluting` raises ridges that follow the tree’s own scaffold branches. Look near the root collar for strands that share a buttress, then separate and fade above different forks. `/surface/spiralGrain` bends those routes between their endpoints.

Water-storing trees use `/traits/wood/storageParenchyma` to swell the bole and raise shoulders where branches emerge. `/traits/wood/storageFocus` carries that response into the boughs. Shed branches leave callus on the surviving stem. Along each hydraulic path, the stored tissue builds an amphora profile: a broad lower bole that narrows below the primary arms. Where an old bough loses terminal vigour, it turns at a blunt knuckle and puts out a tuft of fine subterminal shoots. Mature storage boles also grow burls of different sizes, and folds form under heavily loaded limbs. At zero storage, every shipped preset grows byte for byte as before. See the [wood sweep](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md) for how the geometry reaches each renderer.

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

## Flowers and fruit

In Tree Studio, start with Yoshino Cherry, raise **Fruit set** and move **Season advance** from 0 to 0.55 to watch the petals fade and the ovaries swell and ripen. Increase **Old wood flowering** to let surviving buds on older stems and branches flower. Fruit load bends stalks. The shared renderer shades the ripening skin with sun-facing blush, mottling, fine pores and darker poles. Colour and cuticle roughness set the ripe finish. These controls also work on promoted detail trees in Forest. The legacy FFI and GLB export formats omit the new development attributes.

To flower a natural tree, set `/bloom/flowering` between 0 and 1. Cherries flower along their young shoots instead of at the tips: raise `/bloom/lateralFlowering` to open the side buds there, as Yoshino cherry does. With supernatural effects enabled, an explicit flowering age value takes precedence, even at zero. Raise `/bloom/axillaryShare` to move flowering from the tips into distal leaf axils. The stalks rise above the leaf blade and paired flowers fan apart. For rosemary-like clusters, raise `/canopy/oppositeLeaves`, keep the rachis short and use two or three florets per cluster. All of these flowering parameters default to zero. A palm flowers from the axils of its fronds: raise `/bloom/flowering` and `/bloom/axillaryShare`, set with `/bloom/axilDelay` how old a frond is by then, and give the cluster its length with `/bloom/rachis` and its bare stalk with `/bloom/peduncle`.

A flower's stalk has a thickness of its own, `/bloom/pedicelWidth`, and widens under the petals into the cup they stand on. Stalk and cup have colours of their own under `/material/stalk*` and `/material/cup*`; `/material/stalkShare` moves them there from the shoot's colour, and both keep it while the fruit hangs. Raise `/bloom/pedicelVariation` for stalks of different lengths in one cluster, and `/bloom/spreadVariation` to turn a flat wheel of flowers into a loose umbel whose blossoms lean clear of one another. Raise `/bloom/stalkBranching` to fork the stalks into smaller ones, as rowan, elder and mango do; the cluster keeps its number of flowers, and those on one stalk draw together. Each petal is one smooth curved surface, drawn with more triangles the closer the camera comes.

Under `/bloom`, increase `corollaFusion` to grow a common tube beneath the lobes. Raise `bilateralSymmetry` to lift the upper petals and spread the lower ones. `lowerLipScale` emphasises or shortens the lower lip as symmetry increases. All three default to zero.

Studio and close Forest views shade petals with fine radiating veins, a softer wash of colour around the flower’s eye and a velvety sheen. The shader uses each floret’s seed and the petal’s direction, fading fine detail as the blossom recedes. [Flower output and shading](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.2-flowers.md) describes the data these views share.

## Bark and leaf materials

Studio, the WebGPU forest and Unreal foliage share two seeded material controls. `leafFormVariation` varies blade proportions, sweep and folding. `leafChromaVariation` varies pigments with maturation and exposure to open sky. Both range from 0 to 1. Set both to zero to keep the original form and pigment laws. They reuse the existing instance seed and add no instance data or draw calls. Each shared template vertex carries one four-component local frame. A needle’s axis distinguishes its growth and colour from its neighbours on the same shoot.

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

## A walk between species

https://github.com/user-attachments/assets/47c668ef-1174-4dfc-9d89-cf11f4834613

Every frame grown live by the engine, in one 35-second shot: a beech grows from seed to 40, then walks through species space at that age to a Norway spruce, a silver birch, an Oregon white oak and a date palm; the palm shrinks back to a seedling, crosses to the Laurelin, which grows to 80 and walks to Telperion. The corner map is species space on its first two principal components, which hold 64.4 % of the variance, and the dot is where the tree stands in it. Where the player does not show, the still opens the film: [![The oak at 40, a still from the film](https://github.com/user-attachments/assets/3b654cc5-e7c4-44c4-b32f-c46007fd703f)](https://github.com/user-attachments/assets/47c668ef-1174-4dfc-9d89-cf11f4834613)
