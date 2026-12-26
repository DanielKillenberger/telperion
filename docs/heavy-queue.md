# The desk's queue

`telperion-heavy` runs a heavy job when the desk has room for it. One queue hands out memory and the graphics card together, so a job that waits for the card holds no memory meanwhile. The script is `scripts/telperion_heavy.py`: one file, standard library only, no service.

```bash
telperion-heavy 8 --threads 4 -- python3 scripts/gate.py       # memory only
python3 scripts/gate.py --device  # not inside the queue: it queues each part that draws itself
telperion-heavy 3 --share -- python3 draw-a-still.py           # memory and the card, together with other shared jobs
telperion-heavy 10 --card -- npm run test:landscape             # memory and the card alone, 10 minutes at most
telperion-heavy 8 --card --minutes 25 -- scripts/ue-visual-qa.sh --skip-cargo
telperion-heavy 8 --detach -- cargo test -p telperion-core  # goes on when the shell or the session ends; prints its unit
telperion-heavy wait <unit>       # waits for it and gives its exit code
telperion-heavy cancel <number>   # ends that one job, waiting or running; `status` shows the number
telperion-heavy first <worktree>  # its jobs go before all others, for 4 hours; `last` and `normal` likewise
telperion-heavy quiet --seconds 10 # inside a --share job: pause other queue jobs while timing (at most 20 s)
telperion-heavy status            # who holds what, who waits, how long and for what
telperion-heavy status --today    # waiting and running time of each worktree's finished jobs
telperion-heavy watch             # a line only when something needs a person
```

## Which form

| The job | Form |
|---|---|
| Compiles or tests, and draws nothing | `telperion-heavy <GB> --` |
| Draws or tests on the card: stills, card tests, a page looked at once | `--share`, with `--gpu <GB>` when it needs more than 2 GB of video memory |
| Measures time or frame pace | `--share` while growing/building, then `telperion-heavy quiet --seconds N` around the timed loop (`--card` alone still works for Unreal and callers not yet changed) |

Add `--detach` to a job that must outlive the session that starts it: MergeFoundry restarts, and an agent's background commands end after a while.

In doubt use `--card`. A forgotten `--share` costs waiting; a wrong one spoils a measured time.

Build binaries and grow trees or forests before asking for `--card` alone: a `--card` job holds the card exclusively from the moment it starts, so compiling or growing on the processor inside it leaves the card idle while every other card job waits.

Video memory measured on 24 Dec 2026, of 10 GB with about 1.8 taken by the desktop: a part of the drawing gate at most 2.4 GB, so it asks for 3; a still, a Three.js page and the valley page 1.2 GB at most, so 2 is the default.

## Rules

