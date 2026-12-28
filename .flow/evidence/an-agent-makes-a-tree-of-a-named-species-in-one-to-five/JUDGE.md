# How the trees are judged (written 27 Dec 2026, before any was made)

**The ten of R1:** the rubric of `scripts/tree-check` as it stands, one judge, fresh. A `fatal` or `major` fault counts as severe. For each severe fault the builder names the parameter that would mend it, or shows by a sweep that none does; one that a parameter mends fails the tree.

**The three of R3:** a second fresh judge gets, for each species, its photographs and two folders `a` and `b`, one the accepted tree and one the new, drawn by one engine with the same views, light and scale. Which is which is drawn by lot and kept from the judge and out of every file name. The brief:

> Each species has photographs of the real plant and two computer-drawn trees, `a` and `b`. Open every picture. For each species write first what the photographs show, then where `a` and `b` each differ from them: trunk, forking, crown, bark, leaves, flowers and fruit. Then answer: which would somebody who knows this species find more convincing beside the photographs, `a`, `b`, or neither? Name every fault you would notice at once in either. The two trees are of unknown origin; do not guess at it. Read only the files named, run no program on the pictures, do not search the web.

"Neither" counts as no worse.

**The selection of the ten, fixed before the trial:** italian-cypress, coast-douglas-fir, african-baobab, weeping-higan-cherry, quaking-aspen, italian-stone-pine, monkey-puzzle-tree, mountain-mugo-pine, southern-live-oak, mediterranean-olive. None was grown, fitted or looked at while the tool was built, but for one sheet's trunk figures (Douglas fir). Every one made counts; none is made twice.

**First trial, 27 Dec 2026, 21:12, at a5117aacd: stopped after four, not passed.** Cypress, Douglas fir, baobab and cherry took 124 to 206 s and 28,900 to 35,200 tokens, four at once. The Douglas fir holds up. The cherry does not weep though its start did, because no measure told hanging twigs and the solver undid them. The baobab has single leaves in place of hands, because a leaflet count without an axis does nothing. The cypress is thin. The four are used up for judging; the other six were not begun.

**Second trial, fixed before it runs:** the six, and four that were never made or looked at, though the solver's numbers were swept over them as over all: lombardy-poplar (narrow column), western-hemlock (great conifer), silk-floss-tree (swollen trunk, hand leaves), black-walnut (feathered leaves, for the weeping tree, of which no unseen one is left).

**Second trial, 27 Dec 2026, 21:45, at e699ffa2c: stopped after six, not passed.** Aspen, walnut, stone pine, mugo pine, monkey puzzle and live oak took 102 to 259 s with the wait for the card in it, and 25,400 to 37,900 tokens. The measure of sky through a crown read three to five times what the drawn trees show (0.33 told, 0.07 in the picture), since it counted the air beside a crown; every maker therefore closed or opened crowns on a false number. It is rewritten and checked against the pictures. The six are used up for judging; four were not begun.

**Third trial, fixed before it runs, at da7a33e46:** lombardy-poplar (narrow column), western-hemlock (great conifer), silk-floss-tree (swollen trunk, hand leaves), mediterranean-olive (gnarled old tree), london-plane (great broadleaf), european-rowan (small, feathered leaves), english-yew (dense, dark conifer), california-fan-palm (palm), bigleaf-hydrangea (shrub from the ground), joshua-tree (few thick arms with rosettes). None was made or looked at while the tool was built.

**The third trial's run, 27 Dec 2026, 22:35 to 22:45.** Each made once, up to four at once. Own time is the agent's whole time without its waits for the card.

| Species | Own time, s | Wait for the card, s | New tokens |
|---|---|---|---|
| lombardy-poplar | 86 | 0 | 33,833 |
| silk-floss-tree | 89 | 0 | 34,104 |
| western-hemlock | 155 | 0 | 28,494 |
| mediterranean-olive | 200 | 0 | 33,865 |
| london-plane | 152 | 0 | 41,813 |
| european-rowan | 79 | 0 | 31,304 |
| english-yew | 185 | 22 | 29,638 |
| california-fan-palm | 120 | 22 | 39,962 |
| bigleaf-hydrangea | 106 | 22 | 39,486 |
| joshua-tree | 213 | 0 | 34,034 |
| median | 136 | 0 | 33,950 |

The server's memory peaked at 2.7 GB for all its processes, its card use at 1,553 MiB.


**A mending after the third trial.** Its olive and Joshua tree fail, for a mix of two starts stood worse than either alone. A mix is now tried beside its parts (5f605dbf2). The trial's trees are judged as they were made.

**The three of R3, drawn by lot (`shuf`) of the six the owner accepted on 24 Dec 2026, before any was made:** para-rubber-tree, chinese-windmill-palm, umbrella-thorn-acacia. The accepted trees of all three are taken out of the starts while they are made, and the maker is not told. Each is made once.

**The judge of the ten, 27 Dec 2026, 23:01: not met.** One fresh session (Opus 5.6), the rubric of `scripts/tree-check`, the trees as the third trial made them. Named without being told: poplar, fan palm, hemlock and, with a doubt, silk floss tree.

| Species | Fatal and major faults | Would a parameter mend them |
|---|---|---|
| lombardy-poplar | none | |
| silk-floss-tree | no thorns | no, the engine has none |
| western-hemlock | bark plates in level bands; second tree a blunt column; crown thin | bands no, the others yes |
| california-fan-palm | dead skirt a short collar; crown hollow at the top | skirt no (pushed further it breaks the crown); the crown yes |
| european-rowan | flowers strewn singly; feathered leaves read as single ones | yes |
| london-plane | whips; forks low into many thin limbs; bark without patches; small for its age; fruit smooth | whips yes, mended since; the bark no; the others not known |
| bigleaf-hydrangea | loose; heads inside the bush; leaves small, blunt and not opposite | in part |
| english-yew | spokes with sky between; thin; twigs stiff | yes |
| mediterranean-olive | umbrella of an acacia; leaves in rosettes | yes, mended since |
| joshua-tree | a broom of thin twigs | in part, mended since |

"Yes" is the builder's judgement from the rows' meaning, not a sweep, but for the olive, plane, Joshua tree and palm, which were made again.

**The three of R3, 27 Dec 2026, 22:57 to 23:01, at e2daf14e8: not met.**

| Species | Own time, s | Wait for the card, s | New tokens | The blind judge took | Severe faults of the new tree |
|---|---|---|---|---|---|
| para-rubber-tree | 133 | 7 | 35,892 | the accepted | bare twigs through the crown; leaflets short and broad; bright green; tiers |
| chinese-windmill-palm | 137 | 7 | 38,212 | the accepted | fatal: straps in place of round fans; trunk smooth, thick and bent; mop crown |
| umbrella-thorn-acacia | 163 | 17 | 38,090 | the accepted | fatal: leaves read as simple; one trunk through the crown; no umbrella |

- The acacia's leaves are the maker's fault: it was never asked how long one leaflet is, and took the length of a cherry's leaf. Mended after (a7dc6f0e0).
- The palm had only a date palm to begin from: the one start with fans was the accepted tree withheld.
- The accepted trees have severe faults to this judge too: 2 to 3 major ones each, none fatal.
- Both of a pair stood at the sheet's age. The owner accepted the acacia at 115 years and the palm at 17, not at the 60 and 35 drawn here.
