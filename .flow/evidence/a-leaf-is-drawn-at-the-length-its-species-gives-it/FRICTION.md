# Friction

- **2026-12-23, proving the cause.** `foliage_length_m` projects the first blade on the shoot's axis, and `leaf_area_m2` counts one blade per placement (black pine: 1.7 m2 reported, 225 m2 drawn). The spec was written on the first number. Cost: the whole census, about 25 minutes. Removed by: metrics that measure along the blade and count every copy.
- **2026-12-23, growing presets.** `species_measure` refuses eight of the twelve presets under another profile and prints only `fail/unassessed`; the reason is in the output file. Cost: two reruns, about 7 minutes with the queue. Way round: `--print-family` into `--family`. Removed by: printing the reason, or a case that needs no profile.
- **2026-12-23, queue.** A 10 GB request waited 5 minutes on a busy desk; the same census ran in 6 GB. Removed by: asking for less.
- **2026-12-23, own mistake.** The runner script was written over an existing file, which the tool refused, and the old script ran again. Cost: one 5 minute queue wait, the one above.