- **Memory.** `<GB>` is the job's cap, without swap; past it the job is killed. Admission counts what the job is expected to need, not its cap: the highest peak of the last 10 qualifying runs of the same work (ignoring non-zero exits under 30 seconds; matched across worktrees, nextest slices, build hashes and script file arguments) plus a 25 % margin, at least 0.5 GB and at most `<GB>`. A job without history counts for its full cap at first; once it has run for 60 seconds and its cgroup peak has held steady for 30 seconds, its running count lowers to its peak plus 35 % (at least 0.5 GB). If a job grows past what it was counted for, its live usage counts at once and any discount is lifted until it holds steady again, so no new job starts until there is room. A job starts when available memory, less what running jobs are still counted for and 2 GB for the desktop (`TELPERION_HEAVY_RESERVE`), covers its counted need.
- **The card.** A `--card` job has it alone. `--share` jobs hold it together: one starts when its counted video memory and 1 GB are free, less what the running ones are still counted for and not yet taken. `--gpu <GB>` names the requested video memory, in either form. For `--share` jobs, video memory uses the same history (25 % margin, at least 0.25 GB, at most `--gpu`, with each nextest slice using its own history and falling back to the slices together when it has none) and steady-peak lowering (35 % after 15 seconds and 10 seconds steady of active unpaused time, only after the job has used the card). The queue steps back while other programs hold half of the card's memory.
- **Order.** Oldest first, within a rank ("Ranks" below). A job started from inside another queued job (such as a part of `gate.py --device`) counts its turn from when the outer job began (`TELPERION_HEAVY_SINCE`), so it does not go to the back each time. A later job may pass while the first in line has waited under 10 minutes; after that, what the first in line needs is kept free for it. While the card is free, or shared with room left, and a waiting card job lacks only memory, a job that does not use the card does not start on that memory ahead of it until that non-card job itself has waited 10 minutes. While a running job keeps the card shared and an overdue `--card` job waits to drain it, a `--share` job with past runs of the same work may still start if its expected run time (highest of the last 10 qualifying runs plus 25 %) fits before the running shared jobs are expected to end (median of their last 10 qualifying active runs, capped at their time limit, plus any time spent paused); without history on either side it waits. Once a `--card` job has waited 10 minutes, higher-rank `--share` jobs no longer start ahead of it unless they fit before the running shared jobs end, and it goes ahead of them when the card drains. When the card is free and the head of line is not overdue, waiting `--card` jobs run one after another ahead of sharing jobs of the same rank so the card is not drained repeatedly. While the card is all an overdue head lacks, its memory goes to jobs without the card; once the card is free, or its memory is short, it is kept again.
- **Timing (`quiet`).** Start the job with `--share` so it builds and grows alongside others; around the seconds that actually time frames, spawn `telperion-heavy quiet --seconds N` (1 to 20 s) with a pipe on its standard input. It pauses the other running queue jobs, prints `quiet` when they are paused, and lets them go when standard input closes, when `N` seconds pass, or if the caller or `quiet` is killed (a transient unit outside the asking scope also thaws them). Only one job holds a quiet window at a time. Exit `0` means the window held, `124` means the limit cut it short, and `75` means the window was disturbed or unverifiable (an outside GPU job, an early-resumed sibling, or unavailable GPU/systemd telemetry); discard the timing on any non-zero exit.
- **Time.** A card job ends after 10 minutes, or `--minutes N`, at most 30, of active (unpaused) time. Time spent paused by another job's `quiet` window is capped per job (at most 5 minutes, and at most its own `--minutes` limit), excluded from its time limit, from `ran` in `log.jsonl` (recorded as `paused`), and from drain/patience estimates. Everything it started ends with it, first by TERM and 10 seconds later by KILL, and the exit code is 124. When a card job finishes earlier, helpers it left behind are ended too, and when the queue's own process is killed, its card job ends with it. A job without the card has no time limit.
- **The older form.** `flock [-o] /tmp/telperion-gpu.lock` after `--` is read as `--card`. Only a leading `flock` counts, or one right after `env NAME=value`. A process that takes that lock itself still excludes card jobs, and they exclude it; shared jobs hold it shared (`flock -s`). A lock taken deeper inside a `--card` job, in a script or a `bash -c` string, waits for its own job until the time limit: such a script checks `TELPERION_CARD`, which the queue sets, as `scripts/ue-visual-qa.sh` does.

## Ranks

The orchestrating chat sets ranks; a builder does not raise its own.

```bash
telperion-heavy first <worktree> [--hours N]  # its jobs, waiting now or queued later, before all others
telperion-heavy last <worktree> [--hours N]   # after all others
telperion-heavy normal <worktree>             # takes either back
telperion-heavy first <number>                # the same three for one waiting job, by its number in `status`
```

- **Names.** A worktree is named by its path, by a folder inside it, or by any part of its path that fits one worktree only. The worktrees known by a part are those of the repository you call from, those with a job in the queue and those with a rank; any other is named by its path. An existing folder's path means that folder, or the checkout it is in, never a job's folder below it. A scratch folder outside a checkout works the same way. When none or several fit, nothing is set and the ones that fit are listed. A name of digits only is a job's number.
- **Order.** `first`, then the rest, then `last`; the oldest goes first within each. A job's own rank goes before its worktree's, and `normal <number>` takes back only the job's own.
- **End.** A rank ends after 4 hours, or `--hours N`, at most 24. Setting it again starts the time anew. `status` lists the ranks in force and the time each has left.
- **What it leaves alone.** No running job is stopped. A `first` job that has waited under 10 minutes can still be passed by a job that fits while it does not. A `--card` job that has waited 10 minutes is not kept out forever by `first` `--share` jobs ("Order" above).

