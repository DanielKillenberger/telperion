# How the series is run

Written 28 Dec 2026 on e51fcfdfd, before the growth rules, the leaf's true area and every conifer leaf are on master. The order is in [SERIES.md](SERIES.md). What the host decided stands at the end.

## How many side by side

The processor is the limit, not memory and not the card. The solver stops by the clock, so more trees at once cost each of them tries, not time.

Measured today with other work running (load 8 to 15), so near and not exact. Here with a build from just before the new bark, on the MacBook with it; bark is drawing only:

| First look, 8 threads | Until all are solved | Processor time a tree | Memory together |
|---|---|---|---|
| 1 hornbeam, larch, fir (each alone) | 23, 50, 57 s | 145, 281, 353 s | 0.5 to 0.8 GB |
| 4 light trees | 65 s | 84 s | 0.8 GB |
| 4 heavy trees (fir, spruce, oak, dawn redwood) | 62 s | 100 s | 1.0 GB |
| 8, both lots | 69 s | 62 s | 1.9 GB |
| 4 light trees on the MacBook | 52 s | not measured | 1.2 GB |

So **four trees for every eight threads**. At eight a tree gets 60 to 70 % of the tries it gets at four, and nobody has judged what that costs in looks. All 200 trees of December grow on today's engine: half in under 0.2 s, the slowest in 5 s with 0.45 GB.

- **This computer:** four at once with 8 threads. Eight with 16 threads on the day, when nothing else builds; not measured.
- **MacBook** (M3 Max, 36 GB): four at once. The tool was built there, solved and drew four trees with pictures on its own card in 18, 18, 22 and 55 s each. So its pictures do not wait for this computer's card.

**How long 180 take**, calculated from the third trial (median 136 s a tree, up to four at once, three to six looks), a first look of about 28 s and heavy trees at half as long again. Waiting for other programs on the card is left out.

| | one look | two | three |
|---|---|---|---|
| This computer, 4 at once | 1 h | 1 h 25 | 1 h 50 |
| With the MacBook, 4 + 4 | 30 min | 45 min | 55 min |
| 16 threads here and the MacBook, 8 + 4 | 20 min | 30 min | 40 min |

Judging and making again come on top: if six of ten need a second making, as in the trial, about as much once more. New tokens: about 34,000 a tree, 6 million for all, twice that with the second making.

**Give each tree up to four looks, not one.** In 60 makings of three looks and more no maker ever chose look 1 and one chose look 2; 40 of the 60 ended with their last look. The numbers do not improve after look 1 (about 35 % off at every look): what later looks mend is what the eye sees.

## What stands in the way

| Obstacle | What it costs | Remedy |
|---|---|---|
| Other programs hold the card | the greatest loss: 1,990 s for one apple, 330 s for one rowan | the host keeps the card free on the day, or the MacBook takes the larger share |
| The tool did not run on a Mac: its script stopped on an empty list, and each try was started through a path only Linux has | no MacBook | mended in this change, tried there |
| The MacBook has no species folder, sleeps when left, and has no memory limit for the tool | | copy 1 GB; `caffeinate`; four trees took 1.2 GB of its 36 |
| Nothing yet fetches a tree made there | the page would not show it | `rsync` after each tree, the folder's names do not clash, since each species is made on one machine |
| Six kinds of plant have a part in the engine and no start that uses it | 20 species | eight starts, below |
| A maker's own `ready` | the rowan called ready twice is airier than its photograph | a judge who did not make it |

**Starts to add before `--learn`.** SERIES.md used to name scale leaves, swollen trunks, roots in the air and skirts as missing in the engine. That was wrong: rows for all of them have been there since December. The December documents that use them grow today: `italian-cypress`, `western-red-cedar`, `madagascar-baobab`, `quiver-tree`, `joshua-tree`, `indian-banyan`, and `english-yew` for flat needles in a dense crown. A start is an accepted tree by rule; these are not, and serve as builds for other species only. **Each species is made new:** the tool refuses the build of a species' own earlier tree and does not lean on it by itself; bark, leaves or flowers of it may be taken. How they look and which of them are taken stands under what the host decided. They lie ready in `~/.cache/telperion-species/_december/`; the yew's needles had a lobed leaf's outline there and are mended.

An eighth is wanted for its bark: the London plane of December with the four values the owner accepted on 28 Dec 2026 (`plateCellScale` 0.09, `ridgeScale` 0.03, `barkShedding` 0.75, `peelCurl` 0). No start sheds its bark, and five or more of the first 40 do. Without it the maker can still open the row by hand.

## Who does what

