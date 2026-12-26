# The desk's queue

`telperion-heavy` runs a heavy job when the desk has room for it. One queue hands out memory and the graphics card together, so a job that waits for the card holds no memory meanwhile. The script is `scripts/telperion_heavy.py`: one file, standard library only, no service.

```bash
telperion-heavy 8 --threads 4 -- python3 scripts/gate.py       # memory only
python3 scripts/gate.py --device  # not inside the queue: it queues each part that draws itself
telperion-heavy 3 --share -- python3 draw-a-still.py           # memory and the card (2 GB video memory default)
telperion-heavy 8 --share --gpu 7 --minutes 25 -- scripts/ue-visual-qa.sh --skip-cargo
telperion-heavy 8 --detach -- cargo test -p telperion-core     # goes on when the shell or the session ends; prints its unit
telperion-heavy wait <unit>       # waits for it and gives its exit code
telperion-heavy cancel <number>   # ends that one job, waiting or running; `status` shows the number
telperion-heavy next <number>     # pins that one waiting job to go next (`next clear` unpins it)
telperion-heavy quiet --seconds 10 # inside a card job: pause other queue jobs while timing (at most 20 s)
telperion-heavy status            # who holds what, who waits, how long and for what
telperion-heavy status --today    # waited minutes per minute run (today and by hour) and each worktree
telperion-heavy watch             # a line only when something needs a person
```

## Which form

| The job | Form |
|---|---|
| Compiles or tests, and draws nothing | `telperion-heavy <GB> --` |
| Draws or tests on the card: stills, card tests, a page looked at once | `--share`, with `--gpu <GB>` when it needs more than 2 GB of video memory |
| Measures time or frame pace | `--share` while growing/building, then `telperion-heavy quiet --seconds N` around the timed loop |
| Unreal visual QA (needs most of the card for minutes) | `--share --gpu 7` (asks for 7 GB video memory, 8 GB with headroom, which fits on a 10 GB card alongside the desktop; once history records lower peaks, counted video memory adjusts to measured usage) |

Add `--detach` to a job that must outlive the session that starts it: MergeFoundry restarts, and an agent's background commands end after a while.

Every card job shares the card; there is no alone mode. Callers that still pass `--card` without `--share` run as shared (using `--gpu` if given, else 3 GB) and print a one-line notice saying timings are not alone on the card and naming `quiet`.

Video memory measured on 24 Dec 2026, of 10 GB with about 1.8 taken by the desktop: a part of the drawing gate at most 2.4 GB, so it asks for 3; a still, a Three.js page and the valley page 1.2 GB at most, so 2 is the default.

## Rules

