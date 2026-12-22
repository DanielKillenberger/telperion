# UE5 motion vectors, autumn shedding, flower stalks and async year mesh: result

In Unreal 5.9 the plugin now draws leaves that stay sharp in wind, sheds autumn leaves one by one with their shadow, lights a crown from behind in its autumn colour, hangs every blossom on a stalk, and builds a growth year on a worker thread. The largest year swap falls from 213 to 219 ms to 37 to 53 ms. The new drawing costs 2 to 4 frames per second in every beat of the launch film without growth.

Measured on 22 Dec 2026 on an RTX 3080. "Before" is master at `a67eae2e5`, with its own native library and packaged materials.

## Stills

Before left, after right, from the same cameras, wind and moments.

![Wind](wind.jpg)

A silver birch in wind, cropped from a 1080p frame. Before, temporal super resolution smears each leaf along its path.

![Shedding](shedding.jpg)

A Japanese maple in summer, half shed and bare; before above, after below. Before, no leaf fell and the shadow stayed a summer shadow.

![Backlit](backlit.jpg)

The same maple against the sun at the same moment of autumn. Before, the thin edge of the crown glowed lime green.

![Cherry](cherry.jpg)

A Sargent cherry: a blossom cluster from 30 cm, and a crop of the crown.

![Leaf scale](scale.jpg)

The same birch in spring with a leaf season scale of 1 and of 1.6, both after. Before, a scale above 1 was ignored.

## Counts

`scripts/ue-visual-qa.sh --tree-checks`: 131 passed, 0 failed, 0 skipped.

| Loose flowers | Petals alone, as master draws them | With stalks, at each of the flower's three levels |
|---|---|---|
| Yoshino cherry, seed 1616, age 26 | 4,849 of 11,350 | 0 |
| Sargent cherry, seed 7, age 26 | 9,432 of 16,882 | 0 |

The spec's counts for the base were 2,341 and 4,752. The old audit missed about half: it worked in metres, where the engine's distance function takes a twig's triangle for a point.

- **Autumn.** Every leaf of a tree is laid in its own cell and photographed with the default material at 11 moments of autumn, 5 of them half shed. On a maple of 7,854 leaves and an oak of 8,685, each leaf is drawn until the core's clock drops it and never after: 0 missing, 0 too many. A leaf within a thousandth of the clock may go either way, because the component sends the clock in such steps. A Norway spruce loses none.
- **Shadow.** The share of the ray-traced shadow in the scene stays within 7.5% of the share of leaves standing.
- **Conifer levels.** Norway spruce draws 2336, 1192, 384, 64 and 6 triangles per shoot and Scots pine 3352, 2536, 840, 64 and 6, which is every level the core gives. No code had dropped one.
- **Motion vectors.** The previous pose is last frame's over a still frame, two uploads in one frame, a crowd of colliders that widens the textures, and a year swap with and without `bFastGrowthStep`.
- **Worker years.** A year built on the worker is the tree `StepYears` builds, whatever happens meanwhile: a cut, a notch, a rebuild, a season change, a second step, new neighbours, another species, a changed drawing setting, BeginPlay, and destroying the component or its actor.

## Live speed

The launch film's 990 frames, live, without readback. Mean frames per second per beat, three runs each at 1280x720, master and branch in turn.

| Beat | Master | Branch | Branch, 1080p, one run |
|---|---|---|---|
| Seed | 71.4 (70.4 to 72.1) | 67.0 (66.2 to 68.4) | 46.3 |
| Retreat, 71 growth years | 25.9 (25.3 to 26.4) | **36.0** (35.5 to 36.7) | 27.4 |
| Hinge | 32.8 (31.8 to 33.3) | 30.2 (30.0 to 30.6) | 23.3 |
| Walk, spring and summer | 32.3 (31.7 to 32.6) | 30.1 (29.2 to 31.0) | 23.6 |
| Walk, crimson | 31.8 (31.6 to 32.3) | 28.4 (25.4 to 30.1) | 25.5 |
| Walk, gold | 33.4 (33.1 to 33.7) | 30.6 (29.4 to 31.4) | 25.5 |
| Glade | 36.0 (34.9 to 36.8) | 33.5 (32.4 to 34.1) | 25.9 |
| Return | 34.9 (33.7 to 35.5) | 32.1 (31.1 to 32.9) | 25.5 |
| Whole film | 32.8 (32.4 to 33.1) | 33.4 (32.1 to 34.2) | 26.6 |
| Largest year swap | 213 to 219 ms | 37 to 53 ms | 40 ms |

