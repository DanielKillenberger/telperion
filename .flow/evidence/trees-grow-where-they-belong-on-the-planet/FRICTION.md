# Friction

## 22 Dec 2026, reading the library's species

The public list at `/api/trees` holds the 11 official trees, not the 201 the spec named. Cost: about 10 minutes of trying other query words, and a question to the host. The host answered that the others are local, unpublished files. A line in the spec saying where the files lie would have removed it.

## 22 Dec 2026, sources that refuse automatic reading

The 150-species dataset for iLand, the US Fire Effects pages and the European tree atlas's PDFs all refused or failed. Cost: about 20 minutes. Other published tables served instead.

## 22 Dec 2026, waiting for the machine

`telperion-heavy 8` asks for 8 GB of free memory, and other work held it. A build waited 2.5 minutes, a map 1 minute, and one profile that computes for half a second waited 2 minutes 40. Runs of a second or two now start directly. A size of 1 or 2 GB for small runs, stated in the rules, would remove it.

## 22 Dec 2026, a guard that cannot read long commands

The command guard refused one call that wrote several files at once from the shell, because it could not parse it. Cost: one rewrite with the file tool. Writing files with the file tool from the start removes it.

## 22 Dec 2026, no drawing library

The system Python has no numpy or matplotlib. `uv run --with matplotlib` works and leaves nothing installed.

## 22 Dec 2026, a memory cap met by surprise

The first planet map was killed at 4 GB, because coarse ground pieces were kept for ever. Cost: one lost run and a fix, about 10 minutes. It now fits 3 GB. A run's first try on a small window would have shown it.

## 22 Dec 2026, a map asked for far too finely

One planet map was started eight times finer than needed and ran ten minutes with no sign of progress. Cost: 10 minutes. The map command should say how far it is.

## 22 Dec 2026, maps drawn east for west

The maps were mirrored from the start, and so were the first pictures sent to the host. It showed only when the square kilometre had pine downhill and the range map had it uphill. Cost: about 15 minutes and one full redraw. A test now checks which way east is.

## 22 Dec 2026, a list that did not end

At the tree line the thinnest woods asked for hundreds of metres of room a tree, and the search for neighbours ran for minutes. Cost: 4 minutes. Room is now bounded, and the thinnest woods lose trees by chance.

## 22 Dec 2026, deep pages of a public service

GBIF answers slowly when asked for its 80,000th record. The first fetch stood still for 4 minutes. Asking twelve small areas instead took 8 minutes for 130 species.

## 22 Dec 2026, the command guard again

It refused removing a cache folder and taking one file from another branch. Cost: 3 rewrites. Both were done another way: the folder was left alone, the file edited by hand.

## 22 Dec 2026, papers behind closed doors

The paper that turns soil into nutrient values (Ewald and Ziche 2017) could be read only as an abstract, and three of four papers on the Polish soil index were refused. The fetching helper also cannot read a PDF it has saved; `pdftotext` on the saved file could. Cost: about 15 minutes. Trying `pdftotext` first removes half of it.

## 22 Dec 2026, a slow public service asked for too much

A side question to USDA PLANTS, 337 species one by one, had said nothing after 12 minutes and was stopped. It would have given the oak a nutrient value. Cost: none in waiting, one value lost. The script should have printed as it went.

## 22 Dec 2026, a test that was too kind

The tree list gave birch half the ground the rule does. The test allowed 8 points of a hundred and birch was 7 short, so the first round passed. It failed only when soil gave birch more. Cost: 15 minutes and a second list for the renderer. The test now allows 3 points.
