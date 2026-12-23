# The 191 species: ready for the owner to look at

> **Since this was written:** the species were repaired from the quality check's lists in eight batches (`REPAIRS.md`). 8 mugo pine and 100 copper beech were doubles and gave way to 201 Norway maple and 202 wild cherry; 183 silk floss tree gave way to 204 common pear until trunks can carry spines. 203 Japanese zelkova waits in reserve. The set holds 190; with the nine built-in species and Sargent cherry that makes 200 different ones. Batch 8 is fitted to the leaf-length branch and looks right only with it. What no row can say yet is in `GAPS.md`. The numbers below and `TABLE.md` are from before.

**190 of 191 look right, two of them with a doubt, and 1 is left out. Four of the 190 crash the browser on a sharp (Retina) screen and cannot be published yet.** Nothing is published. Of the 190, 137 needed no change to the plant itself, 51 look right after changes and 2 are doubtful. The other nine of the 200 are already built in.

## Decide first

| # | Species | Why |
|--:|---|---|
| 70, 150, 151, 152 | French tamarisk, Monterey cypress, Western red cedar, Hinoki cypress | They look good as pictures, but the Studio stops with "the GPU device was lost". `STUDIO.md` |
| 30 | Bay laurel | Leafy cone with several stems, as Oregon State and NC State describe it, but narrow at the foot. |
| 114 | Sweet chestnut | Good tree, but no catkins to be seen. New text without them. |
| 136 | Bristlecone pine | **Left out** after three attempts. The foot of the trunk swells into a boulder, and no row makes dead, bare wood. |

## The number for the film

| | Trees | Species |
|---|--:|--:|
| The 190 | 190 | 189 (*Pinus mugo* is in twice) |
| Built-in real species | 9 | 9 |
| Sargent cherry | 1 | 1 |
| Copper beech is a form of the built-in European beech | | -1 |
| **All** | **200** | **198** |
| **Without the four that crash** | **196** | **194** |

Telperion and Laurelin, also built in, are not counted. If a doubtful one is refused, both numbers fall by one.

## The eight weak ones, against photographs

At most three attempts each. Sheets `0-weak-eight-before-and-now` and `1b-seven-close`. All photographs are on Wikimedia Commons; none is copied here.

| # | Attempts, used | Photograph | Now |
|--:|---|---|---|
| 187 Mango | 3, third | Paitan Sabah Common-mango-Mangifera-indica-01.jpg | Full green crown with ripe yellow mangoes. Its stored text is right again. |
| 122 Black locust | 3, second | Robinia pseudoacacia - Robinie - Mörfelden-Walldorf - Germany - 01.jpg | Broad and rounded, more flowers. One twig stands above the crown. |
| 189 Tamarind | 3, third | Tamarind Tree (Ghana).jpg | One broad dome from one side; from the other a low limb reaches out. Twiggy close up. |
| 23 Elder | 3, third | European Black Elderberry (Sambucus nigra) - Bærum, Norway 2021-06-16.jpg | Flat plates. All stalks leave at one wide angle and differ in length. |
| 65 Baobab | 2, second | Baobab, Tarangire National Park (2015).jpg | Wide crown on a massive trunk. |
| 135 Cedar of Lebanon | 3, third | Cedrus libani "Cedar of Lebanon" (Pinaceae) (tree).JPG | Broad tiers, flat top. Very slow in the browser, see below. |
| 121 Rowan | 3, third | Rowan Tree - geograph.org.uk - 1498605.jpg | Open oval crown, trunk mostly hidden. |
| 136 Bristlecone | 3, none | 2014-09-15 13 53 12 A 3,200 year old Bristlecone Pine along the Bristlecone Trail in Great Basin National Park, Nevada.JPG | Left out. |

## In the browser

`STUDIO.md` has all 191. Production build, headless Chrome, WebGPU on an M3 Max, window 1440 x 900 at Retina density. This is a fast machine; a usual laptop will be slower, and none was tested.

| # | Opens | Highest page memory | Per frame while turning |
|--:|--:|--:|--:|
| 94 Pohutukawa | 3.0 s | 1.1 GB | 109 ms |
| 93 Silver wattle | 2.5 s | 0.95 GB | 91 ms |
| 148 Dawn redwood | 6.1 s | 3.0 GB | 37 ms |
| 70 Tamarisk | crashes | 0.93 GB | none |
| European beech, built in, to compare | 1.7 s | 0.8 GB | 37 ms |

- The four crashes came in every run at Retina density, with and without a frame limit. The tamarisk also crashed in a second browser.
- At normal density the red cedar runs at 37 ms and the hinoki at 427 ms; tamarisk and Monterey cypress still crash.
- Of the other 187, 101 need 50 ms a frame or less, 56 need 50 to 100, 21 need 100 to 250 and 9 more than that. Slowest: Cedar of Lebanon, krummholz pine and gorse, about 1 to 2 seconds. The cedar was already at 0.66 s before my change, which made it slower.
- Removing the flowers did not stop a crash. Half the leaflets at larger size stopped only the tamarisk's, at 2.5 s a frame, so I changed nothing for this. It gets much better with fewer pixels, so the way leaves are drawn is the likely cause; that is not proven.
- The built-in Yoshino cherry takes 127 ms and the Scots pine 94 ms, so this is not only about the new species.