- **Below 30:** the crimson walk averages 28.4. Two of its three runs read 29.6 and 30.1, the third 25.4.
- **Behind master:** every beat but the Retreat, by 2.2 to 4.4 frames per second. About three hours of single-change runs did not find one cause. The branch draws real extra work: a second pose, stalks and a leaf's own fall.
- **Why the Retreat gains:** a year is built on a worker. The game thread spends about 1 ms on each commit, 6 ms at most. Two or three times a run the film asks for a year before the worker has it and waits up to 34 ms.
- **The desk was in use.** Other programs took 7 to 27% of the GPU during these runs, about the same share for both sides. On the same day master's hinge also read 22.8. Read a difference of one or two frames with care.
- The 1080p run finished. An earlier attempt ran out of GPU memory while other programs held more of it.

## One change that is easy to miss

In the close cherry view two blossom clusters show only in the after picture. They rest just outside the frame and the wind blows them in. Unreal culls an instance by where it rests, so master skips them. The branch's flower mesh has bounds that include its stalk, which is enough to keep them. With the wind off both sides show the same clusters.

## Checks

- `scripts/ue-visual-qa.sh`: 14 of 14 gates. I looked at all 13 pictures. Run again on the final code.
- `cargo test -p telperion-ffi`: 19 passed. C++ smoke test: 7 of 7.
- The recook of the four default assets at graph 5.6 logged no material or shader error or warning.
- `scripts/gate.py --full` on `5b0e8e0fb`: exit 1, 1,507 of 1,513 tests passed. The package, Node, typecheck and core without geometry steps passed.
  - Five fail on master too: `bark_resolution`, `lobe_shade`, `petal_white`, `prefix_lod` and `thinning`. The failure messages match a run on master before #314 to the last digit.
  - `canopy_light` hit its 120 s limit while other work ran on the machine. Alone it passes in 107 s. The same happened for #313.
  - The test run took 2,336 s against its 1,560 s budget, as #313 and #314 recorded too.
  - One Rust file changed after that commit, the wind test below. I ran that test, the wind tests and the two quick guards on it, not the whole gate.
- Hosted `core 3/4` failed on the first head and on master at `a67eae2e5`, on `laurelin_wind_step_and_lazy_map_budget`. The test allowed 80 ms of wall-clock time and read 135 ms here and 105 ms on master, both on a slow runner: that shard took 83 s, against 34 to 57 s in eight earlier runs. The same crates passed on #314's head.
  - The test now times work of a known size beside the map and the step, and allows each twice that. Both cost about 0.9 of it. With eight copies running on four cores they stay between 0.57 and 1.29.
  - It still goes red on more work: 3.4 when the map searches one shell of cells more for every seat, 2.8 when a step does three substeps.
- The new drawing-setting checks fail on the code that review round 2 read, 20 of 99, and pass on the final code.

## Limits

- A flower stalk is 0.12 mm thick, as the core sets it. From more than about a metre it is thinner than a pixel, so in the whole tree view the blossoms still look close to loose. The host takes the width to the owner.
- Thin twigs break into dots in the wide views, before and after alike. A minimum width on screen is outside this spec.
- Stalks draw with the default material only. A custom flower material and the CPU pose fallback show the petals alone.
- Changing a drawing setting while a year is being built meshes that year once more on the game thread.
