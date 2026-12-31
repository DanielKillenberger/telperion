# Changelog

## Unreleased
- The README shows trees grown by this version. Both release paths now run its three.js examples before publishing.

### Leaves keep their size

**A tree no longer carries many small leaves among its large ones.** A branch with leaf for two and a half used to bear three small ones. Now it bears two or three of the full size, by chance. You change no code.

- **Trees have fewer and larger leaves, and as much leaf as before:** a fifth fewer on a teak, about an eighth fewer on a Japanese maple, a rubber tree or a lime, a fifteenth fewer on an oak, and hardly any fewer on a spruce or a pine.
- **A branch with very little leaf may stand bare.**
- **An evergreen's leaves no longer all change size at once when its buds open.** New ones grow in and old ones go bit by bit.
- **A tree with flowers or fruit in the axils of its leaves has a few less of them,** as it has fewer leaves.

### A twig shows its joints, and its leaves stand at them

You change no code. The same seed grows the same wood; its leaves stand a few millimetres to a centimetre from where they stood, and a saved tree's do too.

- **A leaf, a pair of leaves and a flower in a leaf's axil stand at a joint of their shoot.** They used to stand anywhere between two, and the swellings drawn on the twig had nothing to do with them. A joint takes two leaves more than its species' arrangement sets there; where a twig bears more than that, the rest stand between joints as before.
- **Up close each joint shows a leaf scar.** Joints lie close at the foot and at the end of a year's growth and farthest apart in the middle, and a narrow group of rings marks where one year ended and the next began. Scars fade as the wood thickens and are gone at 18 mm across, the rings between years at 36 mm.
- **`/skeleton/twigs/twig/internodeLength` now sets how far apart joints lie** on broad-leaved trees as well. The birch's is 2 cm and the Japanese maple's 3 cm, from published measurements; the oak's and the willow's 2 cm are fitted by eye.
- Needles, fronds and cacti stay as they were.

### Far fewer leaves hide in each other on a crowded twig

**Where a twig bears more leaves than it has room for, they now spread along it and round it.** Up to 93 leaves of a weeping willow stood in one place; now it is five at most. You change no code, and a tree has as many leaves of the same size as before.

- **You see it from close by,** most on willows: leaves are spread along a twig that ended in a fan.
- **Leaves face a little differently on every tree whose twigs have joints.** From 25 m the crown looks the same.

## 0.8.0

30 Dec 2026 · Against 0.7.0. The npm package, and the plugin for Unreal on Linux.

**In three.js a cut tree falls stem by stem, an Unreal level opens at once and shows its fruit, and trees can bear cones, thorns, prickles, winged fruit and dead limbs.** Three things to look at before you update. `tree.cut` in three.js returns a list. A tree you kept as JSON goes through `engine.open`, or an oak gets the wrong leaf without a word. In Unreal, code that uses a tree right after `BeginPlay` has to wait for it, and a flower material of your own reads `FruitClock` in place of `SeasonFlowerParams`. The same seed grows a slightly different tree, a saved one too. [Coming from 0.7.0](docs/migration-0.8.0.md) has the steps.

### What you must change

Each of these asks something of some projects, and says of which.

#### In three.js each stem a cut lets go of falls by itself

**If you call `tree.cut` in three.js, change that line**: it now returns a list. [What to change](docs/migration-0.8.0.md).

```ts
// before
const piece = await tree.cut(region, "chainsaw");
if (piece) scene.attach(piece);
// after
for (const piece of await tree.cut(region, "chainsaw")) scene.attach(piece);
```

- **Limbs beside the trunk no longer fall as one stiff body with it.** A level cut through a birch gives one piece for the trunk and one for each limb nothing joins to it, heaviest first, each with its weight and its middle.
- **Twigs too light for a body fall and lie down by themselves.** They come in one last piece; call its `fall(seconds)` in every frame. Below which weight a stem counts as light is an option, 1 kg unless you say otherwise.
- **A felled oak costs about twice the draw calls of a whole one.** At 60 years, sawn into 13 pieces and 81 twigs, it goes from 72 to 141, shadows included.
- **`WebGPURenderer` no longer hands a tree's wood to the graphics card again at a cut**, which took one long frame for a large tree.
- **In WebGPU the face on the other side of a cut is no longer lit inside out.** Stump and piece now each show the tool's marks from their own side.
- If you copy the files of `dist` by hand, two are new: `three-cut-glsl.js` and `three-cut-wgsl.js`. A page fetches the one it draws with.

#### Trees you saved go through `engine.open`

**If you give a tree kept as JSON straight to `build`, put `engine.open` before it.** `build` still takes a whole tree saved with 0.7.0, and says nothing, but a leaf with lobes comes out wrong: an oak's lobes are pointed instead of round, and it bears 16 % more leaves. `open` keeps the leaf. A Japanese maple and a weeping willow differ too, by 1 %; the other eight trees of the package come out the same either way. [What to change](docs/migration-0.8.0.md#trees-you-saved).

- **The TypeScript type `Family` asks for 27 new numbers**, so an object you wrote out in full no longer compiles. Start from `presetById` or `engine.open`.

#### The steps of a tree give each leaf a key

