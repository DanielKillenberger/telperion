# Friction

- **2026-12-23, proving the cause.** `foliage_length_m` projects the first blade on the shoot's axis, and `leaf_area_m2` counts one blade per placement (black pine: 1.7 m2 reported, 225 m2 drawn). The spec was written on the first number. Cost: the whole census, about 25 minutes. Removed by: metrics that measure along the blade and count every copy.
- **2026-12-23, growing presets.** `species_measure` refuses eight of the twelve presets under another profile and prints only `fail/unassessed`; the reason is in the output file. Cost: two reruns, about 7 minutes with the queue. Way round: `--print-family` into `--family`. Removed by: printing the reason, or a case that needs no profile.
- **2026-12-23, queue.** A 10 GB request waited 5 minutes on a busy desk; the same census ran in 6 GB. Removed by: asking for less.
- **2026-12-23, own mistake.** The runner script was written over an existing file, which the tool refused, and the old script ran again. Cost: one 5 minute queue wait, the one above.
- **2026-12-23, queue.** An 8 GB build request waited over 7 minutes on the shared desk; the same build ran in 17 s once 4 GB was asked for. Removed by: a queue that names the size a job last used.
- **2026-12-23, evidence rule.** `docs/evidence-retention.md` asks for `space_hash` lines from an example that was removed with the old space crate. Cost: a few minutes; hashes from the pin tests stand in. Removed by: correcting that line of the document.
- **2026-12-23, browser timing.** The timing page takes a preset, not a species file, so a library species needed a script of its own, and the graphics card was busy for 10 minutes. The first run then failed on `maxInstances` written as a 64-bit number, which the browser refuses. Removed by: a timing page that takes a species file.
- **2026-12-23, own mistake.** A wait loop looked for a process name that stood in its own command line and never ended. Cost: about 5 minutes.
- **2026-12-23, gate.** The full gate ran beside my own jobs and edits: one test hit its time limit and the run went over its budget. Cost: one gate, about 35 minutes. Removed by: running it alone on an untouched tree.
- **2026-12-23, build without geometry.** The core did not compile without its `geometry` feature, and only the gate's last step said so. Removed by: building it that way beside the narrow tests, 12 seconds.
- **2026-12-23, spruce test.** Its floor of 60 % green asked for more than the full-detail shoot has, and it looked at six distances. Cost: about 90 minutes to find out what it promised. Removed by: the new form, which compares with the full shoot.
- **2026-12-23, own mistake.** The first fix for the review changed yew, lavender and rosemary, and only a new census showed it. Cost: two more censuses of about 12 minutes. Removed by: the placement test now in `share_tests.rs`.
- **2026-12-23, memory.** Pictures and builds in `/tmp` took 2.1 GB of the desk's memory. Removed by: writing them to `/var/tmp`.
