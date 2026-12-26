#!/usr/bin/python3
"""One queue hands out the desk's memory and its graphics card together.

  telperion-heavy <GB> [--share] [--gpu GB] [--minutes N] [--threads N] -- <command...>
  telperion-heavy <GB> --detach ... -- <command...>
  telperion-heavy status [--today]
  telperion-heavy watch
  telperion-heavy wait <unit>
  telperion-heavy cancel <number>
  telperion-heavy next <number|clear>
  telperion-heavy quiet --seconds N

A job starts when its memory and, with --share, its video memory are free at
the same moment; while it waits it holds neither. Every card job shares the
card: --share defaults to {SHARED_GPU} GB of video memory, or --gpu GB asks for
another amount. (--card without --share is kept for older callers: it runs
shared with --gpu or {CARD_GPU} GB and prints a notice naming `quiet`.)

Oldest goes first; a later job that fits may pass a blocked earlier one.
`next <number>` pins one waiting job to the front and holds what it needs free
until it starts; `next clear` unpins it.

The job runs in a systemd scope capped at <GB> without swap, at low CPU and
disk weight. A card job ends after {CARD_MINUTES} minutes, or --minutes N (at
most {MOST_MINUTES}), of active (unpaused) time with every helper it started.

--detach starts the job as a unit of the user's service manager, prints the
unit and returns: the job outlives the shell and the session. `wait` waits for
it and gives its exit code. `cancel` ends the job with that number in `status`.

`quiet` pauses the other running queue jobs for at most N seconds (at most
{MAX_QUIET}) so a card job can time frames with the card to itself. It prints
`quiet` once they are paused, lets them go when standard input closes (or at
the limit, or if killed), and exits 0 if the window held, 124 if the limit cut
it short, or 75 if an outside GPU job disturbed it.

There is no service: each waiting job is a process with a ticket in the state
folder. docs/heavy-queue.md has the install command and the details.
"""
import argparse
import ctypes
import fcntl
import json
import math
import os
import re
import select
import shutil
import signal
import subprocess
import sys
import time
from collections import deque
from pathlib import Path
from xml.etree import ElementTree

GB = 1 << 30
MINUTE = 60
WATCH_WAIT = 10  # minutes before `watch` reports a waiting job
CARD_MINUTES, MOST_MINUTES = 10, 30
POLL = 2  # seconds between two looks of a waiting job
SHARED_GPU = 2  # GB a --share job gets when it names none: stills and pages took 1.2
CARD_GPU = 3  # GB a legacy --card job gets when it names none: p90 of past alone jobs was 2.8
SAMPLE = 5  # seconds between two polls of `watch`
KILL_AFTER = 10  # seconds between TERM and KILL when a scope is ended
LIMIT_EXIT = 124  # as timeout(1)
DISTURBED_EXIT = 75  # EX_TEMPFAIL: quiet window disturbed by an outside GPU job
MAX_QUIET = 20  # seconds a single quiet window may pause others
PAUSE_BUDGET_MINUTES = 5  # max total paused minutes for any job
QUIET_GAP = 2  # seconds a thawed job runs before another quiet window may freeze it again
QUIET_DRAIN = 0.25  # seconds after freezing for in-flight GPU work to drain
QUIET_POLL = 0.5  # seconds between disturbance checks during a quiet window
FOREIGN_SM = 20  # % SM use of an outside GPU process that counts as disturbing
RUNS = 5  # past runs of a command that say what to ask for in advice()
HISTORY = 10  # qualifying past runs of the same work used to estimate memory
MARGIN = 1.25  # headroom over past peak
SETTLE = 60  # seconds a running job runs before its counted memory may lower
STEADY = 30  # seconds a running job's peak must hold steady before its count lowers
RUN_MARGIN = 1.35  # headroom over a running job's steady peak
GPU_SETTLE = 15  # seconds a running card job runs before its counted video memory may lower
GPU_STEADY = 10  # seconds a running card job's video memory peak must hold steady first
MIN_RAM = 0.5  # GB floor for counted memory
MIN_VRAM = 0.25  # GB floor for counted video memory
SHORT_FAIL = 30  # seconds: shorter non-zero runs are ignored when learning estimates
RESERVE = float(os.environ.get("TELPERION_HEAVY_RESERVE", 2))  # GB kept for the desktop

WORKTREE_RE = re.compile(r"/home/[^/\s]+/(?:\.mergefoundry/delegation/worktrees/[0-9a-f-]+|Projects/[^/\s]+)")
SLICE_RE = re.compile(r"slice:\d+/(\d+)")
HASH_RE = re.compile(r"-[0-9a-f]{16}\b")
INTERPRETERS = ("sh", "bash", "node", "python3")
DATA_EXTS = (".json", ".png", ".jpg", ".txt", ".log", ".csv", ".md")


class Files:
    """Tickets, locks and the log. TELPERION_HEAVY_STATE puts all in one folder."""

    def __init__(self, env=os.environ):
        runtime = Path(env.get("XDG_RUNTIME_DIR") or "/tmp")
        home = Path(env.get("XDG_STATE_HOME") or Path.home() / ".local/state")
        own = env.get("TELPERION_HEAVY_STATE")
        self.jobs = Path(own) / "jobs" if own else runtime / "telperion-heavy"
        # `quiet` and `scripts/gpu-row.mjs` hold this lock to keep new jobs out while measuring.
        self.queue = Path(own) / "queue.lock" if own else runtime / "telperion-heavy.lock"
        self.next = Path(own) / "next.json" if own else runtime / "telperion-heavy.next.json"
        self.quiet = Path(own) / "quiet.lock" if own else runtime / "telperion-heavy.quiet.lock"
        self.quiet_state = Path(own) / "quiet.json" if own else runtime / "telperion-heavy.quiet.json"
        self.pauses = Path(own) / "pauses.json" if own else runtime / "telperion-heavy.pauses.json"
        self.runtime = Path(own) if own else runtime
        self.log = Path(own) / "log.jsonl" if own else home / "telperion-heavy/log.jsonl"
        self.detached = self.log.parent / "detached"  # each unit's log and exit code
        self.jobs.mkdir(parents=True, exist_ok=True)
        self.detached.mkdir(parents=True, exist_ok=True)