**If you read `TreeOutput.steps` yourself, rename one field**: `foliage.placements` of a step is now `foliage.keys`. `buildThreeSteps` and `ThreeForest` read it for you, but not from steps you stored with 0.7.0: build those again. [What to change](docs/migration-0.8.0.md#if-you-read-or-store-the-steps-of-a-tree-yourself).

- **For a leaf it now holds a lasting key**, by which its colour stays the same as the tree grows. [Why](#a-leaf-keeps-its-colour-for-life).
- **New: `leafKey(leafWords(leaves, i))`** is that key, one of 1,024. Many leaves share one, so never look a leaf up by it.

#### Play starts at once in Unreal

**A level with trees no longer stands still while they are made.** This is for the Unreal plugin. It changes no tree.

- **Each tree appears when it is ready**, the one nearest the player first.
- **A game that reads a tree right after `BeginPlay` has to wait for it.** Ask `IsTreeReady`, or bind the new event `OnTreeReady`, which also says when a tree cannot be made. [What to change](docs/migration-0.8.0.md).
- **A species is baked on the worker every time.** Until now a second Play in the editor baked it on the game thread, once the first Play's trees were gone.
- **New in C: `telperion_start_threads(count)`** sets how many threads bake and cut. Until now it was one for every core of the computer, and a game that ran meanwhile had to wait for one. The plugin starts as many as Unreal has background workers, two fewer than the computer has threads, or one fewer without hyperthreading, and they give way to the game.

#### Trees in Unreal bear their fruit

**Cherries, coconuts, pods and cones now show in Unreal in the season they show in the browser.** This is for the Unreal plugin. Until now it drew the flowers alone. **You change something only if your flowers have a material of your own that reads the season or the length of the stalks.**

- **Fruit grows, ripens and falls as you move the season**, and its stalk bends under it. A cut or fallen piece keeps its fruit.
- **Cones hang closed and green, open when they are ripe**, and stay for as many years as the family says. A family states its cones' colour with `/material/fruitRed`, `fruitGreen` and `fruitBlue`; the default is a cherry's red.
- **On a tree that flowers all year, each cluster flowers in its own month.**
- **A tree that bears fruit takes 80 bytes of the card's memory a flower.** One without takes 16 KB.
- **A flower material of your own shows petals alone**, as before. If it read `SeasonFlowerParams`, read `FruitClock` instead: that parameter is gone. Custom float 6 means something else on a tree that bears fruit. [What to change](docs/migration-0.8.0.md).
- **New in C: `telperion_mesh_fruit`** hands out what a renderer needs to draw a tree's flowers and fruit through the year.

#### Fruit, twigs and needles stay on the tree through the winter

**You change code only if you draw autumn or winter through the C interface.** Every named tree at a whole age looks the same, but for the Yoshino cherry: its birthday is in spring. Twigs moved by a few hundredths of a millimetre, and on some trees a few leaves came or went.

- **What stands on 31 December stands on 1 January.** Until now a spruce lost nine of ten cones that night, and a tenth of its twigs with their needles. Ripe fruit now hangs on the twig it grew on until it falls.
- **A year's new shoots appear when its buds open**, and not from the day after midsummer. Autumn and winter show last summer's tree. Each branch keeps last summer's twigs through spring, every one as long and as thick as it was, so a young tree no longer gets shorter when its buds open. Those it gives up go at once, about nine weeks later.
- **Bare boughs no longer rise when the leaves fall.** They stand as the leaves bent them until the next ones come.
- **Play Year in the Studio grows the tree again from its seed**, in under a second for every named tree. The one you see stays until then.
- **In C, `telperion_session_build_mesh` refuses an autumn or winter day** once the session has grown the spring after it. `telperion_session_build_seasonal_mesh` still draws it. [What to change](docs/migration-0.8.0.md).

### What looks different

You change no code for these. **Every tree with twigs differs a little, because they do.** Beyond that, conifers whose leaves overlap are fuller, the European beech has a plainer leaf, and palms stand turned about their trunk. [Tree by tree](docs/migration-0.8.0.md#what-looks-different).

#### Twigs of one branch differ in strength

The same seed grows a slightly different tree, a saved one too.

- **A branch bears a few long, stout shoots among many short, thin ones**, and their ends are not all one width. All used to be nearly alike. Strength follows the light a shoot grows into, its place on its branch and its own draw. One that stands upright or grows out beyond the crown strays little from its species' length, so trees stay about as tall and as wide as they were, young ones too.
- **A tree carries the same leaf area on about as much wood**, within 5 % of what it had. The Japanese maple has 5 to 7 % more leaves and the weeping willow 7 to 8 %, each a little smaller.
- **A twig whose foot only grazes a cut stays**, on the tree you see and on the one grown again. The live cut took it and the regrown tree had it back.
- **A slim tree keeps its breadth from afar.** In a forest a distant Italian cypress was drawn up to a third too narrow in the middle and too wide at its tip, so its bark showed through. Leaf groups are now sized height by height.
- **A tree fills up evenly as you walk up to it in a forest.** Most of the change used to come in the first tenth of the way; a birch's largest step falls from 22 % of the picture to 15 %.
- **Line of sight allows for leaves that crowd.** `telperion/sight` took the leaves in each cell of its grid as spread evenly, and so hid a little too much. Behind a birch at half its height the mean error falls from 0.070 to 0.064. Making a sight object takes 0.05 to 0.1 s longer for most trees, once a model, and less time than before for a palm; a question takes as long as before.

#### Conifers with overlapping leaves close their crowns

**Yews, sequoias, cypresses and cedars grow a fuller crown.** Their leaves lie over one another on the shoot. The tree counted every one in full, took its crown for closed and was drawn too thin. `fineShootLeafM2` now says what a shoot's leaves cover, and as many are drawn as cover it.

- **This changes no tree's wood.** Saved trees and links still open.
- **A tree you saved or shared may look fuller than it did,** conifers above all: a hinoki bears about three times the leaf. No number in it changed.
- **More leaf is drawn where leaves overlap:** three times as much on a hinoki or a red cedar, twice on a giant sequoia, a third more on a rubber tree, two fifths more on an umbrella thorn, a tenth more on a Scots pine, under 4 % on a broadleaf whose leaves lie apart.
- **A full crown costs more to draw** than an open one.

#### A beech leaf stands alone

**The European beech no longer has three small blades at the foot of every leaf**, which made the leaf look lobed. A beech you saved keeps them: set its `/canopy/axillaryFlush` to 0 to be rid of them.

#### A leaf keeps its colour for life

**Leaves no longer change colour as a tree grows or goes through its year.** Until now practically every leaf of a birch or an oak took another shade whenever the tree gained or lost some.

- **It holds in the Studio, in a forest and in three.js.** Which leaves are left out from afar stays the same as well. Unreal is unchanged.
- **Each leaf has another shade, bend and mirroring than before**, once. The range of colours is the same.
- **A leaf stands up to a millimetre or so from where it stood and is up to 0.8 % larger or smaller**, for its number is kept in the bits it already had. A tree takes no more memory, but for a moment while one is made ready to be cut.
- **A palm you cut within its crown loses all its fronds**, the ones that hang below the cut too.

#### A lobed leaf has its own veins, gaps and tips

The London plane in Tree Studio's tree maker is the only named tree this changes: its leaf is fitted anew. The oak, the maple and the willow keep their leaves when you open them with [`engine.open`](#trees-you-saved-go-through-engineopen).

- **A palmate leaf has as many main veins as its species**: `mainVeins`, 1 to 11, under `/element`. It was always seven.
- **`lobeDepth` cuts between those veins too**: at 0 the blade is whole, as a redbud's, at 1 it is separate rays, as a Japanese maple's.
- **Lobes end pointed or round**: `lobeBluntness`, 0 to 1. If you write parameters by hand and use `lobeCount` with round lobes, set it to 1; at its default of 0 they are pointed, as a red oak's.
- **New: `cordation`** grows the blade back past the end of its stalk, in two lobes with a notch between them, as a lime's or a redbud's: the share of the blade's length behind the stalk, 0 to 0.3. From 0.03 on it also takes away the round knob a palmate leaf has at its stalk. A pointed base grows broad with it. At 0, where every shipped tree stands, no leaf changes.
- **New: `acumination`** runs the blade's tip out into a narrow drip tip, as a lime's, a birch's or a sacred fig's: the share of the blade's length the tip takes, 0 to 0.35. It is part of `length`, so a leaf keeps its length and loses some area. A palmate leaf does not take it. At 0, where every shipped tree stands, no leaf changes.
- **A tree you saved keeps its leaf**, except one whose leaf stands between side lobes and rays: a saved London plane has the same leaf at a glance, 10 % smaller, its edge moved by 3 % of its length on average and 9 % at most, and bears about as many more leaves. A leaf with rays that is also pressed to its twig (`palmate` and `scaleAppress` both above 0), as no shipped tree has, now loses the gaps between its rays as it becomes a scale. A link you shared opens the same way.

#### Leaves in Unreal keep their outline

**A broadleaf's leaves are no longer angular from a few steps away.** This is for the Unreal plugin. The trees are the same.

- **`FoliageLodPixelError` is now 1 instead of 6.4.** It is how many pixels a coarser leaf may be off. At 6.4 a beech's leaves were diamonds from 1.6 m away, and an oak's had lost their lobes at 5 m.
- **It costs frame time**: with one beech or oak 5 m away a frame takes 9 to 13 % longer, with 16 beeches 9.6 %.
- **To have the time back, set it higher.** 3 costs less, but a beech's leaves show corners from 5 m away. 6.4 is the setting until now. A tree you saved with a value of its own keeps it.

#### Palms and tree ferns grow their fronds through the year

**A palm or a tree fern no longer changes its whole crown in one day.**

- **Fronds unfold and die one after another** when you play a year or grow a tree in. Until now a year's fronds all appeared in the same picture.
- **The crown stands still on its trunk from year to year.** It used to turn a little each spring.
- **A palm you have stands turned about its trunk** from how it stood before. Its fronds are the same.

#### A leaf seen from close by has no see-through patches

**Narrow leaves no longer let the sky through in pale squares, and the middle of a fan palm's leaf is solid.** You saw it on the Chinese windmill palm, the frangipani, the teak and the rubber tree when you stood close. From 20 metres on a crown covers what it did, to within 0.6 %. In a forest the nearest leaves can still be pale at their tips.

#### A palm's fans keep their shape from afar

Only a leaf whose leaflets are joined looks different, of the shipped trees the Chinese windmill palm's.

- **A joined leaf seen from afar no longer reaches out past itself.** Some leaves you could ask for drew triangles metres long there.
- **The windmill palm shows its fans from 150 metres away**, where it had lost them. It draws about 9,000 triangles more there.

#### Fruit no longer jumps

No named tree changes by this.

- **A fruit moves to its place a little each day.** In some clusters single fruits jumped from one quarter of an hour to the next, on trees of your own: by about 1 cm on a coconut or a hawthorn, by up to 16 cm on a fan palm whose stalks fork.
- **Fruit in a cluster stands a little differently than before.** The flowers stand where they stood.

#### Joined leaflets with teeth, lobes or a drip tip are whole

This is for a leaf you make with `leafletJoin` above 0. No named tree changes by it.

- **No gaps open between the leaflets close to the stalk.** They did where leaflets joined by less than a tenth had teeth, lobes, rays or a drip tip.
- **A leaflet no longer pinches to a point halfway up its tip.** It did where leaflets were joined by about 0.4 or more. Such leaves run out a little wider or narrower than before, also without a drip tip.

#### Cuts hold on many more trees

**A cut tree that is grown again now keeps its ends, its twigs and its rings on the trees we asked, 24 seeds of each kind.** The tests had asked one or a few trees and missed faults that ordinary trees show.

- **A sawn dead limb keeps its rings, its width and its place** when the tree is grown again.
- **A limb cut right at a fork ends in a closed face** as wide as it was drawn.
- **No shoot or twig is lost** because the saw met only the hidden foot of its limb.
- **A sawn face shows the rings of its own limb,** not those of one beside it.
- **A cut tree no longer grows millions of leaves too small to see.** A twig sawn off just past its joint bore the leaves of a whole shoot, as specks: a young birch of 8,000 leaves came to 4.4 million, in 0.7.0 as well. Such a stub now dies back. Young birches cut hard have about 1.4 % less leaf a year later than before.
- **A thorny limb ends in a point.** This alone changes a tree that was never cut.
- **Not every tree holds yet.** About one cherry in 17 cut at 2.5 m, and a birch now and then, has an end by a joint or a fork that comes out wider, thinner or turned once grown again. The open spec `a-cut-end-by-a-fork-is-as-wide-as-drawn` gives the counts and names seeds that show it.

#### Fewer shoots stick out of a sawn face

**A shoot that starts inside the trunk just under the saw is now sawn there.** It used to fall whole, and its inner end stood out of the fallen piece's face, 3.6 cm in the oak where we saw it. A shoot that starts just over the saw can still stand out a little, by its own thickness.

#### A sawn bough leaves no collider behind in Unreal

**A bough you saw off is no longer thrown aside by a collider that stayed with the stump.** It happened where a bough bends back past the height of the saw: on an old oak sawn at 4.5 m one collider stayed 3 m from the trunk, where no wood was left. This is for the Unreal plugin and for C.

- **Where a twig has grown through another limb, the two may still push apart as they separate**, by up to 65 mm on that oak, an Oregon white oak of 60 years. [What a game sees](docs/unreal-plugin.md#cut-a-tree-in-your-game).

#### A limb the saw only grazes falls when a cut tree is opened again

This is for a tree that is cut and saved: in C, Unreal and Rust. The cuts you stored stay as they are.

- **A drooping limb whose crest just touches the saw falls there, as it did on screen.** Opened again, the tree had the limb back, on one spruce with 850 of its 14,000 needles.

### What is new

You change no code. No tree of the package has any of this until you ask for it.

#### Trees bear woody cones that stay for years

No tree you have changes by this. Two new rows under `/bloom` do nothing until you set them.

- **A flower's inner petals can become a cone's scales.** `/bloom/axisGrowth`, from 0 to 1, spreads them up the fruit in a spiral. `/bloom/stamenLength` and `/bloom/stamenWidth` are a scale's size, `/bloom/open` how far it leans out when the cone opens.
- **They can stay when the petals fall.** `/bloom/persistence` is how long, in years, up to 30. A cone is green and shut, then brown, then opens. Above one year last year's cones stand on the older wood, beside this year's.
- **One set of rows makes many kinds**: a pine's, spruce's or larch's cone, an alder's, a sugar pine's of 40 cm, a tulip tree or magnolia with a flower and then a cone, and the leafy bract a hornbeam's nut hangs by.
- **`/bloom/stamenWidth` goes to 5 cm** instead of 1 cm.
- **Three.js, the Studio, line of sight and glTF files show the cones.** Three.js turns the scales on the card, with one more file of 7 KB, `three-cone.js`, fetched only for a tree with cones. A glTF file holds each cone as it stands that day, in the nearest of three openings and three colours. Unreal shows them too.
- **Keep the fruit thin inside a cone** with a low `/bloom/ovaryExpansion`: a thick one hides short scales.
- Not yet: the three points of a hornbeam's bract, which has two at most, and purple young cones. An open pine cone is a little hollow at its foot.

#### Fruit grows wings and long pods, and flowers can be double

Nine new rows under `/bloom` do nothing until you set them.

- **A fruit can grow a wing**, at its tip as an ash's, on one side, on two or all round as an elm's (`wing`, `wingAt`, `wingSpread`, `wingAsymmetry`), and be flat (`ovaryFlattening`).
- **An ovary can grow in two parts** that lean apart (`carpels`, `carpelSpread`): with a wing each, a maple's keys.
- **A fruit can grow long** into a pod (`ovaryElongation`).
- **A flower can be double**: `petalody` is the share of its stamens that have grown into petals.
- **A wing lets no light through yet**, so it looks dark against the sun.

#### A palm flowers and fruits among its fronds

No shipped tree changes by this. A palm you saved with both `flowering` and `axillaryShare` raised now bears clusters, and a saved cluster with a `rachis` and fruit bends by a new law.

- **A palm bears clusters in the axils of its fronds.** Until now a tree with a crown of fronds flowered nowhere, whatever its rows said. Raise `/bloom/flowering` and `/bloom/axillaryShare`, and each frond's axil may bear one cluster: flowers, then fruit. How many hang at once follows from the fronds the palm makes. A coconut carries clusters of every age all year, a date palm one crop.
- **Two new rows.** `/bloom/axilDelay` is how old a frond is when its axil may flower, as a share of a frond's life. `/bloom/peduncle` is how much of a cluster's stalk is bare, on any tree.
- **Clusters may be as long as a fan palm's**: `/bloom/rachis` goes to 5 m, `/bloom/pedicel` to 2 m.
- **A thick stalk arches under its fruit** where a thin one hangs. This moves only a cluster that has both a `rachis` and fruit; no preset does.
- **Unreal shows a palm's flowers and its fruit.**
- Still missing: the crownshaft, the green sheath a royal palm's clusters hang under.

#### Shoots can harden into thorns

- **New: `/traits/form/shootHardening`**, from 0 to 1, says how readily a young shoot's tip dies back into a thorn, as a blackthorn's do. The shoot stops short and its end is bare wood that comes to a point. Short shoots harden first; at 1 every shoot does, and every limb runs out in a thorn until its bud grows on.
- **New: `/traits/form/thornLength`** is how long such a thorn grows, in metres, 0.02 unless you say so.
- **It costs little.** The thorns are the shoots' own wood: on a blackthorn of 15 years the wood takes at most 1 % more memory on the graphics card and the tree at most 8 % more in main memory. Its leaves are up to 24 % more and smaller, since the same leaf area stands on shorter twigs.

#### Trunks and canes can bear prickles

- **New: `/traits/form/prickleDensity`** is how many cones of cork a square metre of young bark bears, as on a kapok or a silk floss tree. About 300 looks like a lightly armed silk floss trunk, 500 to 800 like a heavily armed one.
- **`prickleLength`, `prickleHook` and `prickleLife`** beside it say how far an old one stands out in metres, how far their points bend back, and how many years one lasts. Each keeps growing while it lives, so large ones stand among small ones.
- **They age with the bark.** As a trunk widens, its prickles move apart and new ones grow on the new bark between them. In the end they wear down and drop, so an old trunk is nearly bare while its young limbs are still armed.
- **New: `prickleEarly`**, from 0 to 1, puts them on young shoots too, as on a dog rose or a blackberry. At 1 they come with the shoot, are full grown in its first season, and older bark brings no more. A cane 7 mm thick with 100 to a metre takes a `prickleDensity` of about 4,500.
- **On thin wood a prickle is narrow**, so that its foot is no wider than the cane, and it grows to three times the cane's radius at the most.
- **Studio, three.js and glTF files carry them.** In three.js they are one more instanced mesh, named `prickles`; `tree.cut` and the wind take them along. A stored tree output has none until you build it again.
- **Unreal does not draw them yet.**

#### Old trees may keep their dead limbs

- **One new row, `/traits/form/deadWoodYearsPerCm`: how long a dead limb stands, by its thickness.** At 4, a limb 5 cm thick stands 20 years. Its thin ends go first, so a long limb shortens to a stub before it falls. At 0, the default, a limb is gone the year it dies, as before. The living tree is the same at every value.
- **A saw takes dead limbs too**, and a tree that is saved or handed to another worker keeps them.
- Still missing: dead limbs have the bark colour of living ones and sway like them. The top of a tree never dies.

#### Neighbours can be taller

- **New: `/traits/form/neighbourHeight`** is how tall the wood stands that `neighbourCloseness` puts round a tree, as a share of the tree's own height. It was always half; that is the default. At 0.6 or 0.7 a forest tree gets a longer bare trunk, shorter limbs and a narrower crown. The beech starves from about 0.85 up.
- **It does nothing where `neighbourCloseness` is 0**: a tree alone has no neighbours.
- In the Studio it is "Height of the neighbours", under Trunk.

#### Cedars, cypresses, sugi and giant sequoias bear forked shoots

No shipped tree changes by this; only trees of your own with `scaleAppress` above 0 change.

- **A shoot whose leaves are pressed to it forks into thin cords**, each clothed to its tip: in one plane as a red cedar's (`sprayFlatten` 1) or all round as a sugi's (0). Leaves too long for it, as a monkey puzzle's, leave the shoot whole.
- **Scales in pairs keep their fan.** `oppositeLeaves` used to close it.
- **The number of scales follows from their length**, so a shoot of 3 mm scales draws about 9,000 triangles close up. A 40-year hinoki took 18 ms a frame from 6 m in our measurement, a Norway spruce 19.
- **`sideBudBreak` says how readily such a shoot's side buds open**, new under `/canopy`, 0 to 1. At 1, the default, it opens all its branches; at 0.15 it is a few long ropes, as a sugi's. The buds near the tip open first.

#### Joined leaflets can have a heart-shaped base

This is for a leaf you make with both `leafletJoin` and `cordation` above 0. No shipped tree has one, and no tree you have saved without the two together changes near by.

- **Each leaflet stands on its stalk by its notch, joined or not.** Joined ones stood on the bottom of their lobes, so the leaf jumped by up to 0.3 of a leaflet's length as the join began.
- **The leaflets grow together from the notch on.** The lobes behind the stalk stay free, so a join shorter than the notch joins nothing.

#### A Rust program can have the tree itself

This is for Rust.

- **New: `GrowthSession::tree(at)`** returns the `Tree` that `drawn(at)` builds its meshes from, its cuts among them, for a program that draws its own bark and leaves. It builds none of the tree's meshes, so it is quick. [From Rust](docs/native-entry.md#rust).
- **The check that classifies the generator's limits reads paths on Windows**, where it failed for every file.

### What it costs

#### The engine's file is about as large as before

`telperion.wasm` has 1.97 MB where 0.7.0 had 1.99, with all that is new in it. As a gzip download it is 6 % larger, 863 KB for 817.

#### Flowers and fruit in Unreal cost less, and still much

**A cherry in bloom or in fruit draws faster from a distance.** This is for the Unreal plugin. You change no code. In still pictures we see no difference; as you walk or the wind blows, the crown flickers 0.2 to 0.4 % more, too little to see. **It is not yet fast**, and the next version goes on with it.

- **Nine Yoshino cherries of 40 years, seen from 40 m, take 72 ms a frame in bloom, where they took 111, and 50 ms in fruit, where they took 109.** Without flowers and fruit they take 14 ms. This is at 1920 x 1080 on an RTX 3080. From 15 m it is 74 ms for 100 in bloom, and 53 for 101 in fruit.
- **A flower far away is drawn with half the corners**, whatever species it is on, unless its petals are grown together.
- **A tree in fruit draws no petals until it flowers again.** When several trees change over at once, they do it one a frame.

#### Known in Unreal: an oak's shadow in autumn

**At one moment of autumn the ray-traced shadow of an Oregon white oak is a little thinner than its crown**, 38 % of it where 45 % of the leaves still hang. One of the plugin's own checks fails by it. The other species it looks at pass.

#### Known in Unreal: trees in full bloom can fill the graphics card's memory

**Walking towards several trees in full bloom can fill the graphics card's memory for a moment.** The game does not break off, but single frames stall. The memory comes back when nothing in view changes any more. We measured nine cherries of 40 years in a packaged game on a 10 GB card under Linux: the game held up to 7.0 GB, and the longest frame took 0.8 s. The cause is a list that Unreal makes for its shadows. We have not measured Windows or earlier versions.

If your game meets this, set these two console variables. With them the same walk held at most 3.9 GB:

- `r.Shadow.Virtual.NonNanite.MaxCulledInstanceAllocationSize=16777216`
- `r.Shadow.Virtual.NonNanite.CulledInstanceAllocationFactor=4`

They hold for the whole game. Unreal logs one error about them in a development build, and in a much larger scene shadows could go missing. The next version is to do without them.

### Not in the npm package

This is Tree Studio, the landscape page and the renderer they share.

#### Sawn wood in the forest shows its inside

**A stump or a limb you sawed now ends in a flat face of light wood in the forest view of Telperion's own renderer.** Until now its bark was drawn together to a point.

- **The face lies as the saw went**, however the limb leans, on every limb from a centimetre across. It has even rings; the marks of the saw and the true width of each year show in Tree Studio alone.
- **Wood and rim have the species' own colours**, the ones Tree Studio shows, on a tree the forest fells as well.
- **A limb the wind broke keeps the end it had.**
- **The simpler models for far views end on the saw's plane too**, here and in the ones other engines get. They ended square to the limb.

#### Trees fill in as you walk to them in the landscape page

**A tree some 40 metres ahead no longer gains its twigs and small leaves all at once.** They come in over the last 30 % of the way there. No tree changes.

- **While 16 trees or fewer are near, each shows what it did.** In a dense stand the trees from about 30 metres on now show less of their finest twigs than before.
- **Detail takes 0.6 seconds to come in on every machine.** It went by the number of pictures before, so it was quicker on a faster screen.

#### Trees show their detail sooner as you come near in the landscape page

Every tree looks the same.

- **A tree's full detail is ready sooner.** The page keeps some fifty numbers for each tree from when it was planted, 0.4 MB for 1,024 trees, and no longer works them out again.
- **For a page of your own on `WebTreeWorker`:** `takeWidths()` after `packTree` or `growPacked` gives these numbers, and `refineHero(id, widths)` takes them. Without them it works as before.

#### A growing forest takes less memory on the graphics card

- **The landscape page needs about 4.9 GiB at most to plant its 1,024 trees, where it needed 6.0.** This is on the graphics card, measured on a Mac. Room that young trees outgrow is given back while the forest grows, and packing it at the end no longer holds it twice. At rest it takes about as much as before, 4.0 to 4.3 GiB.

#### Shadows seen from close by have no squares

This is for a single tree in Telperion's own renderer; a forest looks as before and takes as long.

- **The shadow of a thin twig on a trunk no longer breaks into dark squares**, and no small bright rectangles stand in the soft shadow of leaves. A twig thinner than a texel of the shadow map still throws a dotted shadow.
- **A close view takes a little longer.** On an RTX 3080 at 1600 x 1600 an ordinary tree in leaf takes 0.25 ms more with the trunk 1.5 m away and 0.35 ms more from half the distance that shows it whole. The whole tree takes as long as before.

#### Tree Studio lets you draw the wind

**Slide from still air to a strong wind, or draw the wind of the next six seconds and play the stroke again.** One button sends a single gust, and the sheet shows the last two seconds as well. **Hide controls** now works on a desktop as on a phone.

#### The tree maker reads a tree more as an eye does

- **It measures the crown by its body**, not by one bough that juts out, and asks whose wood to take.
- **The lowest limbs of a fitted tree open further.** They were held too steep. The two best tries of a round are grown from four more seeds before one is kept.
- **A fitted conifer keeps its one leader**, and no side of a green leaf turns pink.

#### You can report an offensive tree name

Open a tree that somebody added or claimed, and choose the report under **Tree actions**. You can add a reason. A report changes and hides nothing by itself, and does not say who sent it. So that nobody sends too many, a scrambled trace of the sender's address is kept apart from it for a while.

## 0.7.0

29 Dec 2026 · Against 0.6.2. The npm package.

**A saved tree opens with one call, no two trunks carry the same bark marks, and spruces are as full as in the open.** If you keep trees as JSON, pass them through `engine.open` before `build`, which now refuses five old names: two of bark, two of the clear trunk and `limbLift`. In npm the rest of most games' code stays as it is; C and Unreal change more. The same seed grows a different tree of the same character, a saved one too. [Coming from 0.6.x](docs/migration-0.7.0.md) has the steps, for C and Unreal too.

### A leaf counts for what its outline covers

- **How finely a leaf is drawn no longer changes how many leaves a tree carries.** A leaf's area comes from its outline, with its lobes and teeth cut away, and not from its mesh. `axialSegments` and `crossSegments` now set detail alone.
- **Every tree but the date palm carries another number of leaves**, and none another skeleton. The Japanese maple has 80 % more and a fuller crown; the birch 11 % and the oak 9 % more. That is before the next entry, which draws the leaf that was missing.

### Every leaf a tree grows is drawn

You change no code, and **trees look different, many conifers much fuller**. The wood barely changes.

- **No leaf goes missing.** A tree's leaves shaded it and cost it sugar, yet those that found no room on a twig were not drawn. A dawn redwood of 30 years showed a tenth of its needles, a Japanese larch a sixth, a weeping willow two thirds. Every tree now shows its leaf, all but what its parameters leave out on purpose.
- **Norway spruce and Scots pine have finer needles**, 1.5 mm wide as on a real tree. A saved family keeps its own; set `/element/width` to 0.0015 if a saved spruce looks thin.
- **Far steps cost about the same.** A tree drawn whole, leaf by leaf, has more shoots: a Norway spruce of 40 years half as many again.

### A far tree is as bright as the near one

You change no code, unless yours reads `aAlong` in the steps: [its layout changed](docs/migration-0.7.0.md#if-you-draw-the-arrays-yourself). No tree grows differently. This is for `buildThreeSteps` and `ThreeForest`.

- **A conifer far away no longer goes dark against the sun.** Its steps let through less than half of the sun that the tree does. They now let through as much, and take the shine, the tint and the round needles of the leaf up close. What is still off is [listed](packages/three/README.md#limits-of-distant-trees): with the sun behind you an old spruce is still too bright from 800 m on.
- **Drawing them takes the same triangles and a little more time.** In a view of 3,788 spruces drawn as steps the colour pass takes 0.08 to 0.17 ms longer on an RTX 3080, and the steps of a spruce are some 9 % larger in memory.
- **Making the steps of a tree takes about twice as long as in 0.6.2**, with all that changed for them in this release: on a Mac 0.5 s for an oak of 40 years where it took 0.24, and 0.95 s for a spruce of 30 years, which has two and a half times the leaves, where it took 0.38.
- **`output.steps.leaf`**, of the new type `FarLeaf`, holds what a leaf shows from afar. Steps you stored with 0.6.2 lack it and are drawn as before.

### A cherry in flower keeps its colour as you step back

You change no code. This is for a single tree in Studio, and for the trees near you in a forest there, which draw the full flower.

- **Far flowers keep the dark red cup under their petals.** It was left out from about 5 m on, so against a low sun a cherry's flowers were up to 8.5 % brighter from afar than up close. They are now at most 6.3 % brighter in the steps between; a flower under four pixels across, from about 13 m on, is still a flat patch of petal colour without a cup.
- **Close by, drawing it takes longer**: 18.4 ms where it took 14.0 at 6 m from a tree with 135,000 flowers, 9.9 for 8.9 at 10 m, and the same from 12 m on (1080p, M3 Max).

### Bark breaks into plates and flakes, never into level bands

- **Cross cracks no longer run round a trunk at one height.** Each column of plates breaks at heights of its own, so a hemlock, a pine or an oak shows no rows, near or from across a path. Every furrowed bark changes; its colours and parameters stay, but for the Scots pine's, which the next entry draws anew.
- **Bark that does not curl can shed.** `barkShedding` lets go of whole flakes, each in a year of its own: rounded patches with sharp edges, the oldest the darkest, as on a London plane. It replaces `exfoliation`, which showed nothing where `peelCurl` was 0. `peelCurl` now only says how far an edge lifts and whether the skin comes off as paper.
- **`engine.open` reads a tree with the old name and keeps its look**, but for one that curls less than 0.08, which no longer sheds. `build` refuses it and says what to state instead.

### Scots pine bark is a stack of layers

- **The pine's bark flakes and is cut by fissures.** Its faces are grey-brown scales with curved edges, some fallen lately and ochre, and a fissure cuts through the stack, so its walls show the layers' edges. The Studio, a forest, Three.js and Unreal draw it from the same rows.
- **Any bark that both sheds and furrows takes the look**, by degree: `barkShedding` above 0, `furrowStrength` above about 0.14 (or `matureFurrowStrength`, where the bark ages) and `peelCurl` under 0.08. No other shipped tree does. A trunk that fills the screen costs more to draw than the old pine's.
- **A pine you saved keeps its own bark**, which sheds nothing. Start from the preset again to get the new one.

### Unreal draws every bark as the Studio does

- **The bark of every species changes in Unreal.** Its bark material is now the Studio's own shader, so plates, flakes, fissures and strips are the same ones. A birch gets its dark oval marks and pale patches there for the first time. Fissures are still darker than in the Studio, most of all on an oak.
- **A bark material of your own stays as it is.** Code that sets parameters on the plugin's material needs [the new names](docs/migration-0.7.0.md#unreal). `telperion_mesh_bark_rows` gives their values in C.
- **Bark near the camera costs more.** A frame of a bare tree at 2560 × 1440 on an RTX 3080, seen from 0.9 m: a birch takes 15.0 ms where it took 11.7, an oak 12.7 where it took 10.6, a pine 10.6 where it took 9.6. From 8 m it is 2 to 9 % more.

### A trunk's bark no longer folds at a bend

- **No level edge crosses a stout trunk or limb.** A young shoot grows small jogs, and the thick wood round it was drawn with every one of them, so the bark folded over itself, on an English oak by up to 12 cm. Such bends are now spread as the wood thickens; shoots under 35 mm in radius keep theirs. A trunk stands up to 23 cm from where it stood and a limb up to 26, most a few centimetres or not at all.

### A fruit ripens in its species' own time

New, and no tree changes until you use it. Every fruit took about half a year to ripen, so an apple that flowers in late April hung ripe in the middle of November.

- **`bloom.fruitRipening`** says how long a fruit takes from its flower until it is ripe, and **`bloom.fruitHang`** how long it then hangs. Both are shares of the time to the next year's flower, 0.5 and 0.3 as before. A cherry can be ripe in June and a haw hang in the bare crown.

### A tree in Three.js can be cut

New, and nothing changes until you call it. A tree you never cut draws as before. The files for cutting, about 41 kB and a worker's own copy of the core, are fetched with the first cut or `prepareCut()`; what a page always loads is 1.4 kB larger.

- **`await tree.cut(planes, tool)`** parts a tree from `buildThreeTree` and hands back the piece that falls, as a `Group`. Both ends show wood, with the tree's own rings and the marks of a chainsaw, a handsaw, an axe or a break. It works with both renderers, on Three.js 0.187 and 0.188. [How to](packages/three/README.md#cutting-a-tree).
- **`tree.prepareCut()`**, called when the player takes out the saw, makes the first cut quick: a felled tree falls within 0.1 s, a crown cut takes 0.3 to 0.5 s and a large spruce's up to 2 s. It holds 25 to 290 MB until `tree.releaseCut()`.
- Trees of a `ThreeForest`, clones and fallen pieces cannot be cut.
- **The types `CutRegion`, `CutTool` and `CutPiece`** come from `telperion/three`, the first two from `telperion` as well.
- **New parameters under `material` colour the cut wood.** `sapwoodRed`, `heartwoodRed` and `bastRed`, each with its green and blue, are the outer wood, the heart and the inner bark. `latewoodDarkness`, `latewoodShare`, `ringPores`, `woodRays`, `pithRadius` and `cutBarkShare` draw the rings, the pores, the rays, the pith and the bark's edge. Nothing else reads them.
- **No gap opens between bark and wood.** On a coarse or furrowed bark, as a Scots pine's, the wood stood out over the bark in places and left dark openings at the rim. The wood now stays inside the bark. In Unreal and C the bark also breaks and splits where the tool went; it used to end in straight lines from corner to corner.

### A tree in Unreal can be cut, and its piece falls some frames later

This changes how pruning and felling behave in Unreal. A tree you never cut is drawn as before.

- **`CutTree(WorldPoint, WorldNormal, Tool)`**, in C++ and Blueprint, parts a tree along a plane; the tool is an `ETelperionCutTool`. Stump and piece show wood with the tree's own rings and the marks of a chainsaw, a handsaw, an axe or a break. [How to](docs/unreal-plugin.md#cut-a-tree-in-your-game).
- **The piece no longer exists when `PruneAtPoint` or `ApplyAxeStrike` returns.** Both still say at once whether the limb broke. The halves are made on a worker while the whole tree stays drawn, and the new event `OnPieceFell` hands the piece over when it falls. The piece comes into the scene over a few frames, so that no single one carries all of it. If you looked for the piece right after the call, move that code into the event. The game no longer stands still for two builds of the whole tree.
- **A cut lets go of every stem on its own.** A plane through a tree also goes through the limbs beside the trunk. Each stem of 1 kg or more is a piece, and `OnPieceFell` is called for each. `SmallestPieceKg` changes that weight. Lighter stems share one actor without a body, in which each falls to the ground by itself; the event `OnTwigsFell` hands it over.
- **A tree built on the worker brings its buffers to the card there too.** That goes for `StepGrowthYearAsync` and for stump and piece; the render thread stood still for the wood of a large tree. The wood also takes about a sixth less memory on the card: its triangles were stored twice.
- **A piece has its real weight and centre of mass.** Every trunk weighed 350 kg and every branch 35.
- **A felled trunk lies straight.** The ground pressed any limb of a fallen tree up to 82 degrees round, a thick trunk as well. It now bends only what hangs on the piece's own stem, and a thick bough less than a thin one. The stem itself no longer leans on the foot it lost: the hit bent a sixty-year oak's by 14 degrees, now by one.
- **The colliders of stump and piece stop at the cut**, so the piece starts free of its stump. They end round, so a ray at the very rim, within one radius of the cut, can miss.
- **`GetCuts` and `ApplyCuts`** save a tree's cuts, as a list of `FTelperionCutRecord`, and [bring the cut tree back](#a-cut-tree-stays-as-you-cut-it).
- **Copy the plugin's `Content` folder too.** It holds a new material, `M_TelperionDefaultCutWood`; `CutWoodMaterial` on the component puts your own in its place. The C++ functions `InitializeDetachedPiece` and `GetActiveWoodLocalBounds` are gone.
- **In C**, `telperion_session_cut` cuts with a tool, which `telperion_cut_tool(TELPERION_CUT_TOOL_AXE, &tool)` fills in, `telperion_mesh_cut` parts a mesh in two, `telperion_mesh_stems` parts what fell into its stems, `telperion_mesh_cut_faces` gives the wood laid bare and `telperion_mesh_mass` a piece's weight. `telperion_wind_go_on_from` lets both halves sway on from how the wind held the tree, and `telperion_wind_lies` says when the loose twigs have come to rest. `telperion_wind_pick_limb` no longer finds limbs a solver was told to leave out.

### A cut tree stays as you cut it

This is for a tree that is cut and grows on, or is saved and opened again: in C, Unreal and Rust. A tree never cut stays as it is.

- **It keeps the ends the saw showed.** Built again, a cut limb ended thinner, on a forked oak by up to 37 %, and could step a decimetre to the side. It now keeps its width and place: within 2 % on stems over 5 cm thick and within 5 % on thinner limbs, measured with stiff wood.
- **A saved cut tree opens as it was shown**, with `ApplyCuts` in Unreal and `telperion_session_cut` in C: but for a few, the same leaves stand in the same places, and sawn twigs show their wood. The cuts you stored stay as they are.
- **A tree cut in spring opens as it stood.** A pine's or a cherry's new shoot, cut while it was still growing out, came back shorter and thinner. A cut limb also drew less leaf than it kept, and a few flowers stood up to a centimetre in front of a slanted cut.
- **The limbs lift in the year after the cut.** A limb that had lost weight jumped up at once. It now rises as the tree grows its next year.
- **A tree that loses its top gets a new leader while a living tip is left.** Now and then a spruce stayed headless for good. When the new leader is cut in a later year, the next branch follows it.
- **What still differs when it is opened again.** The face of a leaning limb can lean another way, and is then longer or shorter. A tree cut when it is not in full leaf can lack up to 1 leaf in 25. A drooping limb that the saw only grazed stands again, and a palm cut below its crown loses its lowest fronds.
- **In Rust**, a crate that uses `telperion-core` without its default features asks for `cuts` to call `GrowthSession::cut`.

### Thin shoots no longer stand as dark dots

You change no code, and no tree grows differently.

- **A shoot thinner than a pixel is lit as a whole.** It took the light of its sunny or its shaded side by chance, which strewed dark dots over a crown seen from afar. It now takes the mean of both, under `WebGLRenderer` and `WebGPURenderer`. In Three.js the change is small.

### Limbs hang by what they carry, and every tree starts as a seedling

You change no code, but **every tree grows differently**, a saved one too: the same seed gives a different tree of the same character. The date palm barely changes.

- **A limb bends under its own load, year by year.** The weight each year adds, leaves included, bends the wood that is there to bear it, and the bend stays. A limb whose rings still widen lifts itself; one that starves sinks. So a Norway spruce's limbs rise at the top, lie level in the middle and hang below with their tips turned up, and no parameter says how an old limb hangs.
- **A tree starts as a real seedling.** Every tree began as a bare stem half a metre long with food for years. Now it starts 6 to 10 cm tall, and its own leaves pay for the rest. First limbs therefore start nearer the ground, on grown trees too.
- **New in `/traits/wood`:** `limbMoeShare`, `creepRatio` and `reactionStrain`. A saved tree takes a broadleaf's values; give a saved conifer 0.28 and 0.7 for the first two.
- **`/traits/form/limbLift` is gone.** `build` refuses it by name and `engine.open` drops it; `reactionStrain` does its work.
- **A young broadleaf you saved may grow a low limb into a second stem,** since its first limbs start nearer the ground. If one does, raise its `/traits/form/apicalControl`.

### A tree that stores water is ready sooner

You change no code, and every tree is the same to the byte.

- **A thick stem with many branches no longer waits for its limbs.** Where `storageParenchyma` is above 0, the limbs of a tree of 250,000 nodes took 14 s after 1.3 s of growing. They now take 0.3 s.
- **`diagnostics.timings.curveMs` says how long the limbs took.** A tree drawn from its limbs reported no time for them.

### Trees grow by fewer hidden rules

You change no code and no saved family. The same seed grows a slightly different tree, except the date palm, which stays as it was.

- **A trunk bends only by its own wander.** The generator also laid a smooth wave along every trunk but the palm's. It is gone, and `wanderRadPerM` with `wanderHi` alone set how much a trunk wanders.
- **Nothing starts in a set year.** From its second, fourth or fifth year on, a trunk spaced, tilted and sized its branches differently, and its tip now and then broke aside. It now branches by the same rules in every year.
- **The bright side counts once.** Every tree stands with one side a little brighter, and its branches grow longer there because their leaves earn more. A second rule stretched the same branches again; it is gone. A spruce's crown, which leaned 5 % of its width to that side, now leans about 1 %, to any side.
- **One hidden rule stays for now, and is named.** Where `apicalControl` is over 0.55, side branches stop at a set distance from the trunk. The Norway spruce needs it: without it an old one is some 45 m wide. [The pipeline page](docs/pipeline.md#stage-2-the-closed-loop-grower-fn-384) says which trees feel it.
- **A limb is drawn in one piece past a dead tip.** Where a limb's own tip had died and lost its leaves, and a side shoot carried it on, some trees drew a cap and a new joint in the middle of the limb. The bark now runs through.
- **No parameter came, went or moved** by this.

### Neighbours clear a trunk, not a height

A trunk is bare where neighbours once took the light from the side and its low limbs died. Until now a rule made every limb below a set height die sooner.

**Do you set `crownClearFrac` or `crownClearStrength` yourself?** Both are gone, and stating one is refused by name. Set `/traits/form/neighbourCloseness` instead: 0 is a tree grown in the open, 1 one from a dense wood.

- **Saved trees open.** A saved tree's two old values become the wood that draws it most alike in trunk and crown. Its trunk is usually less bare than before.
- **More than the trunk follows.** Among neighbours a crown is narrower and the trunk thinner, as in a real wood, because one cause now drives all three.
- **In Studio** the slider is called *Grown among neighbours* and runs from *in the open* to *in a dense wood*.
- **In a planted forest the shade counts once.** Where real neighbours stand, each direction of the sky is darkened by them or by the parameter, whichever is darker. Before, the height rule came on top.
- **A limb goes once it no longer earns its keep.** Long bare limbs with a tuft at the end used to stay. A limb is now given up after two years in which its leaves made less than half of what the tree's leaves make on average, and bare shoots go with their leaves.
- **Every tree with limbs grows differently from the same seed.**
- **All shipped species but the date palm were set anew, most by photographs.** The beech is rounder and wider, old spruces hang their limbs, an old pine has a broad domed crown, and the birch and the willow hang in curtains. Bare trunks are mostly shorter than before. At 80 years the birch and the ordinary tree are lower, by about 7 and 5 m, and the pine is some 3 m higher. Start from a preset again to get the new values; a saved family keeps its own.

### Thin shoots hang, and far trees keep their shape

- **New: `/traits/form/twigSlenderness`** says how long a shoot is for its thickness. Raise it and shoots grow thin and hang, as a birch's do; a saved family keeps the old value, 146.
- **Seen from far away a tree keeps its height and outline better,** a small weeping one most of all, and its leaves are right from above too. Making the far steps of a tree [takes longer](#a-far-tree-is-as-bright-as-the-near-one).
- **Line of sight behind small trees with hanging shoots is off by a little less** at the same cost.

### Fronds can bend, wind and unroll

You change no code. Every shipped tree is the same to the byte until you set one of the new parameters.

- **Nine new parameters under `canopy` lead from a palm's frond to a fern's.** `frondSag` and `frondWander` bend and wind the stalk, `frondVariation` makes some fronds stronger than others, and `frondUnrolling` keeps the young ones curled. `leafletEstablishment` and `leafletDecline` shorten the leaflets towards both ends, `rachisDecline` sets them closer towards the tip, `leafletLoss` lets old fronds lose some, and `stemBurial` sinks the stem into the soil. No fern is among the shipped species yet.
- **`frondTwist` turns a frond about its own stalk.** One frond then shows its upper side, its edge and its underside. `frondWander` twists a stalk too, but bends it as much. Every frond turns its own way and by its own amount. At 0, the default, it adds no twist of its own.
- **`skirtWilt` lets dead fronds sink.** A dead frond's stalk loses its stiffness with time and comes to hang beside the trunk, the longest dead lowest. At 0, the default, dead fronds hang as they did.
- **`petioleShare` keeps the foot of a frond's stalk free of leaflets**, and `stemFibre`, `stemFibreLength` and `stemFibreWear` cover a palm's or a tree fern's stem with loose fibre. All are under `canopy`.
- **A leaf can have up to 64 lobes a side, where it stopped at 8.** `lobeCount` no longer asks for more `axialSegments`, so a finely cut leaflet costs no more triangles than a plain one. A leaf that has lobes and also `sectionRoundness` or `scaleAppress` above 0 can look a little different: its lobes now fade as it rolls shut, and from a roundness of 0.5 it has none. No shipped tree has such a leaf.

### A model for a forest needs less memory while it is made

- **`surface: "limbs"`, beside `steps`, builds only the wood that `ThreeForest` draws close by.** With `surface: true` the outputs take up to twice the memory until you let go of them, and the forest looks the same. A tree drawn alone needs `true`.

### Bark can tear into strips

You change no code, and every bark looks as before until you set the new parameter.

- **`barkFibre` (0-1) is the share of long fibres in the outer bark.** Redwoods, cypresses and junipers have it. Their bark comes off in long flat strips instead of breaking into plates.
- **`output.maps.bark` has 16 numbers**, where it had 12. `bakeMaps` and `engine.bake` still take 12.

### No two trunks carry the same bark marks

Trees of one species no longer carry the same bark marks. You change no code and no saved family, and no tree grows differently.

- **Every trunk has its own cracks and knots.** Every willow carried the same cracks at the same height, and so did every other species, because its trees share one bark map. The seed now decides where on that map a tree's bark starts, round the trunk and along it. The same seed still gives the same trunk, and a species still has one map.
- **`diagnostics.barkPlace` says where a tree's bark starts.** `aBark` is as before. A material of your own that reads it adds this turn and these metres to have its marks differ too. In Unreal the wood's `UV0` already holds them, so its metres no longer begin at 0 at the foot.
- **No more faint steps in the bark's tone.** Some trunks showed a level break in brightness and, close up, a fine brick pattern. Both are gone.
- **A tree with too little wood for its root plate now grows.** It used to fail with `root plate section modulus exceeds coarseRootRatio biomass budget`. It now gets the root plate its `coarseRootRatio` pays for. A tree that already grew keeps the same roots.

**A conifer whose needles live a hair under three years now builds.** You change no code.

- **No more `surface triangles collapsed in float32` there.** A Scots pine with `/traits/wood/leafYears` at 2.9999999, or a spruce on its way to a broadleaf, could fail with it when its wood was built as a mesh or exported. Studio's own picture was never affected. A Japanese maple's wood moves by up to 0.014 mm; every other shipped tree is the same.

**A shrub with opposite shoots now builds with its `steps`.** You change no code.

- **No more `Maximum call stack size exceeded` there.** A tree could fail with it when you asked for `surface` and `steps` together and two shoots left their joint along the same line, as a rosemary's do. The trees compared that already built keep the same steps.
- **`createSight` takes a tree with any number of limbs.** Past about 120,000 of them it failed with the same message.

**Trees that were refused for `surface triangles collapsed in float32` now build.** You change no code.

- **A parameter a hair from its end no longer fails.** On a date palm this was `leafletFanSpread` just under 1, or `skirtLength` or `leafBaseWidth` just above 0; on a beech `oppositeBranching` just under 1.
- **A tree whose shoots lie on the ground builds,** and so does a palm whose stem takes 40 years or more to rise. Of 3,000 trees with every parameter drawn at random, 4 were refused before and none is now.
- **Root tips and twigs under 0.1 mm thick can no longer add up to that error.** Far from the trunk they can be too thin for the mesh to hold. Thicker wood that collapses still counts.
- **`leafBaseWidth` changes a palm's boots by degree from 0 on.** Just above 0 the round peg used to jump to a thin plate. Saved palms with a narrow boot look slightly different: up to a width of about 0.3 on the date palm, and up to 1 where the peg is much broader than its place on the trunk.
- **A leaf on a side shoot of no length is drawn.** Such a tree was refused with `foliage surface contact projection missed`; a second 3,000 random trees held one, and now all of them build. Every shoot is at least 0.1 mm long.
- Shipped trees look the same. A Japanese maple loses at most 6 pieces of twig under 0.1 mm long, the ordinary tree and Telperion at most one. Of up to 145,000 points in a tree's wood at most 80 move, by up to 0.1 mm, or 0.3 mm on Laurelin and Telperion. A date palm's leaf bases move by up to 0.02 mm. The European beech's wood is the same.

**Line of sight is right through small trees and shrubs too.** You change no code.

- **A ball seen through a low crown is judged over its whole width.** `telperion/sight` looked along one line through the leaves, however wide the target. For a birch at half size and a ball of 1 m it was wrong on one line in five; now on one in thirteen. Tall trees get closer to the truth as well. [The figures by tree](docs/sight.md#small-trees-and-shrubs) are in the guide.
- **Answers change where the ball is wide beside the crown.** Through a small tree the share in view moves by 0.05 to 0.18 on average, on single lines by more than half. A ball of 0.4 m behind a grown birch, beech or spruce is answered as before, to 0.002 on average. If your game compares the share with a threshold you tuned closely, look at it again.
- **A query costs about the same or less.** With a ball of 0.4 m or more it takes a third less time or better through a spruce; the dearest case measured, that ball behind an oak at half size, takes 8 to 9 % more. A model's sight object grows by up to 13 %, about 33 KB, and a date palm's shrinks from 1.7 to 0.5 MB.

**A maple far away is as full as the maple it stands for.** You change no code and no saved family.

- **The distant steps of trees with lobed or toothed leaves cover what those leaves do.** They were sized by the plain mesh under the leaf and not by its outline, so a Japanese maple of 40 years covered 9 to 18 % less than the tree from the side and up to 21 % less from above. It now covers 97 to 99 % from the side and, in its three coarsest steps, 94 to 98 % from above, with the same number of triangles to 1.5 %. Oak, beech, birch and willow change by a few percent by this, and trees with plain leaves or needles not at all. Where such a mesh already follows the outline, as a birch's does, `output.steps.mask` is now `null` and the steps have no `uv`, which spares the leaf its texture.
- **Under `WebGPURenderer` it is as full as under WebGL.** There a maple's leaf vanished where it was seen edge-on. `telperion/three` now makes the smaller copies of the outline itself, which takes about 0.4 ms and 0.35 MB for each model with lobed or toothed leaves. If you make that texture yourself, take [`outline(mask)`](packages/three/README.md#the-leafs-outline).
- **A maple in our own forest no longer thins out half way.** While its leaves turned into simpler ones, around 60 m at the usual detail, each was cut out in the wrong place and the tree covered 88 % of what it should. It now covers about 100 %. Memory stays as it is.

### A saved tree opens with one call

- **`engine.open(saved)`** takes a tree you kept as JSON, a Studio download or a library entry, and returns its family in today's parameters. Every tree saved with 0.6.0 or later, and every tree in the library, keeps opening through 1.x. It keeps its character, but not every limb and leaf: the entries above change how it grows. What it returns has the parameters alone, without the `id`, `name` and `note` of a preset.
- **Use it before `build` for any tree you kept.** `build` gives a missing parameter the default tree's value, so an old cherry could stand without its flowers, and it refuses a parameter that is gone. `open` handles both, and refuses by name what it cannot open.

### Willow and pine bark look like the real thing, and young stems are smooth

- **A young stem has not split yet.** Furrows open as the wood grows thicker than one of its ridges, on every species. Before, a finger-thick willow wore the bark of an old one.
- **Weeping willow.** Its cracks were painted black and read as stripes from 10 m. They are now dark because the ridges shade them, and the bark is grey-brown.
- **Scots pine.** Its low trunk is grey-brown and cut by dark fissures, [as above](#scots-pine-bark-is-a-stack-of-layers). Higher up it is orange, as before.
- **`plateElongation` is now `plateStretch`, and shapes every bark.** It says how much longer a plate is than wide. The furrows listened to the old one only where bark peels; all other bark drew them 4.44 times as long as wide whatever it said. 3.44 draws that, and is the new default. In Studio and three.js the patches of tone on a bark that does not peel now get as long as its plates. `engine.open` reads a tree with the old name; `build` refuses it and says what to state instead. An opened tree keeps its plates, except where its bark peels: a saved dawn redwood or larch gets longer, straighter ridges.

### The Norway spruce is as full as a healthy one in the open

You change no code and no saved family. A tree from `presetById("norway-spruce")` looks different; a family you saved keeps its own values.

- **Fuller, wider and lower.** At 30 years 21 % of the crown lets the sky through where it was 29 %, and the limbs hide 87 % of the trunk where it was 64 %. Mean of ten seeds: 12.5 m high at 30 years (was 13.9), 24.4 m at 60 (was 30.3), and at 60 years half as wide as high (was a third). The preset's own tree of 40 years is 17.3 m high and 10.4 m wide, before 19.7 and 9.3 m.
- **Leaf that grew is now drawn.** The preset before left out about a quarter of a 25- or 30-year-old spruce's leaf, because its needle shoots were too long for its twigs.
- **It costs more, most at 20 to 30 years.** All steps to 20 cm together, mean of ten seeds: 27 % more triangles at 25 years, 18 % at 30, 7 % at 40 and 3 % at 60. With every leaf drawn, the preset's own seed takes 51, 136 and 275 MB at 25, 40 and 60 years with `finest: 0.07`, where it took 23, 94 and 193 MB. The 11 models of a spruce forest, of 3 to 60 years, hold 798 MB with `finest: 0.07` where they held 521, half as much again, and 361 MB with 0.2 where they held 268, a third more. A forest of 4,450 spruces from those 11 models takes, seen from above, as long a frame as before, within about a millisecond. From the ground among the trees it takes 10 to 30 % longer with `WebGLRenderer`, 41 ms at `"high"` where it took 31, and with `WebGPURenderer` 50 where it took 37. Loading it takes 17 s, before 13. These times are from before every leaf was drawn.

### Fixed

- **Each tree wears its own bark under `WebGPURenderer`.** Of several trees built without bark maps, all wore the bark and the light of the first one drawn: a birch beside a cherry stood in the cherry's bark. Seen in 0.6.2.
- **A palm whose trunk winds back on itself no longer grows planks.** With `tropism` near 0 and `wanderRadPerM` of 0.85 or more, leaf bases could stand metres out of the trunk. Tested on the date palm up to a wander of 3, at 48 seeds each; in a tight hairpin a base can still stand out by up to two trunk radii. The date palm as shipped moves by up to 0.013 mm.
- **No twig leaps round its limb as a tree grows.** On trees whose sprays lie more or less flat (spruce, Japanese maple, beech, willow, pine, Telperion, Laurelin and the ordinary tree), a twig could jump to another side of its limb from one year to the next: some 36 twigs of a 30-year-old spruce each year. Now each keeps its side. The whole tree looks the same; single twigs stand elsewhere than in 0.6.2.

### Not in the npm package

- **A sawn limb or stem shows its rings.** This is our own renderer, showing a single tree as Tree Studio does; for Three.js, which is in the package, see [above](#a-tree-in-threejs-can-be-cut). The end of a cut is now wood, with one ring for each year that part of the tree has lived, as wide as it grew that year. A cut through a fork leaves one flat face with each limb's own rings. The face carries the marks of the saw: soft bands, a line where the second cut met the first, a few torn fibres and a ragged bark edge. No two cuts look alike, and the same cut looks the same each time. Unreal shows it too, see [above](#a-tree-in-unreal-can-be-cut-and-its-piece-falls-some-frames-later). The forest view still shows the old end. A tree you never cut is the same to the last byte.
- **A stump is what stood below the cut.** It keeps the flare and the roots of the whole tree, and a sawn palm or tree fern keeps its leaf bases and fibre. It used to be given the foot of a tree as short as itself.
- **A cut goes where the tree is drawn.** On palms, Telperion, Laurelin and other scaled or twisted trees it landed too low or too high: a date palm cut at 1.5 m kept 0.13 m. If you corrected for that, [take the correction out](docs/migration-0.7.0.md#if-you-cut-trees-c-unreal-rust).
- **In Rust, a cut can also be an axe's or a break.** `GrowthSession::cut_with` takes a `CutTool`: `CHAINSAW`, `HANDSAW`, `AXE`, `BREAK` or your own numbers. Numbers that make no sense are refused by name. It changes how the cut looks and nothing the tree does after.

Tree Studio.

- **Maple and oak leaves keep their points from ten metres.** A leaf of 10 to 25 pixels lost its lobes and looked like an oval, and an oak's leaves had small white holes. A frame takes at most 1 % longer on an RTX 3080, and with a maple it is faster.
- **Cut above a plane leaves a clean face.** The cut stem shows its rings, flat at the height you chose, as in three.js. It used to end in a raised point, with leaves growing out of the wood or root ridges above the plane. The ground at the foot stays as it was, dead leaves and dark soil included, and the title gives the stump's true height. A click on the trunk puts the plane where you clicked; it used to land some centimetres lower when you looked from above. A cut that fails says so right below its button, no longer out of sight at the panel's head. And a saw leaves shorter torn fibres on a stem thinner than 20 cm, here and in three.js: they used to stand up as spikes.
- **Studio opens on trees nobody has named.** Ask for twelve others as often as you like. A phone first shows two more sheets of prepared pictures, then grows new trees locally. Open one to see it at any age and from any seed, then choose **Claim this tree** to name it. It stands in the library on a shelf of its own, as a find and not a species, and a link opens it again. **Keep it** holds a tree on your device. The species are under **Known species** in Explore, and every link to one still opens it.
- **The explorer shows trees unlike any species.** A crown there used to stand between two known ones. Each new tree now has a shape of its own, drawn from what makes a tree grow as it does, with its own leaves, bark and flowers. Links made before open the same trees as ever.
- **Twelve others come sooner.** Each tree is grown once instead of twice. On desktop a slow tree waits for a later sheet. A phone moves on to another candidate.
- **Go on from any tree.** **More like this** shows small steps around the open tree, and its crown, leaves, bark or flowers can stay while the rest changes. **Further out** goes on in one direction past the known species, and says so when it can go no further. **Ages and siblings** shows one tree at six ages, and six more of its kind from other seeds. It works from a species too: choose **Explore from here**. The sheet can also be narrowed to trees in blossom, umbrellas, red and gold or small trees. Every one of these has a link.
- **Your AI can explore as well.** Four new tools, `find_new_tree`, `more_like_this`, `go_further_out` and `claim_tree`, take the same steps in your open Studio. The claim stays yours to finish.
- **Safari can claim a tree and add one to the library.** It writes no WebP, so the library now takes a JPEG as well.
- **A name in the library is plain text.** A tree's name or its maker's cannot hold a link or a character nobody can see. Studio says so before anything is sent.
- **A tree you add is free for everyone.** Anyone may use it for anything, without naming you (CC0 1.0), and the form says so before you publish. Your name still stands on its card. There is no licence to choose any more, in Studio or for an AI client, and one that names another licence is told so. Trees already in the library keep theirs.
- **A walk between two species follows the core's own blend.** In the Blend tab a birch moved a hair towards an oak fell from 15 to 8 m. Studio had a blending rule of its own; it now uses the core's, on the map, the triangle and the slider, and that birch keeps its height to within 2 %. Where the core itself steps, Studio does too: a spruce moved a hair towards a palm has some four and a half times the leaves. A species on its own dot and every saved tree are unchanged. A `/blend` link still opens at its species and weights, but the tree in between is a different one: oak and spruce half and half now stand 11.9 m tall, not 8.5.
- **Tree Studio asks which tree you cannot get.** At the bottom of the panel, **Can’t get the tree you want? Tell us** asks which tree it is and what stops it: there is no setting for it, a setting does the wrong thing, or a setting stops too early. It opens a filled-in report on GitHub, which you read and send yourself. If you only miss a tree, it leads you to a shorter form.

C and the Unreal plugin.

- **C and Unreal name a parameter by its path**, as npm, Studio and a saved family do. In Unreal, `ChangeParameters({{TEXT("/canopy/scatter"), 40.0}})` rebuilds the tree and `GetFamilyJson` hands it out. `GetCurrentParameters`, `SetParameters`, `InitializeEmptySessionFromParams`, `GetPresetParams` and `BlendPresetParams` are gone, and the list of floats with them; `LoadFamilyJson`, `InitializeEmptySessionFromJson`, `GetPresetFamily` and `BlendFamilies` stand in for the last four. A tree saved by an older Telperion now opens in C and Unreal as it does in npm; a JSON file that states only some parameters is refused, and `ChangeParameters` does that. Trees you placed by preset or by a whole JSON file need no change. [docs/native-entry.md](docs/native-entry.md) has the C calls. The interface version, `TELPERION_ABI_VERSION`, is 2, and the plugin grows nothing with a library of another version.
- **The C calls that took floats are gone or take text.** `telperion_params_from_json`, `telperion_params_default`, `telperion_params_blend`, `telperion_params_validate`, `telperion_param_count`, `telperion_preset_params` and `telperion_preset_params_by_id` made room for `telperion_family_open`, `telperion_family_change`, `telperion_family_blend` and `telperion_preset_family`. `telperion_session_create` takes a family, the new `telperion_session_create_preset` a species' name, and `telperion_text_free` frees a family you were handed. `telperion_session_grow_to` made room for `telperion_session_step_year`, which counts years and not to an age. `telperion_mesh_material_params_v2` lost its `_v2`, and `telperion_wind_reset` is gone. [What to call instead](docs/migration-0.7.0.md#c).
- **C takes the wind's direction in degrees**, not radians, in `telperion_wind_step`, and a crown's centre has Y up. Unreal's wind is unchanged: 0 degrees blows every tree toward the world's -Y and 90 toward +X, however it is turned.
- **A game with the Unreal plugin can be packaged again.** Cooking stopped because the plugin preferred a default leaf material older than its own code.

The landscape page.

- **A tree's twigs stay fine and joined at middle distance.** From some way off its grouped twigs hung loose in the air and were too coarse. Each now starts on the wood it grows from, and they get finer in five sizes as you walk closer. Birch, oak, willow and spruce gain most. A forest's trees take about 10 % more memory on the way to the card, and a picture up to 5 % more of its time. At 14 m a tree without its full detail still has twigs that are too wide. In npm the twigs of `steps` are as before.
- **A forest that has grown gives its memory back.** With 1,024 trees the browser kept about 9.8 GB once the last tree stood; two seconds later it now holds about 1.3 GB, and about 0.7 GB once you stop the tour. While the trees grow it needs at most about 2.4 GB on a Mac, where it took 8.2, and planting takes about 5 s longer. On a desktop computer, flying through them afterwards stayed just under 1.5 GB. No tree changes. A tree is grown again for its full mesh each time you come near it, as many at once as their size leaves room for: on a Mac the nearest took about 0.3 s at the median where it took 0.25, and nine in ten of all in view came within 3.5 s where it was 1.4. The grove page grows its trees on the same workers and by the same rule; its memory was not measured.

## 0.6.2

26 Dec 2026 · Against 0.6.1. The npm package.

**A tree far away costs a few hundred triangles, and line of sight takes trees scaled apart in height and width.** You change no code and no saved family, unless your code picks a step of a tree by its place in the list (`buildThreeSteps(...).steps` or `output.steps.levels`). The same seed grows a slightly different tree.

### If you instance the trees yourself

- **A map seen whole costs far less.** The steps of `buildThreeSteps` now go on until a tree some 15 to 20 pixels tall is 80 to 300 triangles, still made from its own shoots. A Norway spruce of 30 years ends at 136 triangles, where it ended at 1,764. 3,788 spruces seen from 1,070 m fell from 8.3 to 0.7 million triangles, and from 3.1 to 0.51 ms at 1080p on an RTX 3080 (measured against 0.6.0, whose steps end where 0.6.1's do).
- **The list of steps is longer.** `buildThreeSteps(...).steps` and the plain arrays in `output.steps.levels` have new entries at their coarse end: 3 or 4 with the usual `finest`, fewer where yours is wider than some of them. Every step you had stands that many places later. The loop in the [README](packages/three/README.md#your-own-instancing) picks them by `error` and needs no change. If you take the first step for all far trees, or keep a step's number, choose by `error` instead: the first step is now for trees 15 to 20 pixels tall.
- **The far steps stray further in brightness** than the finer ones. The README [says how far](packages/three/README.md#limits-of-distant-trees), tree by tree. The finer steps are made as before.
- **`TreeStep.far`**, on the plain arrays in `output.steps.levels`, says whether a step is one of the new ones. A game needs it for nothing, and steps you saved without it still work.

### If you use `ThreeForest`

- **It draws far trees with the new steps too.** A view across the example forest takes 10 % less time, and no measured view more. With `shadowLayer` the shadows are drawn as before. Without it a tree still casts the mesh it is drawn with, so a far tree's shadow is coarser too; on six trees its area changed by at most 6 %.

### Every seed grows a slightly different tree

Trees you placed by seed stand where they stood. No setting brings the old tree back, and saved families stay valid: no parameter is new, changed or gone.

- **A crown's inner leaves no longer come and go every other year.** From about age 20 a growing beech's shaded branches stood bare one year and full the next, up to 42 % of its leaves. Now at most 2 % come and go in any three years. In every species, leaves in poor light are renewed by the share of their cost they earn.
- **A limb that no longer pays for its wood is shed**, even with a tuft of leaves left on it.
- **A leaf life of part of a year no longer makes the crown jump.** With `/traits/wood/leafYears` at 1.5, say, a change too small to matter could move a spruce's needle cover by some 5 %. Now it moves nothing. The shipped species all keep their leaves for whole years.
- **How different.** Every species changes but the date palm. Mean leaf counts of the shipped species stay within 9 %, but for the Scots pine, which shows 19 % more needles. Heights and widths stay within about 5 %.

### Line of sight

- **Height and width may be scaled apart.** `PlacedSight` takes a scale with three different parts, which it refused before. [How right that is](docs/sight.md#trees-scaled-unevenly) depends on the stretch: from 0.8 to 1.25 about as right as before, at half height clearly less for broad crowns. For the same tree at an even scale every answer is the same to the last bit.
- **Rocks and walls of your own.** `SightForest` takes anything with `visible` and `bounds()`, the new type `SightBlocker`, and `each` hands it back with its own type. Bounds that are not finite are refused by name.

### Not in the npm package

Tree Studio and Landscape, which run at [telperion.killenberger.com](https://telperion.killenberger.com), the Unreal plugin and the C interface.

- **A cut limb ends clean.** Twigs near the end of a cut limb grew out of the middle of the sawn face, or poked through it from behind. They now leave the limb from its bark, a little below the cut. This changes nothing on a tree you never cut. A cut tree keeps its shape and leaves a few more of its twigs standing.
- **A click on a limb cuts there.** In Studio a limb with a side bud or a cut end took the cut some way along from the click, 12 mm in one test. It now lands on the click.
- **A forest costs the card less (#391, #394).** In Landscape, trees that are not close draw their leaves half as finely. A wood of 1,000 trees went from 36 to 29 ms of card time from above and from 71 to 46 ms from the ground, at 1440p on an RTX 3080 with the camera turning. Shadows and wood that stay the same are then no longer made again every picture, which takes another 8 to 9 ms off a turning view. Trees close by and crowns of few leaves keep their detail. The five species measured at 25 to 200 m now stay within 7 % of the cover of full detail, where it was 5 %.
- **A cherry in blossom blossoms at every distance (#389).** In Landscape a Sargent cherry 25 to 200 m away in full blossom showed 7 to 16 % of its flowers. It now covers as much there as in full detail, to within 7 %, and its flowers and fruit cast shadows. The last petals of the season still thin out with distance. A wood full of cherries costs the card more than before.

## 0.6.1

26 Dec 2026 · Against 0.6.0. The npm package.

**Spruce trunks no longer zigzag.** You change no code and no saved family. The same seed grows a slightly different tree.

- **A spruce has one straight trunk.** Vigorous Norway spruces grew a zigzag: each year's shoot righted itself past the vertical and the next one swung back, by up to 62° between two pieces of trunk. A shoot now rights itself all along its length and never passes the vertical. Of 1,033 spruces measured in four valleys, none turns or leans more than about 8°.
- **The same seed grows a slightly different tree, in every species.** Trees you placed by seed stand where they stood, but their limbs fall a little differently. The mean height, width and leaf count of each shipped species stay within about 2 %. No setting brings the old tree back.
- **Saved families stay valid.** No parameter is new, changed or gone, and the arrays you get are laid out as before.
- **Some trees between a palm and a broadleaf no longer end in an error.** A trunk with packed leaf bases that went on only into a fork could stop the build with "index out of bounds".

### Not in the npm package

The Unreal plugin, which you build from this repository, and Tree Studio, which runs at [telperion.killenberger.com](https://telperion.killenberger.com).

#### Unreal Engine 5.9 plugin (beta, Linux)

You build it from this repository. The plugin is off by default: switch it on under **Edit > Plugins**. A project that already used the plugin from this repository must do so once too. See [docs/unreal-plugin.md](docs/unreal-plugin.md).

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
- **`bark_moss_strength` has a new meaning.** In `TelperionProceduralPbrInfo` it was the larger of `/material/orientationStrength` and `/material/lichenStrength`. It is now `/material/barkMoss`: 0 is no moss, 0.5 a light green foot and the default, 1 a thick cover. A host that draws moss from it shows some on trees that had 0 before. Read the other two strengths from `telperion_mesh_material_params_v2`.

#### Studio and Forest materials and light

- **Bark (#230, #233, #242, #282, #311, #323).** Furrows, plates, fibres and torn edges come from a stress model of the bark. One relief shapes the trunk's outline and its shading, and it lasts until the picture no longer resolves it. The Oregon white oak's furrows are 53 mm deep on a mature trunk, at every distance. Moss, runoff and soil splash follow the tree's shape.
- **Peeling bark (#280, #282).** `/material/exfoliation` and six colour parameters show several ages of peeling bark and narrow the sheets on smaller branches.
- **Leaves (#232, #242, #251, #260, #289, #308).** Every leaf has its own pose, outline and colour. Light through a leaf depends on its pigment and thickness. `leafFormVariation`, `leafChromaVariation` and `leafBackPubescence` are under `/material`.
- **Autumn against the light (#314).** A backlit autumn leaf glows in its autumn colour. It used to glow green.
- **Flower stalks and cups (#322).** `/material/stalk*`, `/material/cup*` and `/material/stalkShare` give a flower's stalk and cup their own colours. The Yoshino cherry's are dull red. In Studio and Forest, stalks now catch the sun on the side that faces it.
- **Petals and fruit (#279, #284).** Petals show veins, a warmer throat and a soft sheen. Fruit shows wax, russet and shadow.
- **Shade inside the crown (#235).** Each leaf's light comes from the real leaves around it. Studio has Daylight, Overcast, Backlight and Low sun.
- **Sky, sunbeams and bloom (#234, #286, #290).** Neutral daylight colour, soft contact shadows, sun shafts through the crown and a four-level glow.

#### Studio and Forest speed and motion

- **Smooth growth (#256).** Studio grows the tree in a Web Worker. Growing the 80-year Oregon white oak went from 33.3 to 57.2 FPS on an RTX 3080. Frames over 50 ms fell from 242 to 21 across seven measured scenes.
- **Landscape (#285, #306).** The valley with 1,024 trees went from 22.6 to 44.0 FPS in the browser and uses about 100 MiB less graphics memory. A gust travels across trees, shadows and water.
- **Distant conifers (#224, #314).** Norway spruce and Scots pine keep their needles' area with distance and have a new middle level of detail. A view of eight conifers went from 12.4 to 6.85 ms. Their shoots no longer thin out where one shape fades to the next.
- **Distant crowns keep their cover.** A tree seen from afar hides as much sky as it does close up. At 80 to 320 px the Oregon white oak used to lose 15 to 22% of its cover and the Norway spruce gained 11 to 45%. Simpler leaves are now as large as the leaf they stand for, also in the npm package, exports and the Unreal plugin. Far leaves in Studio and Landscape are also no longer darker than near ones.
- **Distant forest trees are as full as near ones.** In Landscape a tree 25 to 200 m away draws groups of leaves as wide as what they stand for. At 200 m the Norway spruce, the European beech, the Oregon white oak and the silver birch used to lose 40 to 50 % of their cover, with sky and bare tips in the crown; five species now stay within 5 % of full detail.
- **Push a branch (#243, #321).** In Studio, a branch follows the hand at once with its shoots and leaves, bends by its length, thickness and wood, and springs back. Fine twigs bend from their base.
- **Felling (#227).** A tree in Landscape can be cut and falls onto the slope against its neighbours.
- **LOD inspection (#287).** Press **L** to hold the detail levels while the camera moves on, and colour them by level or wind.

#### Studio, library and gift apps

- **The library's official trees are the current ones (#385).** They were copies made once and kept old values: the Yoshino cherry had 1.5 cm leaves that were yellow by midsummer. An official tree now always opens as the preset Studio ships. Trees people published stay as they were made.
- **Every library tree opens and turns in the browser.** A shoot of thousands of needles had nothing to draw between its finest mesh and a card, so four species took the graphics processor away and about thirty turned at a few frames a second. Shoots, compound leaves and flowers now have steps in between, each hiding as much sky as the finest and wearing its colour. A crown is drawn as before at rest and turns in the Studio at rates listed in the pull request. When a machine still cannot draw a tree, the page says so in plain words, and **Retry build** or another tree starts afresh.
- **Studio on a phone (#317).** The tree has the screen. One bar at the bottom holds the age and opens one sheet at a time, and the tree moves into the space that is left. **Hide** clears it all. On a phone of 390×844 the resting controls cover 16% of the screen, down from 62%.
- **Export and collision shapes (#222).** Studio exports a `.glb` and shows the fitted collision capsules.
- **Exported flowers have stalks.** A `.glb` of a tree in bloom holds each flower's stalk, forks included, its cup and the axis of its cluster, in the colours of `/material/stalk*` and `/material/cup*`. Every flower used to float. A skinned file keeps a whole cluster on one joint. Files of flowering trees grow: a Yoshino cherry with 131,000 flowers went from 26.0 to 36.4 MB. Trees without flowers export as before. In Rust, `telperion_export::Scene` has a new field, `bloom`: pass `&family.applied().bloom`.
- **Exported Laurelin and Telperion keep their leaf colours.** A `.glb` of either had dark brown leaves. They are now green and dark green, as in Studio. The silver under Telperion's leaves, the bright edge of Laurelin's and the glow of the flowers are still missing. In Rust, pass `&family.applied().material` as `Scene::material`.
- **Obstacles and pruning (#223).** Place obstacles, schedule cuts and replay how the tree grows around them.
- **A cut leaves nothing behind (#326).** `GrowthSession::cut` removes every twig, leaf and flower that starts inside the region. A twig that crosses the edge ends there in a flat face, as a cut limb does. Twigs used to keep their full length, up to 1.9 m past the cut. Cut a plant with many stems and no cut stem keeps a tuft; only the leading one used to lose it.
- **Links (#236).** Every Studio view has its own address, with Back, Forward and Share.
- **Growth controls (#274).** Step one year either way, or grow on and pause. The camera stays on its branch.
- **Your own tree in the library (#325).** A changed tree shows **Add to library**. The form asks for two names and has a default licence, and the new tree gets a link to copy. The library also opens trees stored by earlier releases, with today's shading and leaf curl. A tree that used the retired trunk lobes or twist is refused, with the parameter to use instead.
- **Library and Tree Space (#252, #305, #329).** The library updates while it is open and shows pictures of the drawn tree, with broad leaves as broad leaves, old bark and autumn colour. The Tree-Space map blends the three nearest trees.
- **MCP (#257, #267).** `search_parameters` finds parameters by a few words, and `get_parameters` filters and lists groups.
- **An independent check of a tree (MCP).** `check_tree` has a model that did not make the tree, real or imaginary, look at three specimens. It names each fault with the parameter moves worth trying, or the gap in the engine, and gives no verdict. `try_parameters` grows a parameter at its ends and between. `file_engine_gap` turns a proven gap in the engine into a GitHub issue once you agree. It replaces `draft_engine_gap_issue` and the `report-engine-gap` prompt.
- **Species lists (#269, #271).** Lists show the 11 species without the Ordinary baseline. Studio says "parameters" throughout.
- **Gift trees (#300 to #304).** A private link lets someone design a tree in words, carve a face into its trunk and plant it in the valley.
- **Deployment (#272).** CI deploys the site with its library database and the MCP relay from the same commit.

## 0.6.0

25 Dec 2026 · Against 0.5.0. The npm package.

**A forest in one object, line of sight for games, and trees in three.js with the bark, leaves and light of Tree Studio.** [Moving from 0.5.0 to 0.6.0](docs/migration-0.6.0.md) shows every change your code may need, with code before and after.

### You may have to change something

- **The same seed grows a different tree.** The growth laws and the presets changed. No setting brings an old tree back, so stay on 0.5.0 if you need one particular tree (#240, #241, #249, #299, #307, #316, #318, #350, #356).
- **A saved family must be converted.** More than 70 parameters are gone: most of `/skeleton` and `/radii`, `/shellDepth`, `/canopy/divergence`, and `/surface/lobes`, `lobeDepth` and `twistRate`. The engine refuses a family that still has one, by name. The guide has a function that converts it (#259, #261, #264, #356).
- **Flowers open on a date.** Leaves and flowers share one calendar, so an unconverted family may show no flowers. The guide's function sets the date (#307).
- **The leaf mesh is the uncut blade, and a mask cuts it.** `telperion/three` does this for you, in the shadow too. If you draw `foliage.positions` with your own material, [apply `foliage.mask`](packages/three/README.md#the-leafs-outline), or an oak leaf is a smooth oval. It adds about 0.1 s to the first build of a leaf; `mask: false` leaves it out (#232, #324).
- **`PRESETS` starts with another tree.** Ordinary is no longer in it. `ORDINARY` and `presetById("ordinary")` still work (#271).
- **Fruit needs `{ tsl }` under `WebGPURenderer`.** Without it a Yoshino cherry throws when it is drawn, and the error shows the call to write (#276, #367).
- **A push bends a bough less.** The same `push` in `setContacts` moves a bough's tip a little under half as far, because boughs now resist by their thickness (#321).
- **Two versions of three.js.** `telperion/three` accepts 0.187 and 0.188, the versions it is tested on; 0.5.0 let every later one in. On 0.188 a `LightProbe` lights nothing, by three.js's own choice (#364).

### Known limits

- **A forest repeats its models.** Two trees of one model are the same tree, turned and scaled. More models cost memory and loading time, and little a frame: 11 spruce models took 549 MB of the page's memory and 13 s to load, 31 took 1.46 GB and twice as long ([how to choose](packages/three/README.md#building-the-models-shadows-and-memory)).
- **A forest is made for a camera above the trees.** Between the trunks it is slower. At the default quality 4,450 spruces took 12 ms a picture from 90 m up, 15 ms from 60 m up looking across and 31 ms from the ground, with `WebGLRenderer` at 2560×1440 on an RTX 3080, until the card was done. `quality` trades fine foliage for speed ([the table](packages/three/README.md#quality)).
- **A trunk far away is smooth.** Trees drawn as steps have no bark or moss. On a bare trunk you may notice the bark appear as you walk up, about 20 m away at the default quality. The twigs of a tree 30 to 40 cm from the camera are flat strips with small breaks.
- **A lost WebGL context takes the forest's trees with it.** The page drops its copy of what the card holds, so the game makes the forest again ([a few lines](packages/three/README.md#building-the-models-shadows-and-memory)). `WebGPURenderer` keeps the copy.
- **Brightness changes a little with the detail.** A far tree is within 10 % of the brightness of the tree itself, but for a few steps of the pine, the spruce and the oak, which are up to 13 % off ([all of them](packages/three/README.md#limits-of-distant-trees)). Walking up to a spruce shows no jump.
- **No wind in a forest.** `ThreeForest` stands still and takes no material of yours. For snow or wind of your own, instance `buildThreeSteps` ([with code](packages/three/README.md#your-own-snow-and-wind)).
- **The shadow has an edge.** Shadows end where the light's shadow map ends, and from a high camera that shows as a line across the forest unless the map holds what is in view ([how to avoid it](packages/three/README.md#building-the-models-shadows-and-memory)).
- **Line of sight needs a sight for each model.** Each takes about 0.1 s to make. A `SightForest` is made again after a tree is planted, moved or felled: 2 to 3 ms for 4,450 trees.
- **Growing takes longer than in 0.5.0,** 1.9 to 2.8 times for most trees, and their wood has 1.8 to 2.7 times as many triangles.

### three.js

- **A forest in one object.** `ThreeForest`, from the new entry `telperion/forest`, draws thousands of whole trees from a few grown models. It chooses each tree's detail every frame from its size in the picture. `quality` is `"ultra"`, `"high"`, `"medium"` or `"low"` and can change while the game runs. Trees can be planted, moved and felled one at a time. See [many trees](packages/three/README.md#many-trees) (#371).
- **Whole trees at a distance.** Build with `steps: true`, and `buildThreeSteps` gives the tree as plain meshes from coarse to fine, for a game that instances them itself. A 40-year-old spruce seen from 400 m is 3,300 triangles where it was 187 million, and keeps its height, outline and density (#354).
- **Light in the crown.** Light shines through leaves and petals, the inside of the crown is darker, and wood takes its colour from its age. It uses your scene's own lights, shadows and fog. `crownLight: false` turns it off (#338).
- **Bark and leaves up close.** Bark has ridges, furrows and moss; leaves have veins, mottle, margins, wax and felt. A worker bakes two small maps for each species after the tree is built. The tree stands in plain colours until then, and `tree.ready` says when it is complete. `maps` sets their size or turns them off, and `merged: true` prepares a tree for merging into one mesh (#343).
- **Peeling bark, pores and flower stalks.** Their shaders are two files of their own, fetched only for a tree that has them (#348).
- **Leaves with their real outline.** Lobes and teeth are cut in the picture and in the shadow. An oak leaf takes 60 triangles where it took 172 (#324).
- **Fruit and opening flowers.** Petals, fruit, ripeness and stalks follow the season (#276, #307).
- **Both renderers.** All of this works with `WebGLRenderer` and, given `{ tsl }`, with `WebGPURenderer`, also in a browser that has only WebGL 2 (#338, #343, #364).

### Line of sight

- **How much of a target do the trees hide?** The new entry `telperion/sight` answers from 0 to 1, against the drawn wood, leaves, flowers and fruit. It needs no Wasm and no three.js, so it also runs on a server. It answers for one tree, a placed one or a whole stand. See [line of sight](docs/sight.md) (#379).

### Species

- **New trees.** Yoshino cherry, Scots pine, weeping willow and Japanese maple (#227).
- **Norway spruce (#380).** The tree droops as a real one does: its limbs fall from the stem, its side shoots hang from them, and its tiers are uneven. Young trees have a fuller crown.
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
- **A cluster moves as one in the wind.** In `telperion/three` each flower used to follow the limb nearest to itself and could pull off its cluster's axis. All of them now follow the limb the cluster sits on. This changes how Telperion and Laurelin move; at rest they are the same.
- **Leaves have the length their species gives them (#350).** A short twig used to shrink its leaves; now it carries fewer of them. Needles are no longer 10 to 20 % too long.
- **Leaf edges (#232, #289).** `palmate`, `serrationDepth`, `serrationCount` and `marginRoll` under `/element` shape rays, teeth and rolled edges.
- **Tubular and two-lipped flowers (#281).** `corollaFusion`, `bilateralSymmetry` and `lowerLipScale` under `/bloom`.
- **Joined forks and roots (#266, #270, #275, #283, #311).** Limbs, fine shoots and main roots meet the wood they grow from without a seam.
- **A dead stem end bears no leaves.** A stem that has stopped growing used to keep a full tuft at its end, so shrubs and trees with leaves in tufts showed stray leaves at the foot. The end is now bare wood, as on a dead branch. A quiver tree carries about 10 % fewer leaves, a dragon blood tree about 8 %, and palms with one living stem are unchanged.
- **Limbs in one piece (#318).** A limb used to be drawn as a row of stepped sleeves where its shoots bend, most visibly on the Scots pine. Each limb is now one smooth piece. Close views no longer drop limbs.
- **Even spacing on conifer twigs (#297).** Shootlets are spread by twig length and reach the tip.
- **Round needles keep their thickness (#327, issue #320).** A round needle built from two columns (`sectionRoundness` of 0.5 or more, `crossSegments` of 2) used to fold flat onto itself, with a hard jump of shade along it. It is now an open half shaft with two sides and a keel. The Scots pine uses it.

New parameters that a preset does not use change nothing there. [docs/parameters.md](docs/parameters.md) lists all of them.

### More for your own renderer

- **Leaves and flowers.** `foliage.coords` and `organ.coords` hold two coordinates a vertex. `organ.development` gives each flower's petal size, fruit size, ripeness and stalk growth, and `organ.stalks` the measures and colours of the stalks. `organ.indices` now ends with the triangles of the rachis where a species has one: a shader has to lay them, and until then they have no area (#232, #276, #307, #348).
- **Light and bark.** `skyVisibility` on leaves, flowers and wood chunks, and `barkAges` and `barkChart` on wood chunks. `output.maps` and `bakeMaps` give the maps of bark and leaves (#338, #343).
- **Attributes in three.js.** Wood has `color`, `aShade` and `aBark`; leaves and flowers have `aShade` and `aAlong` (#338, #343).
- **Coarser leaves cover what fine ones do.** Each level of a leaf in `foliage.levels` hides as much sky as the finest (#357).
- **TypeScript with `module: nodenext`.** The types compile there too, and `@types/three` is named as an optional peer (#367).
- **Aerial roots stay planted.** `deformPoint` and `telperion/three` hold the foot of a prop root still while its branch moves (#278).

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
