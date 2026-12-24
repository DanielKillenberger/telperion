# The desk's queue

`telperion-heavy` runs a heavy job when the desk has room for it. One queue hands out memory and the graphics card together, so a job that waits for the card holds no memory meanwhile. The script is `scripts/telperion_heavy.py`: one file, standard library only, no service.

```bash
telperion-heavy 8 --threads 4 -- python3 scripts/gate.py       # memory only
python3 scripts/gate.py --device  # not inside the queue: it queues each part that draws itself
telperion-heavy 6 --card -- npm run test:landscape             # memory and the card, 10 minutes at most
telperion-heavy 8 --card --minutes 25 -- scripts/ue-visual-qa.sh --skip-cargo
telperion-heavy status            # who holds what, who waits, how long and for what
telperion-heavy status --today    # waiting and running time of each worktree's finished jobs
telperion-heavy watch             # a line only when something needs a person
```

## Rules

- **Memory.** `<GB>` is the job's cap, without swap; past it the job is killed. A job starts when the available memory, less what running jobs may still claim and 2 GB for the desktop (`TELPERION_HEAVY_RESERVE`), covers it.
- **The card.** One `--card` job at a time. `--gpu <GB>` asks for the card with that much video memory free. The queue steps back while other programs hold half of the card's memory.
- **Order.** Oldest first. A younger job may pass while the oldest has waited under 10 minutes; after that, what the oldest needs is kept free for it.
- **Time.** A card job ends after 10 minutes, or `--minutes N`, at most 30. Everything it started ends with it, first by TERM and 10 seconds later by KILL, and the exit code is 124. When a card job finishes earlier, helpers it left behind are ended too, and when the queue's own process is killed, its card job ends with it. A job without the card has no time limit.
- **The older form.** `flock [-o] /tmp/telperion-gpu.lock` after `--` is read as `--card`. Only a leading `flock` counts, or one right after `env NAME=value`. A process that takes that lock itself still excludes card jobs, and they exclude it. A lock taken deeper inside a `--card` job, in a script or a `bash -c` string, waits for its own job until the time limit: such a script checks `TELPERION_CARD`, which the queue sets, as `scripts/ue-visual-qa.sh` does.

`watch` speaks when a job has waited over 10 minutes, when the holder of the card kept it under 10 % use for 3 minutes, and when a job was ended by its time limit. Low use is reported and never ends a job, because loading and shader compiling use the processor first.

Tickets live in `$XDG_RUNTIME_DIR/telperion-heavy/`. Each finished job adds a line to `~/.local/state/telperion-heavy/log.jsonl`: worktree, command, seconds waited and run, memory asked and peak, mean card use, exit code. The peak is read four times a second, so a rise in a job's last quarter second is missed.

## The drawing half, detached

`python3 scripts/gate.py --device` can wait for hours on a busy desk, longer than an agent's background commands may live. Start it from the checkout as a job of the user's service manager, which outlives the shell and the session that started it:

```bash
mkdir -p target/gate && systemd-run --user --collect --same-dir -E PATH="$PATH" -p StandardOutput=truncate:"$PWD/target/gate/device.log" -p StandardError=inherit python3 scripts/gate.py --device
```

It prints the unit's name, `run-….service`; `systemctl --user stop <unit>` ends that run and no other.

The result is the end of `target/gate/device.log`. While its last line is not `gate: exit N`, the run goes on or was killed, and `systemctl --user is-active <unit>` tells which. `gate: exit 0` is green, `2` means nothing failed and the other half has no receipt yet, `1` is a failure, named in the line `gate: failed: …` or, when the run could not start, in the lines above the last. Each part that passed left a line `passed and kept`. The same command again runs only the parts that are not kept; `--full` measures them all again.

Leave the checkout's commit and files alone while it runs: it tests what is in the folder, under the key of the commit it started on.

## Install

From a checkout of `master`:

```bash
install -m 755 scripts/telperion_heavy.py ~/.local/bin/.telperion-heavy.new && mv -f ~/.local/bin/.telperion-heavy.new ~/.local/bin/telperion-heavy
```

The rename leaves running jobs on the file they started with. Jobs of the older script and of this one count each other's memory, and exclude each other on the card when the older job took the card's lock. An older job with `--gpu` and no `flock` took none, so let those end first. Jobs the older script keeps waiting do not show in `status`.

## Tests

`python3 -m unittest scripts/test_telperion_heavy.py` takes about 15 seconds and needs no card. The local gate does not run it; the Queue workflow does, for a change to these files. To try a change beside the live queue, set `TELPERION_HEAVY_STATE` to an empty folder: tickets, both locks and the log then live there.
