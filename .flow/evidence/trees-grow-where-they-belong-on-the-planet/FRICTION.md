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