## The other sheets

- `1`: close views of 24 species whose flowers, fruit or leaves were changed earlier; for 121, 122, 187 and 189 use `1b`
- `2` and `3`: the 51 changed species, whole
- `4` to `9`: the 137 that were good

`TABLE.md` has one line for each of the 191: what I saw, age, height, leaf count, time, the day shown and the source for that month.

## Publishing

`publish-set.json` holds the 190 with maker "Daniel Killenberger", CC BY 4.0, and the stored notes and sources untouched. The three corrections of name or text in `texts.json` (14, 71, 114) are in it; its wood notes are not, because the owner wants the notes as they are.

| State | Trees |
|---|---|
| ready | 183 |
| waiting for the owner | 30 bay laurel, 114 sweet chestnut, 178 traveller's palm (its portrait shows the flat fan from the side, as a stick; no seed turns it) |
| held back, crash | 70, 150, 151, 152 |

With the 9 built-in species the 183 make 192 trees of 190 species; the Sargent cherry would add one to each if it is published. The live page would show 194 cards, Telperion and Laurelin among them.

From the root of a checkout of the deployed master that also holds this folder, after `npm ci` and `npm run build`:

```sh
D=.flow/evidence/the-library-opens-with-over-two-hundred-species
node --experimental-transform-types $D/publish.mjs             # dry run, sends nothing
read -rs "TELPERION_ADMIN_TOKEN?Admin token: "; export TELPERION_ADMIN_TOKEN
node --experimental-transform-types $D/publish.mjs --send
node --experimental-transform-types $D/publish.mjs --verify
```

- Checked with the code of #325 at 6401ea0bc: all 190 pass the library's own `upload` check, 8 to 10 KB of data each and a portrait of 2 to 60 KB. Ten portraits drawn in that Studio are byte for byte what the script draws. All are on the `portraits-` sheets.
- Tried in full against the library's own function on this computer: a line cut after a tree was saved, a run killed halfway, a second run started beside the first. Starting again added only what was missing; at the end 183 trees stood there once each, and `--undo` removed all 183.
- The script reads the library first and skips every tree that is there under the same maker and names. Keep `published.jsonl`, which it writes here: `--undo` needs it.
- It sends the token to telperion.killenberger.com only. `telperion.pages.dev`, named in `docs/public-library-deploy.md`, belongs to somebody else.
- Generator changes merged before publishing change the pictures: run the dry run again, with `--portraits <dir>`, and look.

## What is in this folder

- `publish-set.json`, `publish.mjs`, `prepare.py`, `front.txt`: the 190 with their final rows, the command, how the set is made, and the well-known trees that are sent last so the library shows them first.
- `changes.json`: every row changed by hand, 425 rows in 73 species. None is in `/traits/wood`.
- `STUDIO.md`, `studio-run.mjs`, `studio-server.mjs`: how each species runs in the browser, and the test.
- `texts.json`: corrections to names and texts, not yet in the library.
- `hydrate.mjs`, `season.py`, `compose.py`, `grow.py`, `sheets.py`, `sheet.swift`: how to make it all again.

## How it was done

- Master at 7050f9883, which has the pine limbs of #318, merged into this branch. No app, crate or preset code was changed.
- All 191 grew and drew without an error, in about 3 minutes with two at a time. I looked at every whole picture, and at close views of those named in sheets 0 and 1.
- The changes were tried with the headless still and then checked with `tune check`, which accepted all 425 rows. They were not made in tune sessions, because a session cannot start from a family file.
- Each species has one seed. Other seeds were not looked at; the live library page was not looked at either.

## Known limits

- **No month found** for the flowers or fruit of 62 Socotra cucumber tree, 181 bo fig, 184 rain tree, 195 cacao and 197 camphor laurel. The source for 66 umbrella thorn says only "summer".
- **Five have no height**: 64, 173, 174, 176 and 177. The measuring program refuses them; the pictures are fine.
- 29 Staghorn sumac's red cones are drawn as flowers that stand for the fruit.

## Texts and sources

- Names, seeds, ages and rows in the database match the files for all 200.
- Two names are wrong: 14 is the Satsuki azalea, not a Kurume azalea, and 71 is *Corymbia aparrerinja*. Five more are also known by another scientific name, given in `texts.json`.
- *Pinus mugo* and *Fagus sylvatica* appear twice by design: 8 and 132 are two growth forms, and 100 is the copper beech.
- 2 to 40 say only that their wood values "include proxies". `texts.json` has a plain sentence for each, not used. From 41 on, where the notes use a related species or genus they name it.
- The wood density numbers were compared with each species' own notes, not with the original database.
- The stored entries named "Astra 6.3" as maker; the owner decided on "Daniel Killenberger". No note names a model, so with the new maker line no card says that one helped.