- **Memory.** `<GB>` is the job's cap, without swap; past it the job is killed. Admission counts what the job is expected to need, not its cap: the highest peak of the last 10 qualifying runs of the same work (ignoring non-zero exits under 30 seconds; matched across worktrees, nextest slices, build hashes and script file arguments) plus a 25 % margin, at least 0.5 GB and at most `<GB>`. A job without history counts for its full cap at first; once it has run for 60 seconds and its cgroup peak has held steady for 30 seconds of active unpaused time, its running count lowers to its peak plus 35 % (at least 0.5 GB). If a job grows past what it was counted for, its live usage counts at once and any discount is lifted until it holds steady again, so no new job starts until there is room. A job starts when available memory, less what running jobs are still counted for and 2 GB for the desktop (`TELPERION_HEAVY_RESERVE`), covers its counted need.
- **The card.** Every card job shares it: one starts when its counted video memory and 1 GB are free, less what the running ones are still counted for and not yet taken. `--gpu <GB>` names the requested video memory (default 2 GB for `--share`, 3 GB for legacy `--card`). Video memory uses the same history (25 % margin, at least 0.25 GB, at most `--gpu`, with each nextest slice using its own history and falling back to the slices together when it has none) and steady-peak lowering (35 % after 15 seconds and 10 seconds steady of active unpaused time, only after the job has used the card). The queue steps back while other programs hold half of the card's memory.
- **Order.** Oldest first. A job started from inside another queued job (such as a part of `gate.py --device`) counts its turn from when the outer job began (`TELPERION_HEAVY_SINCE`), so it does not go to the back each time. A later job that fits may pass an earlier job that cannot start right now. `telperion-heavy next <number>` pins one waiting job to the front and holds what it needs free until it starts (or `next clear` unpins it).
- **Timing (`quiet`).** Start the job with `--share` so it builds and grows alongside others; around the seconds that actually time frames, spawn `telperion-heavy quiet --seconds N` (1 to 20 s) with a pipe on its standard input. It pauses the other running queue jobs, prints `quiet` when they are paused, and lets them go when standard input closes, when `N` seconds pass, or if the caller or `quiet` is killed (a transient unit outside the asking scope also thaws them). Only one job holds a quiet window at a time. Exit `0` means the window held, `124` means the limit cut it short, and `75` means the window was disturbed or unverifiable (an outside GPU job, an early-resumed sibling, or unavailable GPU/systemd telemetry); discard the timing on any non-zero exit.
- **Time.** A card job ends after 10 minutes, or `--minutes N`, at most 30, of active (unpaused) time. Time spent paused by another job's `quiet` window is capped per job (at most 5 minutes, and at most its own `--minutes` limit) and excluded from its time limit, from `ran` in `log.jsonl` (recorded as `paused`), and from steady-peak timers. Everything it started ends with it, first by TERM and 10 seconds later by KILL, and the exit code is 124. When a card job finishes earlier, helpers it left behind are ended too, and when the queue's own process is killed, its card job ends with it. A job without the card has no time limit.

A command whose last five runs of the same work used under half of the memory or video memory it asks for is told so in one line, with the figure to ask for.

`watch` speaks when a job has waited over 10 minutes and when a job was ended by its time limit.

`status` shows free memory, card holders (and any active `quiet` window), running jobs (noting paused ones), waiting jobs in serving order with why they wait (`memory`, `card memory`, or `behind job N`), and any pinned `next` job.

Tickets live in `$XDG_RUNTIME_DIR/telperion-heavy/`, and `next`, quiet state and pause totals beside that folder (`telperion-heavy.next.json`, `telperion-heavy.quiet.json`, `telperion-heavy.pauses.json`). Each finished job adds a line to `~/.local/state/telperion-heavy/log.jsonl`: worktree, command, seconds waited (total and split into `wait_mem`, `wait_card` and `wait_order`), active seconds run (`ran`), seconds paused (`paused`), memory asked and peak, whether the card was used (`card`, `share`), video memory asked and peak, mean card use, exit code. `status --today` prints the day's total waiting (split by memory, card and order), minutes waited per minute run for today and per hour, and each worktree's line. The peak is read four times a second, so a rise in a job's last quarter second is missed; video memory is read every 2 seconds, so a short peak can be missed. A detached job's output and exit code are in `detached/` beside the log.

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

The rename leaves running jobs on the file they started with. Wait until no legacy alone `--card` job (whose older ticket has `vram=0`) is waiting or running before installing (`telperion-heavy status`), so new shared jobs do not undercount its video memory while it starts or warms up.

## Tests

`python3 -m unittest scripts/test_telperion_heavy.py` takes about 35 seconds and needs no card. The local gate does not run it; the Queue workflow does, for a change to these files. `python3 scripts/test_telperion_heavy.py --replay ~/.local/state/telperion-heavy/log.jsonl` replays a log through the script's own admission code (`--before <old-script>` compares against an older revision, `--all-share` converts legacy exclusive rows to shared for `--before` as well, and `--start`/`--until` bound the window). To try a change beside the live queue, set `TELPERION_HEAVY_STATE` to an empty folder: tickets, `next`, the locks and the log then live there.