1. **Before.** Growth rules, leaf area and conifer leaves on master. The host puts the new starts in. `bash scripts/tree-maker.sh --learn --ship apps/studio/maker/starts`, once, about ten minutes. Then the species folder goes to the MacBook.
2. **Two workers**, one on each computer, each a session on that computer with the repository at the same commit. In each batch the worker here takes the odd numbers of SERIES.md, the one on the MacBook the even ones. Each keeps four `tree-maker` agents running, gives each a slug and nothing else (at a second making also the judge's two faults), and starts the next when one ends. The worker opens no pictures.
3. **Where results go.** `~/.cache/telperion-species/<slug>/made/<n>/`: recipe, record and looks. The MacBook's are fetched after each tree. `series_page.py --watch` runs here and shows each tree with its state.
4. **One judge** beside them, a session that made none of the trees. It sees the photographs and the look the maker kept, which `sheet` in `record.json` names; 20 of 60 makings kept an earlier look than their last. It is not told what the maker believes. It answers for each tree: the plant, or not, and the two worst faults.
5. **After the first 20** the workers stop. The host looks at the page and lets the next batches go. A fault that five of the twenty share is the tool's, and is mended before number 21.

## What happens to a tree

| The tool says | The judge says | Then |
|---|---|---|
| `ready` | the plant | done |
| `ready` | not | made once more, with the judge's two faults given to the maker |
| `second look` | the plant | done; the numbers that were off are kept in the record |
| `second look` | not | made once more, from another start if the habit is wrong |
| `not reached` | the plant but for the gap | set aside under that gap; made again when the engine has the part |
| `not reached` | not, and more is wrong than the gap | made once more for the rest; the gap stays named |
| any, after two makings | not | set aside with its reason; the host sees those together |

The tool accepts nothing by itself. A crash, a dropped connection or a look nobody could draw is started again by the worker and is no making. A worker never mends a sheet, a parameter or the engine: it writes the slug and the reason under the batch and goes on.

**Set aside from the start**, 26: nine palms (no flowers or fruit; they may be made for the rest), eleven with thorns or spines on wood, two hollow boles, four plants of another kind.

## The six that went wrong

Read again beside their photographs, first making and later ones.

| Tree | At fault | What was wrong | What would have caught it |
|---|---|---|---|
| European rowan (faults) | tool, sheet | Feathered leaves drawn single and no fruit: neither was asked for then, both are now. The sheet's trunk was a young forest tree's (8 cm at 8 m), which the tool leaves out, so none was given; and its crown was read off a tree on a moor, shaped by wind. Both are mended. Later called `ready` twice though airier and more lopsided than the photograph. | a sheet check that trunk and crown belong to a tree of that height; a judge who did not make it |
| London plane (faults) | engine, tool | No flaking bark, on master since today. Bare whips, now held by `shoots`. Leaves small, their lobes narrow. | the engine's gap known before making |
| Bigleaf hydrangea (faults) | sheet, tool | No number for stems, their lean or the trunk, and photographs of two flower forms. Too few leaves, heads inside the bush, green canes. | a sheet check that a shrub has a stem count and one form |
| English yew (faults) | sheet, tool | Age 120 with a trunk of a forest tree, the crown of a lone one. The spruce start gives tiers and spokes; no start is dense with flat needles. | the same sheet check; `width_at_30` was 1.22 against 0.72 to 0.88 and the tool said so |
| Mediterranean olive (failed) | tool, engine | A mix of two unlike starts stood as an acacia's umbrella; a mix is now tried beside its parts. The hollow bole has no part. The sheet shows two unlike trees and no crown width. | a judge after look 1; the gap known before |
| Joshua tree (failed) | tool | Tufts and skirt are in the engine; the start was the frangipani, a quarter pine, with thin arms. The sheet is sound. | a start of that build |

Two causes return: **sheets without the trunk of a tree in the open**, since most measured trunks are a forest's, and **no start of the build**. The second is the list of starts above. For the first see below.

## The sheets

- **Berlin's tree register** (every city tree with its age, height, crown and trunk; free to use) gives 43 species of the series trees of their age, 8 to 7,494 each. 30 sheets take a trunk from it, 25 of those a height too. A rowan of 40 has 24 cm, not 8. Crown widths stay read off the photographs, since the tree is judged beside them. Without a trunk in the open among the first 20 remain aspen, weeping cherry and fig.
- **Needles.** Seven more conifers have a sourced needle width now, the Japanese larch among them; blue spruce, Sitka spruce and coast redwood have none that a page states, so the maker reads it off the photograph. The broad outline (22 teeth or 5 lobes on a needle, 160 triangles) stood in the December document of the Japanese larch and in eight more: European larch, dawn redwood, bald cypress, English yew, mugo and krummholz pine, gorse, tamarisk. Mended copies lie in `_december/`; the archive itself is untouched. No sheet and no start of today carries it.
- **Leaf widths** added for hornbeam, crabapple, holly and saucer magnolia. Shares of rowan and paper birch are read again off the tree that has the asked form.

- **The first 60, read again.** Number of stems, crown shares, clear trunk and limb angle were read off the photographs where a sheet had none; no sheet mixes two flower forms. All 60 pass the sheet check. Still without a photograph of the trunk: Kwanzan cherry, Japanese flowering crabapple, golden shower tree, wild privet, highbush blueberry and rose of Sharon. The Sitka spruce has only a group and a forest tree, the wild privet only a thicket with its foot hidden, and the kauri's best whole tree is a young one.
- **The nine accepted before the tool** have a sheet each now, checked. Beech, spruce, pine and willow take their trunk from Berlin's register. The Oregon white oak has only sizes of old trees, and the Yoshino cherry's sources give a narrower crown than its photograph; the photograph counts, since the tree is judged beside it.

## What the host decided, 28 Dec 2026

1. Starts, after one look at each: western red cedar, Italian cypress (its shoots set to the leaf's green, because brown ones hid the scales), quiver tree, English yew, Madagascar baobab, and the London plane with the bark the owner accepted. Not the Joshua tree: at 150 years its arms are no thicker than at 80, so it and the screwpine begin from the quiver tree. Not the Indian banyan: its crown is a bare thicket, so only its three root values stand in its sheet. All are looked at once more after the growth changes, before `--learn`. They serve other species only. Those species themselves are made again like the rest.
2. 16 threads here on the day, when nothing else builds; the host says when.
3. The MacBook takes half. The host starts its worker.
4. Up to four looks a tree, two makings, then set aside. A judge who made none of them. A stop after the first 20.
5. The series waits for four merges: clear trunks (#487), leaf area, every leaf drawn, the oak's fold. After them `--learn` runs once.
6. All are made new but the ten accepted trees that were made with the tool: those are fitted again after the growth changes and looked at. The nine accepted before the tool are made at the end and replace today's tree only if at least as good beside the photographs.
7. The 26 set aside come back when their part is built. A palm's flowers and fruit come first, right after the series starts, since they free nine species.