class Desk:
    """What the queue reads from the machine; the tests put their own here."""

    now = staticmethod(time.time)

    def memory(self):
        """Total and available bytes."""
        row = output("free", "-b").splitlines()[1].split()
        return int(row[1]), int(row[6])

    def scopes(self):
        """The running jobs' scopes; None when systemd fails."""
        found = {}
        text = output("systemctl", "--user", "show", "telperion-heavy-*", "-p",
                      "Id,MemoryMax,MemoryCurrent,ControlGroup")
        if text is None:
            return None
        for block in text.split("\n\n"):
            row = dict(line.split("=", 1) for line in block.splitlines() if "=" in line)
            if row.get("MemoryMax", "").isdigit() and row.get("MemoryCurrent", "").isdigit():
                group = Path("/sys/fs/cgroup" + row.get("ControlGroup", ""))
                now_mem = int(row["MemoryCurrent"])
                peak = read_int(group / "memory.peak")
                found[row["Id"]] = {"max": int(row["MemoryMax"]), "now": now_mem,
                                    "peak": now_mem if peak is None else peak, "group": group}
        return found

    def card(self):
        """The card's total, free and foreign MiB, its use in %, and each scope's MiB.

        None without a card; empty when nvidia-smi fails, which lets no card job start.
        """
        if not shutil.which("nvidia-smi"):
            return None
        try:
            card = ElementTree.fromstring(output("nvidia-smi", "-q", "-x") or "").find("gpu")
            total, foreign, free = (mib(card.findtext(f"fb_memory_usage/{name}"))
                                    for name in ("total", "used", "free"))
        except (AttributeError, ElementTree.ParseError, ValueError):
            return {}
        scopes = {}
        for app in card.iterfind("processes/process_info"):
            pid, taken = app.findtext("pid"), app.findtext("used_memory")
            group = proc(pid, "cgroup")
            if b"telperion" in proc(pid, "cmdline") + group and taken[0].isdigit():
                foreign -= mib(taken)
                unit = os.path.basename(group.decode().strip())
                scopes[unit] = scopes.get(unit, 0) + mib(taken)
        use = card.findtext("utilization/gpu_util", "")
        return {"total": total, "free": free, "foreign": foreign, "scopes": scopes,
                "use": int(use.split()[0]) if use[:1].isdigit() else None}

    def freeze(self, unit):
        return output("systemctl", "--user", "freeze", unit) is not None

    def thaw(self, unit):
        return output("systemctl", "--user", "thaw", unit) is not None

    def freezer_state(self, unit):
        text = output("systemctl", "--user", "show", unit, "-p", "FreezerState", "--value")
        return None if text is None else text.strip()

    def card_apps(self):
        """Card VRAM totals and GPU processes as {pid: (unit, cmd, mib)}.

        None without a card; empty when nvidia-smi fails.
        """
        if not shutil.which("nvidia-smi"):
            return None
        try:
            card = ElementTree.fromstring(output("nvidia-smi", "-q", "-x") or "").find("gpu")
            total, foreign = (mib(card.findtext(f"fb_memory_usage/{name}"))
                              for name in ("total", "used"))
        except (AttributeError, ElementTree.ParseError, ValueError):
            return {}
        pids = {}
        for app in card.iterfind("processes/process_info"):
            raw_pid, taken = app.findtext("pid"), app.findtext("used_memory")
            if not raw_pid or not raw_pid.isdigit():
                continue
            pid = int(raw_pid)
            group = proc(pid, "cgroup")
            cmd = proc(pid, "cmdline")
            used = mib(taken) if taken and taken[0].isdigit() else 0
            unit = os.path.basename(group.decode(errors="replace").strip())
            if b"telperion" in cmd + group and used:
                foreign -= used
            pids[pid] = (unit, cmd, used)
        return {"total": total, "foreign": foreign, "pids": pids}

    def card_busy(self):
        """Per-pid SM % from nvidia-smi pmon; {} without a card, None when pmon fails."""
        if not shutil.which("nvidia-smi"):
            return {}
        text = output("nvidia-smi", "pmon", "-c", "1")
        if text is None:
            return None
        busy = {}
        for line in text.splitlines():
            cols = line.split()
            if len(cols) >= 4 and cols[0].isdigit() and cols[1].isdigit() and cols[3].isdigit():
                busy[int(cols[1])] = int(cols[3])
        return busy

    def start_guard(self, files, pid, my_born, token, deadline):
        """Transient unit outside the asking scope that thaws if `quiet` dies or expires."""
        unit = f"telperion-quiet-guard-{pid}.service"
        env_flags = []
        for k in ("TELPERION_HEAVY_STATE", "XDG_RUNTIME_DIR", "XDG_STATE_HOME", "PATH"):
            if k in os.environ:
                val = os.environ[k]
                if k != "PATH" and val:
                    val = str(Path(val).resolve())
                env_flags.append(f"--setenv={k}={val}")
        done = subprocess.run(
            ["systemd-run", "--user", "--collect", "--quiet", "--expand-environment=no",
             f"--unit={unit}", *env_flags,
             sys.executable, os.path.abspath(__file__),
             "_thaw", str(pid), f"{my_born:.6f}", token, f"{deadline:.3f}"],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return unit if done.returncode == 0 else None

    def stop_guard(self, unit):
        if unit:
            output("systemctl", "--user", "stop", unit)
            output("systemctl", "--user", "reset-failed", unit)


def mib(text):
    """The number in nvidia-smi's `1234 MiB`."""
    return int(text.split()[0])


def read_int(path):
    try:
        return int(path.read_text())
    except (OSError, TypeError, ValueError):
        return None


def output(*command):
    """What a command prints; None when it fails."""
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    return done.stdout if done.returncode == 0 else None


def say(text):
    print(f"telperion-heavy: {text}", file=sys.stderr, flush=True)


# Processes

def proc(pid, name):
    try:
        return Path(f"/proc/{int(pid)}/{name}").read_bytes()
    except (OSError, ValueError):
        return b""


def born(pid):
    """Seconds from boot to a process's start, which also tells a reused pid apart."""
    stat = proc(pid, "stat")
    if not stat:
        return None
    return int(stat[stat.rindex(b")") + 2:].split()[19]) / os.sysconf("SC_CLK_TCK")


def worktree(folder):
    return str(next((at for at in (folder, *folder.parents) if (at / ".git").exists()), folder))


# Tickets

def save_as(path, text):
    """Writes the file whole or not at all."""
    path.with_suffix(".new").write_text(text)
    os.replace(path.with_suffix(".new"), path)


def save(files, job):
    save_as(files.jobs / f"{job['pid']}.json", json.dumps(job))


def tickets(files, scopes):
    """Every job in the queue or running, oldest first; a dead job's ticket is removed."""
    jobs = []
    for path in files.jobs.glob("*.json"):
        try:
            job = json.loads(path.read_text())
        except (OSError, ValueError):
            continue
        # A job whose queue process was killed still holds what its scope holds.
        if born(job["pid"]) == job["born"] or (job["state"] == "running" and job["unit"] in scopes):
            jobs.append(job)
        else:
            path.unlink(missing_ok=True)
    return sorted(jobs, key=lambda job: (job["since"], job["pid"]))


def job_key(job):
    return f"{job['pid']} {job['born']}"  # a later process with this pid is another job


def next_in_force(files, waiting=None):
    """Job key pinned by `next`, if valid and (when given) still waiting."""
    key = read_json(files.next).get("key")
    if not isinstance(key, str) or not key:
        return None
    if waiting is not None and not any("born" in job and job_key(job) == key for job in waiting):
        return None
    return key


def turn_of(job):
    """When this job's turn counts from: its parent queued job's turn, else its own arrival."""
    origin = job.get("origin")
    if isinstance(origin, (int, float)) and math.isfinite(origin) and 0 < origin <= job["since"]:
        return origin
    return job["since"]


def inherited_since(now, env=os.environ):
    """Parent queued job's turn time from TELPERION_HEAVY_SINCE, when valid and not in the future."""
    raw = env.get("TELPERION_HEAVY_SINCE")
    if not raw:
        return None
    try:
        value = float(raw)
    except ValueError:
        return None
    return value if math.isfinite(value) and 0 < value <= now else None


def in_order(jobs, next_key=None):
    """Waiting jobs in serving order: the pinned `next` job first, then oldest turn first."""
    return sorted(
        jobs,
        key=lambda job: (
            0 if next_key and "born" in job and job_key(job) == next_key else 1,
            turn_of(job), job["since"], job["pid"],
        ),
    )


# Admission

def work_key(command, worktree_path=None, *, keep_slice=False):
    """What names the same work across worktrees, slices, hashes and file arguments."""
    text = command
    if worktree_path and len(worktree_path) > 1:
        text = re.sub(re.escape(worktree_path) + r"(?=$|/|\s)", "<WT>", text)
    text = WORKTREE_RE.sub("<WT>", text)
    if not keep_slice:
        text = SLICE_RE.sub(r"slice:*/\1", text)
    text = HASH_RE.sub("-<HASH>", text)
    tokens = text.split()
    out, i = [], 0
    if tokens[:1] == ["env"]:
        out.append("env")
        i = 1
        while i < len(tokens) and "=" in tokens[i]:
            name, value = tokens[i].split("=", 1)
            out.append(f"{name}=*" if "/" in value or value.isdigit() else tokens[i])
            i += 1
    if i < len(tokens):
        head = tokens[i]
        base = os.path.basename(head)
        i += 1
        if base in INTERPRETERS:
            out.append(base)
            if i < len(tokens) and not tokens[i].startswith("-"):
                out.append(tokens[i])
                i += 1
                is_script = True
            else:
                is_script = False
        else:
            out.append(head)
            is_script = "/" in head
        if is_script:
            for token in tokens[i:]:
                if "/" in token or token.endswith(DATA_EXTS):
                    if out[-1] != "<ARG>":
                        out.append("<ARG>")
                else:
                    out.append(token)
            return " ".join(out)
    out.extend(tokens[i:])
    return " ".join(out)


def add_history(history, lines):
    """Records qualifying finished runs by their work key and per-slice key."""
    for line in lines:
        command = line.get("command")
        if not command:
            continue
        if line.get("exit", 0) != 0 and (line.get("ran") or 0) < SHORT_FAIL:
            continue
        key = work_key(command, line.get("worktree"))
        history.setdefault(key, deque(maxlen=HISTORY)).append(line)
        part = work_key(command, line.get("worktree"), keep_slice=True)
        if part != key:
            history.setdefault(part, deque(maxlen=HISTORY)).append(line)


def estimate(history, job):
    """Expected (mem_gb, vram_gb) from past runs of the same work."""
    runs = history.get(work_key(job["command"], job.get("worktree")), ())
    ram_peaks = [run["peak_gb"] for run in runs if run.get("peak_gb") is not None]
    mem = min(job["mem"], max(MIN_RAM, max(ram_peaks) * MARGIN)) if ram_peaks else float(job["mem"])
    vram = float(job["vram"])
    if job.get("card"):
        part_runs = history.get(work_key(job["command"], job.get("worktree"), keep_slice=True), ())
        gpu_peaks = ([run["peak_gpu_gb"] for run in part_runs if run.get("peak_gpu_gb") is not None]
                     or [run["peak_gpu_gb"] for run in runs if run.get("peak_gpu_gb") is not None])
        if gpu_peaks:
            vram = min(vram, max(MIN_VRAM, max(gpu_peaks) * MARGIN))
    return round(mem, 3), round(vram, 3)


def need_mem(job):
    return float(job.get("need_mem", job["mem"]))


def need_vram(job):
    return float(job.get("need_vram", job["vram"]))


def counted_mem(job, scope, now, paused=0.0):
    """GB of memory a running job is counted for; lowers once settled and steady."""
    cap = scope["max"] / GB
    if not job:
        return cap
    est = min(cap, need_mem(job))
    peak = max(job.get("peak_gb") or 0.0, scope.get("peak", scope["now"]) / GB)
    if peak > est:
        return min(cap, peak)
    started, peak_at = job.get("started"), job.get("peak_at")
    if now is not None and started is not None and peak_at is not None:
        paused_since_peak = max(0.0, paused - float(job.get("peak_paused") or 0.0))
        if (now - started - paused >= SETTLE
                and now - peak_at - paused_since_peak >= STEADY
                and peak <= (job.get("peak_gb") or 0.0) + 0.064):
            return min(est, max(MIN_RAM, peak * RUN_MARGIN))
    return est


def room(desk, scopes, running=(), now=None, files=None):
    """GB free for new jobs: running jobs may still grow into what they are counted for."""
    by_unit = {job["unit"]: job for job in running if "unit" in job}
    promised = sum(max(0.0, counted_mem(by_unit.get(unit), scope, now,
                                        own_paused(by_unit[unit], files, now) if unit in by_unit else 0.0) * GB
                       - scope["now"])
                   for unit, scope in scopes.items())
    return (desk.memory()[1] - promised) / GB - RESERVE


def counted_vram(job, now_mib, now, paused=0.0):
    """GB of video memory a running card job is counted for."""
    est = need_vram(job)
    peak = max(job.get("gpu_peak_gb") or 0.0, now_mib / 1024)
    if peak > est:
        return peak
    started, peak_at = job.get("started"), job.get("gpu_peak_at")
    if now is not None and started is not None and peak_at is not None and peak > 0:
        paused_since_peak = max(0.0, paused - float(job.get("gpu_peak_paused") or 0.0))
        if (now - started - paused >= GPU_SETTLE
                and now - peak_at - paused_since_peak >= GPU_STEADY
                and peak <= (job.get("gpu_peak_gb") or 0.0) + 0.064):
            return min(est, max(MIN_VRAM, peak * RUN_MARGIN))
    return est


def unclaimed(card, running, now=None, files=None):
    """The card's reading, its free memory less what running card jobs may still take."""
    if not card:
        return card
    promised = sum(max(0.0, counted_vram(job, card["scopes"].get(job["unit"], 0), now,
                                         own_paused(job, files, now)) * 1024
                       - card["scopes"].get(job["unit"], 0))
                   for job in running if job.get("card"))
    return {**card, "free": card["free"] - promised}


def job_label(job):
    return f"job {job['pid']}" if "pid" in job else job.get("unit", "another job")


def card_refusal(job, card, behind=None, orig_free=None):
    if card is None:
        return None
    if not card:
        return "card memory: nvidia-smi gives no reading"
    if card["foreign"] * 2 >= card["total"]:
        return "card memory: other programs use half of it"
    need = (need_vram(job) + 1) * 1024
    if card["free"] < need:
        if behind is not None and orig_free is not None and orig_free >= need:
            return f"behind {job_label(behind)}"
        return f"card memory: {max(0, card['free']) / 1024:.1f} GB free of {need / 1024:g}"
    return None


def refusal(waiting, me, free, card, now=None, *, next_key=None):
    """Why the job with pid `me` cannot start yet; None when it can.

    `waiting` is in serving order. Earlier jobs that can start right now, and
    the single job pinned by `next`, keep what they need from jobs behind them;
    any other blocked job may be passed by a later job that fits.
    """
    orig_free = free
    orig_card_free = card["free"] if card else None
    mem_behind = card_behind = None
    for job in waiting:
        mem, vram = need_mem(job), need_vram(job)
        short = free < mem
        why = []
        if short:
            if mem_behind is not None and orig_free >= mem:
                why.append(f"behind {job_label(mem_behind)}")
            else:
                why.append(f"memory: {max(0, free):.0f} GB free of {mem:g}")
        c_why = card_refusal(job, card, card_behind, orig_card_free) if job["card"] else None
        if c_why and c_why not in why:
            why.append(c_why)
        if job["pid"] == me:
            return ", ".join(why) or None
        pinned = next_key is not None and "born" in job and job_key(job) == next_key
        if why and not pinned:
            continue
        free -= mem
        if mem_behind is None:
            mem_behind = job
        if job["card"] and card:
            card = {**card, "free": card["free"] - vram * 1024}
            if card_behind is None:
                card_behind = job
    raise LookupError(f"job {me} has no ticket")


def lock(path, tries=1, how=fcntl.LOCK_EX):
    """The locked file, which no command inherits; None when another process has it."""
    held = open(path, "a")
    for left in reversed(range(tries)):
        try:
            fcntl.flock(held, how | fcntl.LOCK_NB)
            return held
        except BlockingIOError:
            time.sleep(0.05 if left else 0)
    held.close()
    return None


def advice(lines, job):
    """What to ask for, when that is over twice the peak of the command's last RUNS runs."""
    key = work_key(job["command"], job.get("worktree"))
    runs = [line for line in lines if line.get("command") and work_key(line["command"], line.get("worktree")) == key][-RUNS:]
    said = []
    for name, asked, key_name, flag in (("memory", job["mem"], "peak_gb", ""),
                                        ("video memory", job["vram"], "peak_gpu_gb", "--gpu ")):
        peaks = [run.get(key_name) for run in runs]
        if len(peaks) < RUNS or None in peaks:
            continue
        enough = max(1, math.ceil(max(peaks) * MARGIN))
        if asked > 2 * max(peaks) and enough < asked:
            said.append(f"{asked} GB of {name} asked, at most {max(peaks):.1f} used in the last "
                        f"{RUNS} runs: ask for {flag}{enough}")
    return "; ".join(said)


# One job

class Stopped(Exception):
    """The queue process was told to end."""


SIGNALS = (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)


def ignore_signals():
    for each in SIGNALS:
        signal.signal(each, signal.SIG_IGN)


def keeper(unit):
    """Ends a card job's scope when this process does, killed or not."""
    told, end = os.pipe()
    pid = os.fork()
    if pid:
        os.close(told)
        return pid, end
    try:
        os.setsid()  # a kill of the job's process group leaves it
        ignore_signals()
        os.close(end)
        os.read(told, 1)
        end_scope(unit)
    finally:
        os._exit(0)


def end_scope(unit):
    """TERM to every process left in the scope, KILL after KILL_AFTER seconds."""
    output("systemctl", "--user", "thaw", unit)  # systemd refuses to stop a frozen scope
    output("systemctl", "--user", "stop", unit)
    output("systemctl", "--user", "reset-failed", unit)  # one ended by its limit stays listed


def die_with(parent):
    """For a new child: the kernel kills it when `parent` dies, also while it still starts."""
    prctl = ctypes.CDLL(None).prctl

    def ask():
        prctl(1, signal.SIGKILL)  # PR_SET_PDEATHSIG
        if os.getppid() != parent:
            os._exit(1)
    return ask


class Run:
    """One job from its ticket to its line in the log."""

    def __init__(self, desk, files, options, command):
        self.desk, self.files, self.command = desk, files, command
        self.threads = options.threads
        self.keeper = self.child = self.scope = self.peak = self.gpu_peak = None
        self.peak_at = self.gpu_peak_at = None
        self.saved_peak = self.saved_gpu_peak = self.peak_paused = self.gpu_peak_paused = 0.0
        self.history, self.log_pos = {}, 0
        self.wait_mem = self.wait_card = self.wait_order = 0.0
        self.starting, self.stopped = False, None
        self.uses = []
        pause_budget = (min(PAUSE_BUDGET_MINUTES * MINUTE, options.minutes * MINUTE)
                        if options.card else PAUSE_BUDGET_MINUTES * MINUTE)
        self.job = {
            "pid": os.getpid(), "born": born(os.getpid()), "since": desk.now(), "state": "waiting",
            "unit": f"telperion-heavy-{os.getpid()}.scope", "worktree": worktree(Path.cwd()),
            "command": " ".join(command), "mem": options.mem, "card": options.card,
            "share": options.card, "vram": options.gpu,
            "minutes": options.minutes if options.card else None,
            "pause_budget": pause_budget,
            "detached": os.environ.pop("TELPERION_DETACHED", None),  # not for the jobs it starts
        }
        origin = inherited_since(self.job["since"])
        if origin is not None:
            self.job["origin"] = origin

    def refresh_history(self):
        lines, self.log_pos = log_lines(self.files, self.log_pos)
        if not lines and "need_mem" in self.job:
            return lines
        add_history(self.history, lines)
        mem, vram = estimate(self.history, self.job)
        changed = self.job.get("need_mem") != mem or self.job.get("need_vram") != vram
        self.job.update(need_mem=mem, need_vram=vram)
        if changed and self.job["state"] == "waiting" and (self.files.jobs / f"{self.job['pid']}.json").exists():
            save(self.files, self.job)
        return lines

    def stop(self, number, _frame):
        self.stopped = number
        if not self.starting:
            ignore_signals()
            raise Stopped(number)

    def __call__(self):
        for each in SIGNALS:
            if signal.getsignal(each) != signal.SIG_IGN:  # nohup stays nohup
                signal.signal(each, self.stop)
        code = 1
        try:
            lines = self.refresh_history()
            save(self.files, self.job)
            told = advice(lines, self.job)
            if told:
                say(told)
            self.wait_turn()
            code = self.follow()
        except Stopped as stopped:
            code = 128 + stopped.args[0]
            if self.child:
                self.child.terminate()
                end_scope(self.job["unit"])
        except SystemExit as refused:
            code = refused.code
            raise
        finally:
            self.close(code)
        return code

    def record_wait(self, kind, dt):
        if not kind or dt <= 0:
            return
        if kind == "mem":
            self.wait_mem += dt
        elif kind == "card":
            self.wait_card += dt
        elif kind == "both":
            self.wait_mem += dt / 2
            self.wait_card += dt / 2
        else:
            self.wait_order += dt

    def wait_turn(self):
        told, last, last_kind = None, self.job["since"], "order"
        while True:
            # Held only while looking and starting, so no job waits behind another's wait.
            queue = lock(self.files.queue, tries=20)
            why, kind, save_why = "the queue: held by a measurement or a starting job", "order", False
            if queue:
                try:
                    why, kind, save_why = self.look()
                    now = self.desk.now()
                    self.record_wait(last_kind, now - last)
                    last = now
                    if why is None:
                        return self.start()
                finally:  # unlocked by name: the keeper forked in start() has this file too
                    fcntl.flock(queue, fcntl.LOCK_UN)
                    queue.close()
            else:
                now = self.desk.now()
                self.record_wait(last_kind, now - last)
                last = now
            last_kind = kind
            if told is None or now - told >= 30:
                told = now
                say(f"waiting for {why} {time.strftime('%T')}")
            if save_why and why != self.job.get("why"):
                self.job["why"] = why
                save(self.files, self.job)
            time.sleep(POLL)

    def look(self):
        self.refresh_history()
        scopes = self.desk.scopes()
        if scopes is None:
            return "systemd: it does not say what is running", "order", False
        now = self.desk.now()
        jobs = tickets(self.files, scopes)
        waiting_raw = [job for job in jobs if job["state"] == "waiting"]
        running = [job for job in jobs if job["state"] == "running"]
        running_card = [job for job in running if job["card"]]
        card = None
        if any(job["card"] for job in waiting_raw):
            card = self.desk.card()
            if card and self.job["card"] and card["total"] < (self.job["vram"] + 1) * 1024:
                say(f"error: {self.job['vram']} GB of video memory asked, more than the card can free")
                raise SystemExit(2)
        free = room(self.desk, scopes, running, now, files=self.files)
        card_left = unclaimed(card, running_card, now, files=self.files)
        next_key = next_in_force(self.files, waiting_raw)
        waiting = in_order(waiting_raw, next_key)
        why = refusal(waiting, self.job["pid"], free, card_left, now, next_key=next_key)
        kind = None
        if why is not None:
            solo = refusal([self.job], self.job["pid"], free, card_left, now)
            if solo is None:
                kind = "order"
            else:
                has_mem = solo.startswith("memory:")
                has_card = "card memory:" in solo
                kind = "both" if has_mem and has_card else "mem" if has_mem else "card"
        return why, kind, True

    def start(self):
        job = self.job
        say(f"go {time.strftime('%T')}" + (
            f", with the card for {job['minutes']} minutes at most" if job["card"] else ""))
        job.update(state="running", started=self.desk.now(), why=None)
        save(self.files, job)
        if read_json(self.files.next).get("key") == job_key(job):
            self.files.next.unlink(missing_ok=True)
        rules = [f"MemoryMax={job['mem']}G", "MemorySwapMax=0", "CPUWeight=20", "IOWeight=20",
                 f"TimeoutStopSec={KILL_AFTER}"]
        env = {k: v for k, v in os.environ.items() if k != "TELPERION_CARD"}
        env["TELPERION_HEAVY_SINCE"] = str(turn_of(job))
        for name in ("RAYON_NUM_THREADS", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS"):
            env[name] = str(self.threads)
        if job["card"]:
            extra = job["pause_budget"] + KILL_AFTER
            rules.append(f"RuntimeMaxSec={job['minutes'] * MINUTE + extra}")
            env["TELPERION_CARD"] = "1"  # tells ue-visual-qa.sh and quiet.rs it runs inside a card job
            self.keeper = keeper(job["unit"])
        self.starting = True  # a signal now waits until the scope can be ended
        # The command goes through as written: systemd-run would fill in ${X} and $$ itself.
        # No standard input, as before: codex and others wait on an open one.
        self.child = subprocess.Popen(
            ["systemd-run", "--user", "--scope", "--quiet", "--expand-environment=no",
             # Uncollected, a scope ended by its time limit stays to say so.
             *([] if job["card"] else ["--collect"]), f"--unit={job['unit']}",
             *(part for rule in rules for part in ("-p", rule)),
             "nice", "-n", "10", *self.command],
            env=env, stdin=subprocess.DEVNULL,
            preexec_fn=die_with(os.getpid()) if job["card"] else None)
        # The next job may look once this one's memory counts.
        while not self.scope and self.child.poll() is None:
            time.sleep(0.05)
            self.scope = (self.desk.scopes() or {}).get(job["unit"])
        self.starting = False
        if self.stopped:
            self.stop(self.stopped, None)

    def sample_peaks(self):
        """Records cumulative RAM and GPU peak changes into the ticket."""
        dirty = False
        if self.peak is not None and (
                self.job.get("peak_at") != self.peak_at
                or self.peak / GB - self.saved_peak >= 0.064):
            self.saved_peak = self.peak / GB
            self.job.update(peak_gb=round(self.saved_peak, 3), peak_at=self.peak_at,
                            peak_paused=round(self.peak_paused, 3))
            dirty = True
        if self.job["card"]:
            card = self.desk.card()
            if card:
                taken = card["scopes"].get(self.job["unit"], 0)
                if self.gpu_peak is None or taken > self.gpu_peak:
                    self.gpu_peak = taken
                    if taken > 0:
                        self.gpu_peak_at = self.desk.now()
                        self.gpu_peak_paused = own_paused(self.job, self.files, self.gpu_peak_at)
                if self.gpu_peak and (
                        self.job.get("gpu_peak_at") != self.gpu_peak_at
                        or self.gpu_peak / 1024 - self.saved_gpu_peak >= 0.064):
                    self.saved_gpu_peak = self.gpu_peak / 1024
                    self.job.update(gpu_peak_gb=round(self.saved_gpu_peak, 3),
                                    gpu_peak_at=self.gpu_peak_at,
                                    gpu_peak_paused=round(self.gpu_peak_paused, 3))
                    dirty = True
                if card["use"] is not None:
                    self.uses.append(card["use"])
        if dirty:
            save(self.files, self.job)

    def follow(self):
        """Waits for the command; its exit code, or LIMIT_EXIT at the time limit."""
        begun, sample, timed_out = time.monotonic(), 1, False
        limit_s = self.job["minutes"] * MINUTE if self.job["card"] else None
        key = job_key(self.job)
        while True:
            self.read_peak()
            try:
                code = self.child.wait(timeout=0.25)
                break
            except subprocess.TimeoutExpired:
                pass
            if limit_s is not None:
                now = self.desk.now()
                active = now - self.job["started"] - paused_seconds(self.files, key, now)
                if active >= limit_s and self.child.poll() is None:
                    timed_out = True
                    end_scope(self.job["unit"])
                    if self.child.poll() is None:
                        self.child.terminate()
                    code = self.child.wait()
                    break
            if time.monotonic() - begun >= sample:
                sample += POLL
                if not is_paused(self.files, self.job["unit"]):
                    self.sample_peaks()
        result = output("systemctl", "--user", "show", self.job["unit"], "-p", "Result")
        self.job["limit"] = timed_out or result == "Result=timeout\n"
        code = code if code >= 0 else 128 - code
        if self.job["limit"]:
            minutes = self.job["minutes"]
            say(f"ENDED BY ITS TIME LIMIT: {minutes} minutes with the card. The whole job was "
                f"stopped. --minutes N asks for more, at most {MOST_MINUTES}.")
            return LIMIT_EXIT
        if code >= 128:
            # A kill at the memory cap is easy to miss behind a pipe.
            say(f"KILLED (exit {code}, signal {code - 128}): likely the {self.job['mem']} GB cap")
        return code

    def read_peak(self):
        """The scope and its peak vanish with its last process, so it is read all along."""
        peak = read_int(self.scope["group"] / "memory.peak") if self.scope else None
        if peak is None:
            return
        if self.peak is None or peak > self.peak:
            self.peak = peak
            self.peak_at = self.desk.now()
            self.peak_paused = own_paused(self.job, self.files, self.peak_at)

    def close(self, code):
        ignore_signals()
        job = self.job
        if self.child:
            if self.keeper:  # it ends the helpers left behind
                os.close(self.keeper[1])
                os.waitpid(self.keeper[0], 0)
            now = self.desk.now()
            waited = round(job["started"] - job["since"])
            raw = [self.wait_mem, self.wait_card, self.wait_order]
            splits = [round(v) for v in raw]
            diff = waited - sum(splits)
            if diff and waited > 0:
                best = max(range(3), key=lambda idx: raw[idx])
                splits[best] = max(0, splits[best] + diff)
            paused = paused_seconds(self.files, job_key(job), now)
            line = {
                "ended": round(now), "worktree": job["worktree"], "command": job["command"],
                "waited": waited,
                "wait_mem": splits[0], "wait_card": splits[1], "wait_order": splits[2],
                "ran": max(0, round(now - job["started"] - paused)),
                "paused": round(paused),
                "asked_gb": job["mem"], "peak_gb": self.peak and round(self.peak / GB, 3),
                "card": job["card"], "share": job["card"], "asked_gpu_gb": job["vram"],
                "peak_gpu_gb": None if self.gpu_peak is None else round(self.gpu_peak / 1024, 2),
                "exit": code, "limit": job.get("limit", False),
                "card_use": round(sum(self.uses) / len(self.uses)) if self.uses else None,
            }
            with open(self.files.log, "a") as log:
                log.write(json.dumps(line) + "\n")
        if job["detached"]:
            save_as(self.files.detached / f"{job['detached']}.exit", str(code))
        (self.files.jobs / f"{job['pid']}.json").unlink(missing_ok=True)


# Detached jobs, cancel, next

def detach(files, argv):
    """This same call without --detach, as a service of the user's manager."""
    unit = f"telperion-detached-{time.strftime('%m%d-%H%M%S')}-{os.getpid()}"
    log = files.detached / f"{unit}.log"
    log.touch()
    os.environ["TELPERION_DETACHED"] = unit
    own = argv[:argv.index("--")]
    own.remove("--detach")
    done = subprocess.run(
        ["systemd-run", "--user", "--collect", "--quiet", "--same-dir", "--expand-environment=no",
         f"--unit={unit}", "-p", f"StandardOutput=append:{log}", "-p", "StandardError=inherit",
         *(f"--setenv={name}" for name in os.environ if re.fullmatch(r"[A-Za-z_]\w*", name)),
         sys.executable, os.path.abspath(__file__), *own, *argv[argv.index("--"):]])
    if done.returncode == 0:
        print(unit)
        say(f"its output goes to {log}")
    return done.returncode


def wait(files, unit):
    """Waits for a detached job; its exit code."""
    unit = unit.removesuffix(".service")
    ended = files.detached / f"{unit}.exit"
    if not ended.with_suffix(".log").exists():
        say(f"no detached job {unit}")
        return 2
    while not ended.exists():
        if not output("systemctl", "--user", "is-active", unit) and not ended.exists():
            say(f"{unit} was killed and left no exit code")
            return 1
        time.sleep(1)
    return int(ended.read_text())


def cancel(desk, files, number):
    """Ends the job whose queue process is `number`, waiting or running."""
    job = next((job for job in tickets(files, desk.scopes() or {}) if job["pid"] == number), None)
    if not job:
        say(f"no job {number}; `telperion-heavy status` lists them")
        return 1
    try:
        queue = os.pidfd_open(number)  # holds on to this process, should the number be reused
        alive = born(number) == job["born"]
    except ProcessLookupError:
        alive = False
    if alive:
        signal.pidfd_send_signal(queue, signal.SIGTERM)
    else:  # its queue process was killed, and only the scope is left
        end_scope(job["unit"])
    print(f"ended {number}: {short(job)}")
    return 0


def set_next(desk, files, args):
    """Pins one waiting job to go next, or clears the pin."""
    if args != ["clear"] and (len(args) != 1 or not args[0].isdigit()):
        say("usage: telperion-heavy next <number|clear>")
        return 2
    held = lock(files.queue, tries=20)
    if not held:
        say("queue busy; try again")
        return 1
    try:
        if args == ["clear"]:
            files.next.unlink(missing_ok=True)
            print("next cleared")
            return 0
        number = int(args[0])
        jobs = tickets(files, desk.scopes() or {})
        job = next((job for job in jobs if job["pid"] == number and job["state"] == "waiting"), None)
        if not job:
            say(f"no waiting job {number}; `telperion-heavy status` lists them")
            return 1
        save_as(files.next, json.dumps({"key": job_key(job)}))
        print(f"next  {number}: {short(job)}")
        return 0
    finally:
        fcntl.flock(held, fcntl.LOCK_UN)
        held.close()


# Reports

def minutes(seconds):
    return f"{seconds / MINUTE:.0f} min"


def ratio_text(waited, ran):
    if ran > 0:
        return f"{waited / ran:.2f}"
    return "inf" if waited > 0 else "0.00"


def tilde(path):
    home = str(Path.home())
    return "~" + path[len(home):] if path.startswith(home) else path


def short(job, width=90):
    command = " ".join(job["command"].split())
    return f"{tilde(job['worktree'])}: {command if len(command) <= width else command[:width - 1] + '…'}"


def log_lines(files, start=0):
    """The log's whole lines from byte `start`, and the byte after them."""
    try:
        with open(files.log, "rb") as log:
            log.seek(start)
            text = log.read()
    except OSError:
        return [], start
    text = text[:text.rfind(b"\n") + 1]
    lines = []
    for line in text.splitlines():
        try:
            lines.append(json.loads(line))
        except ValueError:
            pass  # a crash of the desk spoiled it, and no job may fail for that
    return lines, start + len(text)


def status(desk, files):
    scopes, card, now = desk.scopes() or {}, desk.card(), desk.now()
    jobs = tickets(files, scopes)
    running = [job for job in jobs if job["state"] == "running"]
    waiting_raw = [job for job in jobs if job["state"] == "waiting"]
    next_key = next_in_force(files, waiting_raw)
    q_state = read_json(files.quiet_state)
    paused_units = set(q_state.get("units", ())) if q_state else set()
    by_unit = {job["unit"]: job for job in jobs if "unit" in job}
    owner_unit = q_state.get("owner") if q_state else None
    quiet_by = (job_label(by_unit[owner_unit]) if owner_unit in by_unit else owner_unit) if owner_unit else None
    use = f"{card['use']} % in use" if card and card["use"] is not None else "use unknown"
    free = room(desk, scopes, running, now, files=files)
    print(f"Memory: {max(0, free):.0f} GB free for new jobs")
    holders = [job for job in running if job["card"]]
    card_left = unclaimed(card, holders, now, files=files)
    running_units = {job["unit"] for job in running if "unit" in job}
    q_pid = q_state.get("pid") if q_state else None
    q_live = bool(q_state and isinstance(q_pid, int) and born(q_pid) == q_state.get("born")
                  and now < q_state.get("deadline", 0))
    quiet_note = (f" (quiet for {quiet_by})"
                  if quiet_by and (paused_units & running_units or (q_live and owner_unit in running_units))
                  else "")
    card_who = f"shared by {len(holders)}" if holders else "free"
    print(f"Card: {card_who}{quiet_note}, {use}")
    ordered_wait = in_order(waiting_raw, next_key)
    for state, title, some in (("running", "Running", running), ("waiting", "Waiting", ordered_wait)):
        print(f"{title}: {len(some) or 'none'}")
        for job in some:
            pinned = state == "waiting" and next_key is not None and job_key(job) == next_key
            wants = "next, " if pinned else ""
            wants += f"{job['mem']:.0f} GB"
            if job["card"]:
                wants += f" + card, {job['vram']} GB of it"
            if "started" in job:
                took = minutes(max(0.0, now - job["started"] - own_paused(job, files, now)))
                if job.get("minutes"):
                    took += f" of {job['minutes']}"
            else:
                took = minutes(now - job["since"])
            paused_note = ""
            if state == "running" and job.get("unit") in paused_units:
                paused_note = f", paused by {quiet_by}" if quiet_by else ", paused"
            reason = (refusal(ordered_wait, job["pid"], free, card_left, now, next_key=next_key)
                      if state == "waiting" else None)
            why = f", for {reason}" if reason else ""
            unit = f" [{job['detached']}]" if job.get("detached") else ""
            print(f"  {job['pid']}: {wants}, {took}{paused_note}{why}  {short(job)}{unit}")
    pinned_job = next((job for job in ordered_wait if next_key and job_key(job) == next_key), None)
    print(f"Next: job {pinned_job['pid']}" if pinned_job else "Next: none")


def today(desk, files):
    midnight = time.mktime((*time.localtime(desk.now())[:3], 0, 0, 0, 0, 0, -1))
    sums, by_hour = {}, {}
    tot_wait = tot_ran = wait_mem = wait_card = wait_order = unsplit = 0
    for line in log_lines(files)[0]:
        if line["ended"] >= midnight:
            waited, ran = line["waited"], line["ran"]
            row = sums.setdefault(line["worktree"], [0, 0, 0])
            for at, value in enumerate((waited, ran, 1)):
                row[at] += value
            hour = time.localtime(line["ended"]).tm_hour
            hrow = by_hour.setdefault(hour, [0, 0, 0])
            for at, value in enumerate((waited, ran, 1)):
                hrow[at] += value
            tot_wait += waited
            tot_ran += ran
            if "wait_mem" in line:
                wait_mem += line["wait_mem"]
                wait_card += line.get("wait_card", 0)
                wait_order += line.get("wait_order", 0)
            else:
                unsplit += waited
    print("Finished today, longest wait first")
    extra = f", older {minutes(unsplit)}" if unsplit else ""
    print(f"Total waited: {minutes(tot_wait)} "
          f"(memory {minutes(wait_mem)}, card {minutes(wait_card)}, order {minutes(wait_order)}{extra})")
    print(f"Waited per minute run: {ratio_text(tot_wait, tot_ran)} "
          f"({minutes(tot_wait)} waited / {minutes(tot_ran)} run)")
    if by_hour:
        print("By hour:")
        for hour, (waited, ran, count) in sorted(by_hour.items()):
            print(f"  {hour:02d}:00  {ratio_text(waited, ran)} min/min  "
                  f"(waited {minutes(waited)}, ran {minutes(ran)}, {count} jobs)")
    if sums:
        print("By worktree:")
        for place, (waited, ran, count) in sorted(sums.items(), key=lambda item: -item[1][0]):
            print(f"  waited {minutes(waited)}, ran {minutes(ran)}, {count} jobs  {place}")


class Watch:
    """Finds what needs a person; each thing is told once."""

    def __init__(self, files):
        self.files, self.told = files, set()
        self.read = log_lines(files)[1]

    def step(self, jobs, now):
        for job in jobs:
            name = (job["unit"], job["state"])
            if job["state"] == "waiting":
                waited = now - job["since"]
                if waited > WATCH_WAIT * MINUTE and name not in self.told:
                    self.told.add(name)
                    yield f"waits {minutes(waited)} for {job.get('why')}: {short(job)}"
        ended, self.read = log_lines(self.files, self.read)
        for line in ended:
            if line["limit"]:
                yield f"ended by its time limit after {minutes(line['ran'])}: {short(line)}"


def watch(desk, files):
    watcher = Watch(files)
    while True:
        for line in watcher.step(tickets(files, desk.scopes() or {}), desk.now()):
            print(line, flush=True)
        time.sleep(SAMPLE)


# Quiet windows

def read_json(path):
    try:
        data = json.loads(path.read_text())
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError):
        return {}


def paused_seconds(files, key, now):
    """Total seconds job `key` has spent paused: live state read before committed totals
    (reverse of commit order) so a concurrent transition never drops or double-counts a window."""
    state = read_json(files.quiet_state)
    entry = read_json(files.pauses).get(key)
    total = float(entry.get("total", 0.0)) if isinstance(entry, dict) else 0.0
    last_token = entry.get("token") if isinstance(entry, dict) else None
    keys = state.get("keys") if isinstance(state.get("keys"), dict) else {}
    in_live = key in keys.values()
    if (state and in_live and state.get("token") != last_token
            and isinstance(state.get("since"), (int, float))):
        cap = state.get("deadline", now) + 1.0
        total += max(0.0, min(now, cap) - state["since"])
    return total


def own_paused(job, files, now):
    """Seconds `job` itself spent paused (for running time, settlement and status)."""
    if files is None or now is None or "pid" not in job or "born" not in job:
        return 0.0
    return paused_seconds(files, job_key(job), now)


def is_paused(files, unit):
    return unit in read_json(files.quiet_state).get("units", ())


def commit_pause(files, state, now, units_done, active_keys=()):
    """Adds this quiet window's paused seconds to pauses.json (idempotent per token)."""
    pauses = read_json(files.pauses)
    token = state.get("token")
    keys = state.get("keys") if isinstance(state.get("keys"), dict) else {}
    cap = state.get("deadline", now) + 1.0
    dur = max(0.0, min(now, cap) - state.get("since", now))
    for unit in units_done:
        key = keys.get(unit)
        if not key:
            continue
        entry = pauses.get(key) if isinstance(pauses.get(key), dict) else {}
        if entry.get("token") != token:
            pauses[key] = {"total": round(float(entry.get("total", 0.0)) + dur, 3),
                           "token": token, "at": round(now, 3)}
    keep = set(active_keys)
    pruned = {k: e for k, e in pauses.items()
              if isinstance(e, dict) and (k in keep or now - float(e.get("at", 0)) <= 60)}
    save_as(files.pauses, json.dumps(pruned))


def finish_quiet(desk, files, token, active_keys=None):
    """Thaws units of `token`'s quiet window, commits paused time and clears quiet_state.

    Returns True when every surviving target has resumed; keeps recovery state for any
    live scope that failed to thaw so the guard or a later caller can retry.
    """
    state = read_json(files.quiet_state)
    if not state or state.get("token") != token:
        return True
    done, still_frozen = [], []
    scopes = desk.scopes()
    for unit in state.get("units", ()):
        if desk.thaw(unit):
            done.append(unit)
        else:
            scopes = desk.scopes()
            if scopes is not None and (unit not in scopes or desk.freezer_state(unit) == "running"):
                done.append(unit)
            else:
                still_frozen.append(unit)
    if active_keys is None:
        active_keys = {job_key(j) for j in tickets(files, scopes or {})}
    if done:
        commit_pause(files, state, desk.now(), done, active_keys)
    if still_frozen:
        state["units"] = still_frozen
        save_as(files.quiet_state, json.dumps(state))
        return False
    files.quiet_state.unlink(missing_ok=True)
    return True


def reap_stale_quiet(desk, files, active_keys=None):
    """Thaws and clears a quiet window left behind by a killed or expired caller."""
    state = read_json(files.quiet_state)
    if not state:
        return False
    pid, expected = state.get("pid"), state.get("born")
    alive = isinstance(pid, int) and born(pid) == expected
    if not alive or desk.now() >= state.get("deadline", 0):
        if finish_quiet(desk, files, state.get("token"), active_keys):
            desk.stop_guard(state.get("guard"))
        return True
    return False


def ancestor_scopes(pid=None):
    """Every telperion-heavy-*.scope containing `pid` or any of its ancestor processes."""
    found, seen = set(), set()
    at = os.getpid() if pid is None else pid
    while at > 1 and at not in seen:
        seen.add(at)
        unit = os.path.basename(proc(at, "cgroup").decode(errors="replace").strip())
        if unit.startswith("telperion-heavy-") and unit.endswith(".scope"):
            found.add(unit)
        stat = proc(at, "stat")
        if not stat or b")" not in stat:
            break
        fields = stat[stat.rindex(b")") + 2:].split()
        if len(fields) < 2 or not fields[1].isdigit():
            break
        at = int(fields[1])
    return found


def own_scope():
    """The queue scope this process actually runs in (kernel cgroup membership only)."""
    group = os.path.basename(proc(os.getpid(), "cgroup").decode(errors="replace").strip())
    if group.startswith("telperion-heavy-") and group.endswith(".scope"):
        return group
    return None


def pause_budget_of(job):
    """Total paused seconds a running job's limits allow."""
    return job.get("pause_budget", 0)


def check_disturbance(desk, allowed_scopes, baseline_pids, frozen_units=()):
    """Returns (reason, outside_pids) if an outside GPU job or an early-resumed sibling disturbs quiet."""
    if frozen_units:
        scopes = desk.scopes()
        if scopes is None:
            return "systemd did not report paused scopes", set()
        for unit in frozen_units:
            if unit not in scopes or desk.freezer_state(unit) != "frozen":
                return f"paused scope {unit} did not stay frozen", set()
    apps = desk.card_apps()
    if apps is None:
        return None, set()
    if not apps:
        return "nvidia-smi gave no reading", set()
    if apps["foreign"] * 2 >= apps["total"]:
        return "other programs use half the card", set()
    outside = set()
    for pid, (unit, cmd, _used) in apps["pids"].items():
        if unit in allowed_scopes:
            continue
        if b"telperion" in cmd:
            return f"unqueued telperion process {pid} on the card", set()
        if baseline_pids is not None and pid not in baseline_pids:
            return f"outside GPU process {pid} started on the card", set()
        if baseline_pids is None and not unit and born(pid) is None:
            continue
        outside.add(pid)
    busy = desk.card_busy()
    if busy is None:
        return "nvidia-smi pmon gave no reading", set()
    for pid, sm in busy.items():
        if sm < FOREIGN_SM:
            continue
        unit = (apps["pids"][pid][0] if pid in apps["pids"]
                else os.path.basename(proc(pid, "cgroup").decode(errors="replace").strip()))
        if unit in allowed_scopes:
            continue
        return f"outside GPU process {pid} active at {sm} %", set()
    return None, outside


def stdin_eof(fd):
    """Non-blocking EOF check on `fd`; drains any input written to it."""
    ready, _, _ = select.select([fd], [], [], 0)
    if not ready:
        return False
    return os.read(fd, 64) == b""


def quiet(desk, files, seconds, stdin_fd=None, out=None):
    """Pauses other running queue jobs for at most `seconds` until stdin closes."""
    stdin_fd = sys.stdin.fileno() if stdin_fd is None else stdin_fd
    out = sys.stdout if out is None else out
    owner = own_scope()
    scopes = desk.scopes()
    if not owner or scopes is None:
        say("quiet must run inside a --card or --share job")
        return 2
    mine = next((j for j in tickets(files, scopes)
                 if j["unit"] == owner and j["state"] == "running" and j.get("card")), None)
    if not mine:
        say("quiet must run inside a --card or --share job")
        return 2

    def stop(number, _frame):
        ignore_signals()
        raise Stopped(number)

    prev = {}
    for each in SIGNALS:
        prev[each] = signal.getsignal(each)
        if prev[each] != signal.SIG_IGN:
            signal.signal(each, stop)

    q_lock = queue_lock = guard = None
    units, token, active_keys, state_written = [], None, None, False
    thaw_failed = False
    try:
        while True:
            if stdin_eof(stdin_fd):
                return 0
            q_lock = lock(files.quiet)
            if not q_lock:
                time.sleep(0.1)
                continue
            reap_stale_quiet(desk, files)
            if files.quiet_state.exists():
                fcntl.flock(q_lock, fcntl.LOCK_UN)
                q_lock.close()
                q_lock = None
                time.sleep(0.25)
                continue
            queue_lock = lock(files.queue, tries=10)
            if not queue_lock:
                fcntl.flock(q_lock, fcntl.LOCK_UN)
                q_lock.close()
                q_lock = None
                time.sleep(0.1)
                continue
            scopes = desk.scopes()
            if scopes is None:
                for held in (queue_lock, q_lock):
                    fcntl.flock(held, fcntl.LOCK_UN)
                    held.close()
                queue_lock = q_lock = None
                time.sleep(0.25)
                continue
            jobs = tickets(files, scopes)
            if not any(j["unit"] == owner and j["state"] == "running" and j.get("card") for j in jobs):
                say("quiet must run inside a --card or --share job")
                return 2
            excluded = ancestor_scopes() | {owner}
            targets = [j for j in jobs if j["state"] == "running" and j["unit"] in scopes
                       and j["unit"] not in excluded
                       and not (files.runtime / f"{j['unit']}.row-waiting").exists()]
            now = desk.now()
            pauses = read_json(files.pauses)
            wait_s = 0.0
            for one in targets:
                key = job_key(one)
                if paused_seconds(files, key, now) + seconds > pause_budget_of(one):
                    wait_s = max(wait_s, 0.5)
                else:
                    last = float((pauses.get(key) or {}).get("at", 0))
                    if now - last < QUIET_GAP:
                        wait_s = max(wait_s, QUIET_GAP - (now - last))
            if wait_s > 0:
                for held in (queue_lock, q_lock):
                    fcntl.flock(held, fcntl.LOCK_UN)
                    held.close()
                queue_lock = q_lock = None
                ready, _, _ = select.select([stdin_fd], [], [], min(wait_s, 0.5))
                if ready and os.read(stdin_fd, 64) == b"":
                    return 0
                continue
            units = [j["unit"] for j in targets]
            keys_map = {j["unit"]: job_key(j) for j in targets}
            active_keys = {job_key(j) for j in jobs}
            deadline = now + seconds
            token = f"{os.getpid()}-{time.time_ns()}"
            my_born = born(os.getpid()) or 0.0
            state = {"token": token, "pid": os.getpid(), "born": my_born, "owner": owner,
                     "units": units, "keys": keys_map, "since": now, "deadline": deadline, "guard": None}
            save_as(files.quiet_state, json.dumps(state))
            state_written = True
            if units:
                guard = desk.start_guard(files, os.getpid(), my_born, token, deadline)
                if not guard:
                    files.quiet_state.unlink(missing_ok=True)
                    state_written = False
                    units = []
                    say("error: could not start thaw guard")
                    return 1
                state["guard"] = guard
                save_as(files.quiet_state, json.dumps(state))
            frozen = []
            for u in units:
                if desk.freeze(u):
                    frozen.append(u)
                else:
                    cur = desk.scopes()
                    if cur is None or u in cur:
                        if frozen:
                            state["units"] = frozen
                            save_as(files.quiet_state, json.dumps(state))
                        else:
                            files.quiet_state.unlink(missing_ok=True)
                            state_written = False
                            desk.stop_guard(guard)
                            guard = None
                        units = frozen
                        say(f"quiet window aborted: could not freeze {u}")
                        return 1
            if units and not frozen:
                state["units"] = []
                state["guard"] = None
                save_as(files.quiet_state, json.dumps(state))
                desk.stop_guard(guard)
                guard = None
            elif len(frozen) != len(units):
                state["units"] = frozen
                save_as(files.quiet_state, json.dumps(state))
            units = frozen
            if units and QUIET_DRAIN > 0:
                time.sleep(QUIET_DRAIN)
            if desk.now() >= deadline:
                say(f"quiet window ended at its {seconds} s limit before readiness")
                return LIMIT_EXIT
            allowed = {owner} | set(units)
            why, baseline = check_disturbance(desk, allowed, None, units)
            if why:
                say(f"quiet window disturbed: {why}")
                return DISTURBED_EXIT
            if desk.now() >= deadline:
                say(f"quiet window ended at its {seconds} s limit before readiness")
                return LIMIT_EXIT
            out.write("quiet\n")
            out.flush()
            while True:
                left = deadline - desk.now()
                if left <= 0:
                    say(f"quiet window ended at its {seconds} s limit before the caller finished")
                    return LIMIT_EXIT
                ready, _, _ = select.select([stdin_fd], [], [], min(left, QUIET_POLL))
                if ready:
                    if os.read(stdin_fd, 64) == b"":
                        if desk.now() >= deadline:
                            say(f"quiet window ended at its {seconds} s limit before the caller finished")
                            return LIMIT_EXIT
                        why, _ = check_disturbance(desk, allowed, baseline, units)
                        if why:
                            say(f"quiet window disturbed: {why}")
                            return DISTURBED_EXIT
                        break
                else:
                    why, _ = check_disturbance(desk, allowed, baseline, units)
                    if why:
                        say(f"quiet window disturbed: {why}")
                        return DISTURBED_EXIT
            if state_written:
                if finish_quiet(desk, files, token, active_keys):
                    desk.stop_guard(guard)
                    units = []
                    state_written = False
                else:
                    thaw_failed = True
                    say("error: could not thaw all paused scopes; recovery guard kept active")
                    return 1
            return 0
    except Stopped as stopped:
        return 128 + stopped.args[0]
    finally:
        ignore_signals()
        if state_written and not thaw_failed:
            if finish_quiet(desk, files, token, active_keys):
                desk.stop_guard(guard)
            else:
                say("error: could not thaw all paused scopes; recovery guard kept active")
        for held in (queue_lock, q_lock):
            if held:
                fcntl.flock(held, fcntl.LOCK_UN)
                held.close()
        for each, handler in prev.items():
            signal.signal(each, handler)


def _thaw(desk, files, pid, expected_born, token, deadline):
    """External guard started in its own unit: thaws when `pid` exits or `deadline` passes."""
    pidfd = None
    try:
        pidfd = os.pidfd_open(pid)
        if abs((born(pid) or -1.0) - expected_born) > 0.05:
            os.close(pidfd)
            pidfd = None
    except OSError:
        pidfd = None
    if pidfd is not None:
        try:
            while True:
                left = deadline - desk.now()
                if left <= 0:
                    break
                ready, _, _ = select.select([pidfd], [], [], min(left, 1.0))
                if ready:
                    break
        finally:
            os.close(pidfd)
    prev = {each: signal.getsignal(each) for each in SIGNALS}
    ignore_signals()
    try:
        for attempt in range(10):
            held = lock(files.quiet, tries=20)
            if held:
                try:
                    if finish_quiet(desk, files, token):
                        return 0
                finally:
                    fcntl.flock(held, fcntl.LOCK_UN)
                    held.close()
            else:
                state = read_json(files.quiet_state)
                if state.get("token") != token:
                    return 0
                still = False
                for unit in state.get("units", ()):
                    if not desk.thaw(unit):
                        scopes = desk.scopes()
                        if scopes is None or (unit in scopes and desk.freezer_state(unit) != "running"):
                            still = True
                if not still:
                    return 0
            if attempt < 9:
                time.sleep(0.5)
    finally:
        for each, handler in prev.items():
            signal.signal(each, handler)
    return 0


# Command line

def whole(least, most=None):
    def read(text):
        value = int(text)
        if value < least or (most and value > most):
            raise argparse.ArgumentTypeError(f"{value} is not {least} to {most or 'any'}")
        return value
    return read


def parse_quiet(argv):
    parser = argparse.ArgumentParser(prog="telperion-heavy quiet", allow_abbrev=False)
    parser.add_argument("--seconds", type=whole(1, MAX_QUIET), required=True,
                        help=f"seconds to hold the card alone, 1 to {MAX_QUIET}")
    return (parser.parse_args(argv[1:]).seconds,)


def parse(argv, files=None):
    parser = argparse.ArgumentParser(
        prog="telperion-heavy", allow_abbrev=False, usage="see telperion-heavy --help",
        description=__doc__.format(SHARED_GPU=SHARED_GPU, CARD_GPU=CARD_GPU,
                                   CARD_MINUTES=CARD_MINUTES, MOST_MINUTES=MOST_MINUTES,
                                   MAX_QUIET=MAX_QUIET),
        formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mem", type=whole(1), help="GB of memory, the job's cap")
    parser.add_argument("--card", action="store_true",
                        help="compatibility: shares the card; use --share and `quiet` for timing")
    parser.add_argument("--share", action="store_true", help="the job uses the graphics card")
    parser.add_argument("--minutes", type=whole(1, MOST_MINUTES), help="a card job's time limit")
    parser.add_argument("--gpu", type=whole(0), default=None, help="GB of video memory; implies --share")
    parser.add_argument("--detach", action="store_true", help="run as a unit of the service manager")
    parser.add_argument("--threads", type=whole(1), default=12)
    split = argv.index("--") if "--" in argv else len(argv)
    options, command = parser.parse_args(argv[:split]), argv[split + 1:]
    if not command:
        parser.error("no command after --")
    card_only = options.card and not options.share
    options.card = options.card or options.share or (options.gpu is not None and options.gpu > 0)
    options.share = options.card
    options.legacy_card = card_only
    if options.card:
        options.gpu = options.gpu if (options.gpu is not None and options.gpu > 0) else (
            CARD_GPU if card_only else SHARED_GPU)
    else:
        options.gpu = 0
    if options.minutes and not options.card:
        parser.error("--minutes is the time limit of a card job")
    options.minutes = options.minutes or CARD_MINUTES
    return parser, options, command


def main(argv, desk=None, files=None):
    desk, files = desk or Desk(), files or Files()
    if argv == ["status"]:
        return status(desk, files)
    if argv == ["status", "--today"]:
        return today(desk, files)
    if argv == ["watch"]:
        return watch(desk, files)
    if len(argv) == 2 and argv[0] == "wait":
        return wait(files, argv[1])
    if len(argv) == 2 and argv[0] == "cancel" and argv[1].isdigit():
        return cancel(desk, files, int(argv[1]))
    if argv and argv[0] == "next":
        return set_next(desk, files, argv[1:])
    if argv and argv[0] == "quiet":
        return quiet(desk, files, *parse_quiet(argv))
    if len(argv) == 5 and argv[0] == "_thaw":
        return _thaw(desk, files, int(argv[1]), float(argv[2]), argv[3], float(argv[4]))
    parser, options, command = parse(argv, files)
    most = desk.memory()[0] / GB - RESERVE
    if options.mem > most:
        parser.error(f"{options.mem} GB asked; the desk has {most:.0f} for jobs")
    if options.card and os.environ.get("TELPERION_CARD"):
        parser.error("this command already runs inside a card job; run it directly")
    if options.legacy_card and not os.environ.get("TELPERION_DETACHED"):
        say(f"--card now shares the card ({options.gpu} GB video memory); "
            "timings are not alone on the card — use `telperion-heavy quiet --seconds N` while timing")
    if options.detach:
        return detach(files, argv)
    return Run(desk, files, options, command)()


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except KeyboardInterrupt:
        sys.exit(130)