Waiting jobs read a changed rank within about 2 seconds. A job that waits on the script from before ranks takes none: it goes after every older job, whatever their ranks, and `status` shows it there.

A command whose last five runs of the same work used under half of the memory or video memory it asks for is told so in one line, with the figure to ask for.

`watch` speaks when a job has waited over 10 minutes, when a job that has the card alone kept it under 10 % use for 3 minutes, and when a job was ended by its time limit. Low use is reported and never ends a job, because loading and shader compiling use the processor first.

`status` names who holds the card, which running jobs are paused and by whom, and behind which waiting job each waiting job stands (for example, `the card to drain (shared by job …)` or `the card behind alone job …`).

Tickets live in `$XDG_RUNTIME_DIR/telperion-heavy/`, and ranks, quiet state and pause totals beside that folder (`telperion-heavy.ranks.json`, `telperion-heavy.quiet.json`, `telperion-heavy.pauses.json`); a missing or damaged ranks file means no ranks. Each finished job adds a line to `~/.local/state/telperion-heavy/log.jsonl`: worktree, command, seconds waited (total and split into `wait_mem`, `wait_card` and `wait_order`), active seconds run (`ran`), seconds paused (`paused`), memory asked and peak, whether the card was used and shared (`card`, `share`), video memory asked and peak, mean card use, exit code. `status --today` prints the day's total waiting split by memory, card and order, the minutes in which a job waited for the card while running card holders used under 50 % of it (counting missing, conflicting, or ambiguous wait causes as unknown), and each worktree's line. The peak is read four times a second, so a rise in a job's last quarter second is missed; video memory is read every 2 seconds, so a short peak can be missed. A detached job's output and exit code are in `detached/` beside the log.

## The drawing half, detached

`python3 scripts/gate.py --device` can wait for hours on a busy desk, longer than an agent's background commands may live. Start it detached from the checkout. The 1 GB is for the gate itself; each part still queues for its own:

```bash
telperion-heavy 1 --detach -- python3 scripts/gate.py --device
```

It prints the unit, and the log its output goes to. `telperion-heavy wait <unit>` waits for the end and gives the exit code; `telperion-heavy cancel <number>` ends the run with the part it draws. A second run of the same half in one checkout stops at once and names the first.

The result is the end of the log. `gate: exit 0` is green, `2` means nothing failed and the other half has no receipt yet, `1` is a failure, named in the line `gate: failed: …` or, when the run could not start, in the lines above the last. Each part that passed left a line `passed and kept`. The same command again runs only the parts that are not kept; `--full` measures them all again.

Leave the checkout's files alone while it runs: it tests what is in the folder, under the key of the commit it started on. A part that passed after a file changed is not kept.

A part that passed in one checkout is skipped in every other on this machine whose key is the same. The key holds the files the part reads, the settings that change a build or a drawing, and the card with its driver.

## Install

From a checkout of `master`:

```bash
install -m 755 scripts/telperion_heavy.py ~/.local/bin/.telperion-heavy.new && mv -f ~/.local/bin/.telperion-heavy.new ~/.local/bin/telperion-heavy
```

The rename leaves running jobs on the file they started with. Jobs of the previous script read the same tickets, share the card where they asked for `--share`, and never deadlock with new jobs: whenever an older ticket can start solo on the current desk yet the previous script holds it back behind earlier jobs, that prefix falls back to the previous script's order and admission until it clears.

## Tests

`python3 -m unittest scripts/test_telperion_heavy.py` takes about 35 seconds and needs no card. The local gate does not run it; the Queue workflow does, for a change to these files. `python3 scripts/test_telperion_heavy.py --replay ~/.local/state/telperion-heavy/log.jsonl` replays a log through the script's own admission code (`--before <old-script>` compares against an older revision, `--ranks <file>` supplies timed worktree ranks, and `--start`/`--until` bound the window). To try a change beside the live queue, set `TELPERION_HEAVY_STATE` to an empty folder: tickets, ranks, the locks and the log then live there.
