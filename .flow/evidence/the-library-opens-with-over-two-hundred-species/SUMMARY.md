# The 191 species: ready for the owner to look at

**185 of 191 look good, 5 are doubtful and 1 is left out.** Nothing is published. Of the 185, 139 needed no change to the plant itself (some were moved to their flowering month) and 46 look good after small changes. The other nine of the 200 are not here because they are already built in.

## Decide first: `sheets/0-doubtful.jpg`

| # | Species | Why |
|--:|---|---|
| 30 | Bay laurel | Leafy cone with several stems, as Oregon State and NC State describe it, but narrow at the foot. |
| 114 | Sweet chestnut | Good tree, but no catkins to be seen. New text without them. |
| 122 | Black locust | Rounded now, with white flowers. Still twiggy and dull. |
| 187 | Mango | Green now. No mangoes to be seen, and close up it looks like bamboo. New text without them. |
| 189 | Tamarind | Low and wide now, but stepped, not one dome. |
| 23 | European elder | **Left out.** Its flat flower plates come out as balls, and its berries stay green in the right month. |

## The other sheets

- `1`: close views of 24 species whose flowers, fruit or leaves were changed
- `2` and `3`: the 46 changed species, whole
- `4` to `9`: the 139 that were good

`TABLE.md` has one line for each of the 191: what I saw, age, height, leaf count, time, the day shown and the source for that month.

## What is in this folder

- `families.tar.gz`: the full rows of the 190 species, season included. Running them through today's `hydrate` changes nothing.
- `changes.json`: every row changed by hand, 376 rows in 72 species. None is in `/traits/wood`.
- `texts.json`: corrections to names and texts, not yet in the library.
- `hydrate.mjs`, `season.py`, `compose.py`, `grow.py`, `sheets.py`, `sheet.swift`: how to make it all again.

## How it was done

- Master at 7050f9883, which has the pine limbs of #318, merged into this branch. No app, crate or preset code was changed.
- All 191 grew and drew without an error, in about 3 minutes with two at a time. I looked at every whole picture, and at close views of those named in sheets 0 and 1.
- The changes were tried with the headless still and then checked with `tune check`, which accepted all 376 rows. They were not made in tune sessions, because a session cannot start from a family file.
- Each species has one seed. Other seeds were not looked at, and neither was the live library page.

## Known limits

- **Perhaps heavy in a browser.** Pohutukawa, French tamarisk and silver wattle have 1.2 to 1.5 million florets, and dawn redwood 2.5 million leaves. How they run in the Studio was not measured.
- **No month found** for the flowers or fruit of 62 Socotra cucumber tree, 181 bo fig, 184 rain tree, 195 cacao and 197 camphor laurel. The source for 66 umbrella thorn says only "summer".
- **Five have no height**: 64, 173, 174, 176 and 177. The measuring program refuses them; the pictures are fine.
- 29 Staghorn sumac's red cones are drawn as flowers that stand for the fruit.

## Texts and sources

- Names, seeds, ages and rows in the database match the files for all 200.
- Two names are wrong: 14 is the Satsuki azalea, not a Kurume azalea, and 71 is *Corymbia aparrerinja*. Five more are also known by another scientific name, given in `texts.json`.
- *Pinus mugo* and *Fagus sylvatica* appear twice by design: 8 and 132 are two growth forms, and 100 is the copper beech.
- 2 to 40 say only that their wood values "include proxies". `texts.json` has a plain sentence for each. From 41 on, where the notes use a related species or genus they name it.
- The wood density numbers were compared with each species' own notes, not with the original database.
- All 200 name "Astra 6.3" as maker under CC BY 4.0. The values of 72 were since changed by Claude Opus 5.6, so the owner should say how the maker line should read.
