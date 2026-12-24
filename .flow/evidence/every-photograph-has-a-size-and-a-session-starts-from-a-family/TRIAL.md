# Does the helper find photographs of known size?

24 Dec 2026. Helper: Haiku 5.5 with `scripts/tree-check/facts.md` as its whole brief. Three species a trial, four photographs a species. No species was judged. The rule for "right" and for "saves the handwork" was written into the spec before the first trial.

| | First trial | Second trial |
|---|---|---|
| Species | Katsura, Ponderosa pine, Neem | European hornbeam, Sitka spruce, Rain tree |
| Photographs with a stated size or age | 0 of 12 | 4 of 12 |
| Of those right, checked by me | none stated | 4 of 4 |
| Species with a right photograph of the whole plant | 0 of 3 | 2 of 3 |
| Time a species | 8 min, mostly waiting for Commons' search | 4 min |
| New tokens a species | 85,000 | 79,000 |

Leaves need no size, so nine of the twelve matter.

## What was wrong with the first trial

The search, not the helper. Commons' text search answered "too busy" or matched words. Each search replaced the list of the one before, so the helper chose among iNaturalist pictures without captions. The species' category holds few files itself; the ones below it hold the rest.

Between the trials `photos` was changed to walk those categories, to put captions with a size first, to take at most four pictures an author, and to add to its list. Run on Ponderosa pine again it listed a tree of 50.6 m with a trunk of 277 cm, a natural monument and trees of 174 years.

## The four stated sizes

| Photograph | Stated | My check |
|---|---|---|
| Hornbeam `whole1`, Tournai | girth 396 cm at 1 m, so 1.26 m thick | The horizon gives about 1.3 m in the picture. Right. The top is cut off, so it is no picture of the whole plant. |
| Sitka spruce `whole1`, Lake Quinault | 58.2 m tall | The caption speaks of this tree, and Pierce County's page on the champion spruce gives 191 feet too. Right, and whole. |
| Rain tree `whole1`, Romney Manor | 350 years | The owners say "over 400", another listing "over 350". Right within a quarter. The top is cut off. |
| Rain tree `whole2`, Romney Manor | 400 years | The same place and, it seems, the same tree, whole. An estimate, not a count. |

## What it does not do yet

- **The right stage.** All three are famous old trees. The same list held a Sitka plantation of 26 years and a spruce of "about 50 meters", measured with a clinometer. The helper was not told at what age our tree is sold. `check.py facts` now prints it and the brief asks for the nearest. Not tried.
- **Trunks: 0 of 3.** Two were there. The rain tree in Taichung (5.7 m girth in 2016, photographed in 2021) the helper refused because of the five years. The foot of the Quinault spruce it put under `whole2` as unknown. The brief now says both may be used. Not tried.
- **A person as the measure** was never used, so only the unit tests cover it.
- Three species are few. The numbers say that it works, not how often.

## A session from a family file

The cherry of the earlier walk through the loop, whose entry as a patch set 196 of 198 differing rows and lost two that no stage reads, now starts with `tune init fam --family family.json`: the same `family.json` and the same mean metrics, all rows kept.
