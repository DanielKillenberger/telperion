#!/usr/bin/python3
"""One queue hands out the desk's memory and its graphics card together.

  telperion-heavy <GB> [--card [--share]] [--minutes N] [--gpu GB] [--threads N] -- <command...>
  telperion-heavy <GB> --detach ... -- <command...>
  telperion-heavy status [--today]
  telperion-heavy watch
  telperion-heavy wait <unit>
  telperion-heavy cancel <number>
  telperion-heavy first|last <worktree or number> [--hours N]
  telperion-heavy normal <worktree or number>

A job starts when its memory and, with --card, the graphics card are free at
the same moment; while it waits it holds neither. The oldest job goes first
within its rank (`first`, below): a later one may pass while the first in line
has waited under 10 minutes, except that a non-card job does not take memory
needed by a card-ready job until the non-card job itself has waited 10 minutes.
While a running job keeps the card shared and an overdue --card job waits to
drain it, a --share job with history may still pass if it is expected to end
before the running one does, and after 10 minutes higher-rank --share jobs yield
to that --card job as well. The job runs in a systemd scope capped at <GB>
without swap, at low CPU and disk weight. A card job ends after 10
minutes, or --minutes N (at most 30), with every helper it started. --gpu
GB asks for the card with that much video memory free.
--card alone has the card to itself, as a job that measures time must. With
--share, jobs that only draw or test hold it together while their video memory
fits: each asks for --gpu GB, or gets {SHARED_GPU}.
`flock [-o] /tmp/telperion-gpu.lock` in the command is read as --card.

--detach starts the job as a unit of the user's service manager, prints the
unit and returns: the job outlives the shell and the session. `wait` waits for
it and gives its exit code. `cancel` ends the job with that number in `status`.

`first` serves a worktree's jobs, waiting now or queued later, before all
others, `last` after all others, and `normal` takes either back. A worktree is
named by its path or a part of it that fits only one; a number is one waiting
job. A rank ends after {RANK_HOURS} hours, or --hours N (at most {MOST_HOURS}). The orchestrating
chat sets ranks; a builder does not raise its own.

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
PATIENCE = 10  # minutes the oldest job lets younger ones pass
RANK_PATIENCE = 10  # minutes an alone job waits before higher-rank sharing jobs yield to it
CARD_MINUTES, MOST_MINUTES = 10, 30
IDLE_USE, IDLE_MINUTES = 10, 3  # a card holder under 10 % for 3 minutes is reported
RANKS = ("first", "normal", "last")  # in the order they are served
RANK_HOURS, MOST_HOURS = 4, 24
POLL = 2  # seconds between two looks of a waiting job
SHARED, ALONE = "shared", "alone"  # how the card is held
SHARED_GPU = 2  # GB a --share job gets when it names none: stills and pages took 1.2
SAMPLE = 5  # seconds between two readings of the card's use
KILL_AFTER = 10  # seconds between TERM and KILL when a scope is ended
LIMIT_EXIT = 124  # as timeout(1)
RUNS = 5  # past runs of a command that say what to ask for in advice()
HISTORY = 10  # qualifying past runs of the same work used to estimate memory and time
MARGIN = 1.25  # headroom over past peak
SETTLE = 60  # seconds a running job runs before its counted memory may lower
STEADY = 30  # seconds a running job's peak must hold steady before its count lowers
RUN_MARGIN = 1.35  # headroom over a running job's steady peak
GPU_SETTLE = 15  # seconds a running shared job runs before its counted video memory may lower
GPU_STEADY = 10  # seconds a running shared job's video memory peak must hold steady first
MIN_RAM = 0.5  # GB floor for counted memory
MIN_VRAM = 0.25  # GB floor for counted shared video memory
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
        # scripts/gpu-row.mjs holds this lock to keep new jobs out while it measures.
        self.queue = Path(own) / "queue.lock" if own else runtime / "telperion-heavy.lock"
        # Not among the tickets: the script before this one reads every .json there as a job.
        self.ranks = Path(own) / "ranks.json" if own else runtime / "telperion-heavy.ranks.json"
        self.card = Path(own) / "gpu.lock" if own else Path("/tmp/telperion-gpu.lock")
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
        """The running jobs' scopes, the older script's included; None when systemd fails."""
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
        # One call for all of it: between two, a job could take memory that neither shows.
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


def described(pid):
    """Worktree, command and start of a process that has no ticket."""
    try:
        folder = worktree(Path(os.readlink(f"/proc/{pid}/cwd")))
    except OSError:
        folder = "?"
    age = time.clock_gettime(time.CLOCK_BOOTTIME) - (born(pid) or 0)
    command = proc(pid, "cmdline").replace(b"\0", b" ").decode(errors="replace").strip()
    return {"worktree": folder, "command": command, "since": time.time() - age}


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


def ranks_in_force(files, now):
    """{worktree or job_key: (rank, when it ends)}; a missing or damaged file holds none."""
    latest = now + (MOST_HOURS * 60 + 1) * MINUTE  # a rank may be set just after `now` was read
    try:
        found = {name: (rank, end) for name, (rank, end) in json.loads(files.ranks.read_text()).items()}
        whole = all(rank in RANKS and end <= latest for rank, end in found.values())
    except (OSError, ValueError, TypeError, AttributeError):
        return {}
    return {name: (rank, end) for name, (rank, end) in found.items() if end > now} if whole else {}


def job_key(job):
    return f"{job['pid']} {job['born']}"  # a later process with this pid is another job


def rank_of(job, ranks):
    """A job's own rank, else its worktree's; none for a job whose script knows no ranks."""
    if not job.get("ranked"):
        return "normal"
    return (ranks.get(job_key(job)) or ranks.get(job["worktree"]) or ("normal",))[0]


def turn_of(job):
    """When this job's wait counts from: its parent queued job's turn, else its own arrival."""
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


def in_order(jobs, ranks, *, use_origin=True):
    """Jobs given oldest first, as they are served: by rank, the oldest first within one.

    A job on the script from before ranks gives way to every older job. So it
    stands behind them all here: else two jobs could each wait for the other.
    """
    turn = turn_of if use_origin else (lambda job: job["since"])
    line = sorted((job for job in jobs if job.get("ranked")),
                  key=lambda job: (RANKS.index(rank_of(job, ranks)), turn(job), job["since"], job["pid"]))
    for at, job in enumerate(jobs):
        if not job.get("ranked"):
            line.insert(max((line.index(older) + 1 for older in jobs[:at]), default=0), job)
    return line


def _batch_free_card(line, ranks, held, now, *, use_origin=True):
    turn = turn_of if use_origin else (lambda job: job["since"])
    if held is not None or not line or now is None or now - turn(line[0]) >= PATIENCE * MINUTE:
        return line
    out, i = [], 0
    while i < len(line):
        if not line[i].get("ranked"):
            out.append(line[i])
            i += 1
            continue
        rank = rank_of(line[i], ranks)
        j = i
        while j < len(line) and line[j].get("ranked") and rank_of(line[j], ranks) == rank:
            j += 1
        group = line[i:j]
        card_jobs = [one for one in group if one["card"]]
        alone = [one for one in card_jobs if not one.get("share")]
        if (alone and any(one.get("share") for one in card_jobs)
                and all("need_mem" in one for one in card_jobs)):
            first_share = next(k for k, one in enumerate(group) if one.get("share"))
            if now - turn(group[first_share]) >= PATIENCE * MINUTE:
                out.extend(group)
                i = j
                continue
            alone_ids = {id(one) for one in alone}
            late_alone = [one for one in group[first_share:] if id(one) in alone_ids]
            after = [one for one in group[first_share:] if id(one) not in alone_ids]
            out.extend(group[:first_share] + late_alone + after)
        else:
            out.extend(group)
        i = j
    return out


def _legacy_refusal(waiting, me, free, card, held, now):
    """Admission as #395 (without origin, R1, R2, R8) computes it."""
    for place, job in enumerate(waiting):
        mem, vram = need_mem(job), need_vram(job)
        short = free < mem
        c_why = card_refusal(job, card, held) if job["card"] else None
        if job.get("pid") == me:
            return ("memory" if short else "") or c_why or None
        overdue = place == 0 and now - job["since"] >= PATIENCE * MINUTE
        if (short or c_why) and not overdue:
            continue
        if not (short or c_why) or (overdue and short):
            free -= mem
        if job["card"]:
            held = SHARED if job.get("share") and held != ALONE else ALONE
            card = card and {**card, "free": card["free"] - vram * 1024}
    return None


def _legacy_cut(waiting, free, card, held, now):
    """Last index of an older-script ticket that can start solo yet #395 holds back; -1 if none."""
    if now is None or not any("need_ran" not in j and "pid" in j for j in waiting):
        return -1
    cut = -1
    for idx, job in enumerate(waiting):
        if "need_ran" in job or "pid" not in job:
            continue
        solo = free >= need_mem(job) and (not job["card"] or card_refusal(job, card, held) is None)
        if solo and _legacy_refusal(waiting, job["pid"], free, card, held, now) is not None:
            cut = idx
    return cut


def serve_order(jobs, ranks, held=None, now=None, *, free=None, card=None):
    """Waiting jobs in serving order.

    Once an alone card job has waited RANK_PATIENCE minutes, sharing jobs that
    only sit ahead of it by higher rank or inherited origin defer behind it
    without changing the relative order of exclusive or CPU jobs. When the card
    is free and the head is not overdue, exclusive card jobs go ahead of sharing
    jobs of the same rank. When an older-script ticket can start solo on the
    current desk yet #395 holds it back behind earlier jobs, that prefix keeps
    #395's serving order so old and new queue processes never deadlock.
    """
    if free is not None and now is not None and any("need_ran" not in j and "pid" in j for j in jobs):
        old_line = _batch_free_card(in_order(jobs, ranks, use_origin=False), ranks, held, now, use_origin=False)
        cut = _legacy_cut(old_line, free, card, held, now)
        if cut >= 0:
            head, tail = old_line[:cut + 1], old_line[cut + 1:]
            return head + (serve_order(tail, ranks, held, now) if tail else [])
    line = in_order(jobs, ranks)
    if now is not None:
        for idx_s in range(len(line) - 1, -1, -1):
            sharing = line[idx_s]
            if not (sharing.get("ranked") and sharing.get("share")):
                continue
            s_rank = RANKS.index(rank_of(sharing, ranks))
            last_a = None
            for idx_a in range(idx_s + 1, len(line)):
                alone_job = line[idx_a]
                if (alone_job.get("ranked") and alone_job["card"] and not alone_job.get("share")
                        and "need_ran" in alone_job
                        and now - turn_of(alone_job) >= RANK_PATIENCE * MINUTE):
                    a_rank = RANKS.index(rank_of(alone_job, ranks))
                    if s_rank < a_rank or sharing["since"] > alone_job["since"]:
                        last_a = idx_a
            if last_a is not None and (
                    free is not None or all("need_ran" in one for one in line[idx_s:last_a + 1])):
                line.insert(last_a, line.pop(idx_s))
    return _batch_free_card(line, ranks, held, now)


def direct_locks(files):
    """Processes that took the card's lock themselves, as (pid, waits)."""
    try:
        at = files.card.stat()
    except OSError:
        return []
    inode = f"{os.major(at.st_dev):02x}:{os.minor(at.st_dev):02x}:{at.st_ino}"
    rows = [line.split() for line in Path("/proc/locks").read_text().splitlines() if inode in line]
    return [(int(row[row.index(inode) - 1]), "->" in row) for row in rows]


def everyone(files, scopes):
    """Tickets, plus jobs without one: the older script's and direct users of the lock."""
    jobs = tickets(files, scopes)
    known = {job["unit"] for job in jobs}
    others = {}
    for unit in scopes.keys() - known:
        try:
            first = (scopes[unit]["group"] / "cgroup.procs").read_text().split()[0]
        except (OSError, IndexError):
            continue
        others[unit] = {**described(first), "unit": unit, "mem": scopes[unit]["max"] / GB,
                        "card": False, "state": "running"}
    for pid, waits in direct_locks(files):
        if any(job["pid"] == pid for job in jobs):
            continue
        group = proc(pid, "cgroup").decode()
        unit = next((u for u in others if u in group), f"pid {pid}")
        job = others.setdefault(unit, {**described(pid), "unit": unit, "mem": 0})
        job.update(card=True, state="waiting" if waits else "running")
        if waits:
            job["why"] = "the card" + (", while it holds its memory" if job["mem"] else "")
    return jobs + sorted(others.values(), key=lambda job: job["since"])


# Admission

def work_key(command, worktree_path=None):
    """What names the same work across worktrees, hashes and file arguments."""
    text = command
    if worktree_path and len(worktree_path) > 1:
        text = re.sub(re.escape(worktree_path) + r"(?=$|/|\s)", "<WT>", text)
    text = WORKTREE_RE.sub("<WT>", text)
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


def slice_fallback(key):
    """Pooled key across nextest slices of the same gate, or None when `key` has no slice."""
    pooled = SLICE_RE.sub(r"slice:*/\1", key)
    return pooled if pooled != key else None


def add_history(history, lines):
    """Records qualifying finished runs by their work key and pooled slice fallback."""
    for line in lines:
        command = line.get("command")
        if not command:
            continue
        if line.get("exit", 0) != 0 and (line.get("ran") or 0) < SHORT_FAIL:
            continue
        key = work_key(command, line.get("worktree"))
        history.setdefault(key, deque(maxlen=HISTORY)).append(line)
        pooled = slice_fallback(key)
        if pooled:
            history.setdefault(pooled, deque(maxlen=HISTORY)).append(line)


def _history_values(history, job, extract):
    """Values extracted from this work's own history, falling back to pooled slices when empty."""
    key = work_key(job["command"], job.get("worktree"))
    values = extract(history.get(key, ()))
    if values:
        return values
    pooled = slice_fallback(key)
    return extract(history.get(pooled, ())) if pooled else []


def estimate(history, job):
    """Expected (mem_gb, vram_gb) from past runs of the same work."""
    ram_peaks = _history_values(history, job, lambda runs: [run["peak_gb"] for run in runs if run.get("peak_gb") is not None])
    mem = min(job["mem"], max(MIN_RAM, max(ram_peaks) * MARGIN)) if ram_peaks else float(job["mem"])
    vram = float(job["vram"])
    if job.get("share"):
        gpu_peaks = _history_values(history, job, lambda runs: [run["peak_gpu_gb"] for run in runs if run.get("peak_gpu_gb") is not None])
        if gpu_peaks:
            vram = min(vram, max(MIN_VRAM, max(gpu_peaks) * MARGIN))
    return round(mem, 3), round(vram, 3)


def run_times(history, job):
    """Qualifying past run times in seconds for this work; excludes signal kills."""
    if not job.get("command"):
        return []
    return _history_values(history, job, lambda runs: [
        run["ran"] for run in runs
        if run.get("ran") is not None and (run.get("exit", 0) < 128 or run.get("limit"))
    ])


def estimate_ran(history, job):
    """Conservative expected seconds for a waiting sharing job; None without history."""
    rans = run_times(history, job)
    return round(max(rans) * MARGIN, 1) if rans else None


def drain_end(history, running_card, now):
    """Expected unix time when running shared jobs finish; None without history."""
    ends = []
    for job in running_card:
        if not job.get("share") or "started" not in job:
            continue
        rans = run_times(history, job)
        if not rans:
            continue
        ordered = sorted(rans)
        mid = len(ordered) // 2
        dur = ordered[mid] if len(ordered) % 2 else (ordered[mid - 1] + ordered[mid]) / 2
        if job.get("minutes"):
            dur = min(dur, job["minutes"] * MINUTE)
        ends.append(job["started"] + dur)
    end = max(ends, default=None)
    return end if end is not None and end > now else None


def need_mem(job):
    return float(job.get("need_mem", job["mem"]))


def need_vram(job):
    return float(job.get("need_vram", job["vram"]))


def counted_mem(job, scope, now):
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
        if now - started >= SETTLE and now - peak_at >= STEADY and peak <= (job.get("peak_gb") or 0.0) + 0.064:
            return min(est, max(MIN_RAM, peak * RUN_MARGIN))
    return est


def room(desk, scopes, running=(), now=None):
    """GB free for new jobs: running jobs may still grow into what they are counted for."""
    by_unit = {job["unit"]: job for job in running if "unit" in job}
    promised = sum(max(0.0, counted_mem(by_unit.get(unit), scope, now) * GB - scope["now"])
                   for unit, scope in scopes.items())
    return (desk.memory()[1] - promised) / GB - RESERVE


def counted_vram(job, now_mib, now):
    """GB of video memory a running shared job is counted for."""
    est = need_vram(job)
    peak = max(job.get("gpu_peak_gb") or 0.0, now_mib / 1024)
    if peak > est:
        return peak
    started, peak_at = job.get("started"), job.get("gpu_peak_at")
    if now is not None and started is not None and peak_at is not None and peak > 0:
        if (now - started >= GPU_SETTLE and now - peak_at >= GPU_STEADY
                and peak <= (job.get("gpu_peak_gb") or 0.0) + 0.064):
            return min(est, max(MIN_VRAM, peak * RUN_MARGIN))
    return est


def unclaimed(card, running, now=None):
    """The card's reading, its free memory less what running shared jobs may still take."""
    if not card:
        return card
    promised = sum(max(0.0, counted_vram(job, card["scopes"].get(job["unit"], 0), now) * 1024
                       - card["scopes"].get(job["unit"], 0))
                   for job in running if job.get("share"))
    return {**card, "free": card["free"] - promised}


def job_label(job):
    return f"job {job['pid']}" if "pid" in job else job.get("unit", "another job")


def holders_text(holders):
    if not holders:
        return "another process"
    names = [job_label(job) for job in holders]
    return ", ".join(names) if len(names) <= 3 else f"{', '.join(names[:2])} and {len(names) - 2} others"


def card_refusal(job, card, held, holders=(), behind=None, real_held=None):
    if held == ALONE or (held and not job.get("share")):
        if behind is not None:
            if real_held == SHARED and behind.get("card") and not behind.get("share"):
                return f"the card behind alone {job_label(behind)} (draining {holders_text(holders)})"
            if real_held == ALONE:
                return f"the card behind {job_label(behind)} (held alone by {holders_text(holders)})"
            return f"the card behind {job_label(behind)}"
        if held == SHARED:
            return f"the card to drain (shared by {holders_text(holders)})"
        return f"the card, held alone by {holders_text(holders)}"
    if card is None:
        return None
    if not card:
        return "the card: nvidia-smi gives no reading"
    if card["foreign"] * 2 >= card["total"]:
        return "the card: other programs use half of it"
    vram = need_vram(job)
    if card["free"] < (vram + 1) * 1024:
        tail = (f", behind {job_label(behind)}" if behind is not None
                else f" (shared by {holders_text(holders)})" if held == SHARED and holders else "")
        return f"the card: {card['free'] / 1024:.1f} GB free of the {vram + 1:g} it needs{tail}"
    return None


def card_ready(job, card, held, now, drain_limit=None):
    """Whether `job` can get the card right now (free, shared with room, or passing via R1)."""
    if not job["card"]:
        return False
    if drain_limit is not None and job.get("share") and held == SHARED:
        dur = job.get("need_ran")
        return dur is not None and now + dur <= drain_limit and card_refusal(job, card, SHARED) is None
    return card_refusal(job, card, held) is None


def card_waiting_for_mem(waiting, place, free, mem, card, held, now, drain_at, drain_limit, prior):
    """A waiting card job whose card is ready and that would lack memory if this CPU job starts."""
    if prior is not None and free < need_mem(prior):
        return prior
    h, dl = held, drain_limit
    for other in waiting[place + 1:]:
        if "need_ran" not in other or not other["card"]:
            continue
        if card_ready(other, card, h, now, dl) and free - mem < need_mem(other):
            return other
        if not other.get("share") and h == SHARED and now - turn_of(other) >= RANK_PATIENCE * MINUTE:
            dl = drain_at if drain_at is not None and drain_at > now else 0.0
    return None


def refusal(waiting, me, free, card, held, now, *, drain_at=None, holders=()):
    """Why the job with pid `me` cannot start yet; None when it can.

    `waiting` is in the order of serving; `held` says how others hold the card:
    None, SHARED or ALONE. What an earlier job can start with now is left to it,
    and so is all the first in line needs once it has waited PATIENCE minutes,
    except that its memory goes to others while the card is all it lacks. While
    the card is shared and an overdue alone job waits to drain it, a sharing job
    with history may pass if it is expected to end before `drain_at`. While the
    card is ready for a waiting card job that would lack memory, a non-card job
    that has waited under PATIENCE minutes does not start on that memory.
    """
    real_held = held
    mem_behind = card_behind = drain_limit = drain_behind = card_for_mem = None
    drain_seen = False
    legacy_cut = _legacy_cut(waiting, free, card, held, now)
    capped_alone = [j for i, j in enumerate(waiting)
                    if i > legacy_cut and "need_ran" in j and j["card"] and not j.get("share")
                    and now - turn_of(j) >= RANK_PATIENCE * MINUTE] if held == SHARED else []
    for place, job in enumerate(waiting):
        compat = place > legacy_cut and "need_ran" in job
        mem, vram = need_mem(job), need_vram(job)
        short = free < mem
        why = []
        if short:
            tail = f", behind {job_label(mem_behind)}" if mem_behind is not None else ""
            why.append(f"memory: {max(0, free):.0f} GB free of {mem:g}{tail}")
        c_why = None
        if job["card"]:
            blocker = drain_behind
            if blocker is None and compat and job.get("share") and capped_alone:
                blocker = next((a for a in capped_alone if job["since"] > a["since"]), None)
            if blocker is not None and job.get("share") and held == SHARED:
                lim = drain_limit if drain_limit is not None else (
                    drain_at if drain_at is not None and drain_at > now else 0.0)
                dur = job.get("need_ran")
                if lim > now and dur is not None and now + dur <= lim:
                    c_why = card_refusal(job, card, SHARED, holders, card_behind, real_held)
                else:
                    c_why = card_refusal(job, card, ALONE, holders, blocker, real_held)
            elif drain_seen and not job.get("share"):
                c_why = card_refusal(job, card, ALONE, holders, drain_behind, real_held)
            else:
                c_why = card_refusal(job, card, held, holders, card_behind, real_held)
            if c_why:
                why.append(c_why)
        elif compat and not short and now - turn_of(job) < PATIENCE * MINUTE:
            keeper_card = card_waiting_for_mem(
                waiting, place, free, mem, card, held, now, drain_at, drain_limit, card_for_mem)
            if keeper_card is not None:
                why.append(
                    f"memory: kept for card {job_label(keeper_card)} "
                    f"({max(0, free):.0f} GB free of {need_mem(keeper_card):g})")
        if job["pid"] == me:
            return ", ".join(why) or None
        if job["card"] and short and not c_why and card_for_mem is None:
            card_for_mem = job
        since = turn_of(job) if place > legacy_cut else job["since"]
        overdue = place == 0 and now - since >= PATIENCE * MINUTE
        draining = (compat and job["card"] and not job.get("share") and held != ALONE
                    and now - turn_of(job) >= RANK_PATIENCE * MINUTE)
        if why and not overdue and not draining:
            continue
        if not why or (overdue and short):
            free -= mem
            if mem_behind is None:
                mem_behind = job
        if job["card"]:
            if not job.get("share") and (overdue or draining) and held == SHARED:
                if drain_behind is None:
                    drain_behind = job
                drain_seen = True
                if drain_limit is None:
                    drain_limit = drain_at if drain_at is not None and drain_at > now else 0.0
            elif drain_limit is not None and job.get("share") and held == SHARED:
                card = card and {**card, "free": card["free"] - vram * 1024}
                if card_behind is None:
                    card_behind = job
            else:
                held = SHARED if job.get("share") and held != ALONE else ALONE
                card = card and {**card, "free": card["free"] - vram * 1024}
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
    """Ends a card job's scope when this process does, killed or not, and holds the lock till then.

    A process of its own, forked while the lock is held. Returns its pid and the
    pipe whose closing tells it to go on.
    """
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
        self.held = self.keeper = self.child = self.scope = self.peak = self.gpu_peak = None
        self.peak_at = self.gpu_peak_at = None
        self.saved_peak = self.saved_gpu_peak = 0.0
        self.history, self.log_pos = {}, 0
        self.wait_mem = self.wait_card = self.wait_order = 0.0
        self.starting, self.stopped = False, None
        self.uses = []
        self.job = {
            "pid": os.getpid(), "born": born(os.getpid()), "since": desk.now(), "state": "waiting",
            "unit": f"telperion-heavy-{os.getpid()}.scope", "worktree": worktree(Path.cwd()),
            "command": " ".join(command), "mem": options.mem, "card": options.card,
            "share": options.share, "vram": options.gpu,
            "minutes": options.minutes if options.card else None,
            "ranked": True,  # this script serves by rank; the one before it did not
            "detached": os.environ.pop("TELPERION_DETACHED", None),  # not for the jobs it starts
        }
        origin = inherited_since(self.job["since"])
        if origin is not None:
            self.job["origin"] = origin

    def refresh_history(self):
        lines, self.log_pos = log_lines(self.files, self.log_pos)
        if not lines and "need_ran" in self.job:
            return lines
        add_history(self.history, lines)
        mem, vram = estimate(self.history, self.job)
        ran = estimate_ran(self.history, self.job) if self.job.get("share") else None
        changed = (self.job.get("need_mem") != mem or self.job.get("need_vram") != vram
                   or self.job.get("need_ran") != ran or "need_ran" not in self.job)
        self.job.update(need_mem=mem, need_vram=vram, need_ran=ran)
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
            why, kind = "the queue: held by a measurement or a starting job", "order"
            if queue:
                try:
                    why, kind = self.look()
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
            if why != self.job.get("why"):
                self.job["why"] = why
                save(self.files, self.job)
            time.sleep(POLL)

    def look(self):
        self.refresh_history()
        scopes = self.desk.scopes()
        if scopes is None:
            return "systemd: it does not say what is running", "order"
        now = self.desk.now()
        jobs = tickets(self.files, scopes)
        ranks = ranks_in_force(self.files, now)
        waiting_raw = [job for job in jobs if job["state"] == "waiting"]
        running = [job for job in jobs if job["state"] == "running"]
        running_card = [job for job in running if job["card"]]
        card, held = None, None
        if any(job["card"] for job in waiting_raw):
            card, held = self.desk.card(), self.try_card()
            if card and self.job["card"] and card["total"] < (self.job["vram"] + 1) * 1024:
                # It would wait for ever, and hold the others up once it is the oldest.
                say(f"error: {self.job['vram']} GB of video memory asked, more than the card can free")
                raise SystemExit(2)
            if running_card and held != ALONE:
                held = SHARED if all(job.get("share") for job in running_card) else ALONE
        free = room(self.desk, scopes, running, now)
        card_left = unclaimed(card, running_card, now)
        waiting = serve_order(waiting_raw, ranks, held, now, free=free, card=card_left)
        drain = drain_end(self.history, running_card, now) if held == SHARED else None
        why = refusal(waiting, self.job["pid"], free, card_left, held, now,
                      drain_at=drain, holders=running_card)
        kind = None
        if why is not None:
            solo = refusal([self.job], self.job["pid"], free, card_left, held, now, holders=running_card)
            if solo is None:
                kind = "order"
            elif "memory" in solo and "card" in solo:
                kind = "both"
            elif "memory" in solo:
                kind = "mem"
            else:
                kind = "card"
        if not why and self.job["share"]:
            try:
                fcntl.flock(self.held, fcntl.LOCK_SH | fcntl.LOCK_NB)
            except BlockingIOError:  # a direct user came between
                why, kind = "the card, held by another process", "card"
        if self.held and (why or not self.job["card"]):
            self.release()
        return why, kind

    def try_card(self):
        """Takes the card's lock as far as it is free; how others hold the card."""
        for how, others in ((fcntl.LOCK_EX, None), (fcntl.LOCK_SH, SHARED)):
            self.held = lock(self.files.card, how=how)
            if self.held:
                return others
        return ALONE

    def release(self):
        if self.held:
            self.held.close()
            self.held = None

    def start(self):
        job = self.job
        say(f"go {time.strftime('%T')}" + (
            f", with the card for {job['minutes']} minutes at most" if job["card"] else ""))
        job.update(state="running", started=self.desk.now(), why=None)
        save(self.files, job)
        rules = [f"MemoryMax={job['mem']}G", "MemorySwapMax=0", "CPUWeight=20", "IOWeight=20",
                 f"TimeoutStopSec={KILL_AFTER}"]
        env = {k: v for k, v in os.environ.items() if k != "TELPERION_CARD"}
        env["TELPERION_HEAVY_SINCE"] = str(turn_of(job))
        for name in ("RAYON_NUM_THREADS", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS"):
            env[name] = str(self.threads)
        if job["card"]:
            rules.append(f"RuntimeMaxSec={job['minutes'] * MINUTE}")
            env["TELPERION_CARD"] = "1"  # tells ue-visual-qa.sh not to take the lock again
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
            self.job.update(peak_gb=round(self.saved_peak, 3), peak_at=self.peak_at)
            dirty = True
        if self.job["card"]:
            card = self.desk.card()
            if card:
                taken = card["scopes"].get(self.job["unit"], 0)
                if self.gpu_peak is None or taken > self.gpu_peak:
                    self.gpu_peak = taken
                    if taken > 0:
                        self.gpu_peak_at = self.desk.now()
                if self.gpu_peak and (
                        self.job.get("gpu_peak_at") != self.gpu_peak_at
                        or self.gpu_peak / 1024 - self.saved_gpu_peak >= 0.064):
                    self.saved_gpu_peak = self.gpu_peak / 1024
                    self.job.update(gpu_peak_gb=round(self.saved_gpu_peak, 3),
                                    gpu_peak_at=self.gpu_peak_at)
                    dirty = True
                if card["use"] is not None:
                    self.uses.append(card["use"])
        if dirty:
            save(self.files, self.job)

    def follow(self):
        """Waits for the command; its exit code, or LIMIT_EXIT at the time limit."""
        begun, sample = time.monotonic(), 1
        while True:
            self.read_peak()
            try:
                code = self.child.wait(timeout=0.25)
                break
            except subprocess.TimeoutExpired:
                pass
            if time.monotonic() - begun >= sample:
                sample += POLL
                self.sample_peaks()
        result = output("systemctl", "--user", "show", self.job["unit"], "-p", "Result")
        self.job["limit"] = result == "Result=timeout\n"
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
            line = {
                "ended": round(now), "worktree": job["worktree"], "command": job["command"],
                "waited": waited,
                "wait_mem": splits[0], "wait_card": splits[1], "wait_order": splits[2],
                "ran": round(now - job["started"]),
                "asked_gb": job["mem"], "peak_gb": self.peak and round(self.peak / GB, 3),
                "card": job["card"], "share": job["share"], "asked_gpu_gb": job["vram"],
                "peak_gpu_gb": None if self.gpu_peak is None else round(self.gpu_peak / 1024, 2),
                "exit": code, "limit": job.get("limit", False),
                "card_use": round(sum(self.uses) / len(self.uses)) if self.uses else None,
            }
            with open(self.files.log, "a") as log:
                log.write(json.dumps(line) + "\n")
        self.release()
        if job["detached"]:
            save_as(self.files.detached / f"{job['detached']}.exit", str(code))
        (self.files.jobs / f"{job['pid']}.json").unlink(missing_ok=True)


# Detached jobs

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


# Ranks

def find_worktree(name, known):
    """The worktree a path or a part of one names, and else None with those that fit."""
    part = name.rstrip("/")
    if part in known:
        return part, []
    # `scripts` is a part of a path, `./scripts` a folder.
    if name and name.split("/")[0] in ("", ".", "..") and Path(name).is_dir():
        return worktree(Path(name).resolve()), []
    fits = sorted(place for place in known if part and part in place)
    return (fits[0], []) if len(fits) == 1 else (None, fits)


def set_rank(desk, files, rank, name, hours):
    """Ranks the waiting job with that number, or the worktree of that name."""
    jobs = tickets(files, desk.scopes() or {})
    if name.isdigit():
        job = next((job for job in jobs if job["pid"] == int(name) and job["state"] == "waiting"), None)
        if not job:
            say(f"no waiting job {name}; `telperion-heavy status` lists them")
            return 1
        if not job.get("ranked"):
            say(f"job {name} waits on the script from before ranks and keeps its turn")
            return 1
        key, shown = job_key(job), f"{name}: {short(job)}"
    else:
        listed = shutil.which("git") and output("git", "worktree", "list", "--porcelain") or ""
        known = {line.removeprefix("worktree ") for line in listed.splitlines()
                 if line.startswith("worktree ")}
        known |= {job["worktree"] for job in jobs}
        known |= {key for key in ranks_in_force(files, desk.now()) if key.startswith("/")}
        key, fits = find_worktree(name, known)
        if not key:
            say(f"{name!r} fits {len(fits) or 'no'} worktrees" + "".join(f"\n  {fit}" for fit in fits))
            return 1
        job, shown = None, tilde(key)
    with open(files.ranks.with_suffix(".lock"), "a") as held:  # two calls at once both count
        fcntl.flock(held, fcntl.LOCK_EX)
        now = desk.now()
        ranks = ranks_in_force(files, now)
        ranks.pop(key, None)
        if rank != "normal":
            ranks[key] = rank, now + hours * 60 * MINUTE
        save_as(files.ranks, json.dumps(ranks))
    left = rank_of(job, ranks) if job else rank  # a job without its own has its worktree's
    print(f"{left}{f' for {hours} h' if rank != 'normal' else ''}"
          f"{', as its worktree' if left != rank else ''}  {shown}")
    return 0


# Reports

def minutes(seconds):
    return f"{seconds / MINUTE:.0f} min"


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
    ranks = ranks_in_force(files, now)
    jobs = everyone(files, scopes)
    running = [job for job in jobs if job["state"] == "running"]
    use = f"{card['use']} % in use" if card and card["use"] is not None else "use unknown"
    free = room(desk, scopes, running, now)
    print(f"Memory: {max(0, free):.0f} GB free for new jobs")
    holders = [job for job in jobs if job["state"] == "running" and job["card"]]
    shared = holders and all(job.get("share") for job in holders)
    held = None if not holders else (SHARED if shared else ALONE)
    card_left = unclaimed(card, holders, now)
    print(f"Card: {f'shared by {len(holders)}' if shared else 'held' if holders else 'free'}, {use}")
    for state, title in (("running", "Running"), ("waiting", "Waiting")):
        some = [job for job in jobs if job["state"] == state]
        if state == "waiting":
            some = serve_order(some, ranks, held, now, free=free, card=card_left)
            queued = [job for job in some if "pid" in job]
        print(f"{title}: {len(some) or 'none'}")
        for job in some:
            rank = rank_of(job, ranks) if state == "waiting" else "normal"
            wants = f"{rank}, " if rank != "normal" else ""
            wants += f"{job['mem']:.0f} GB" + (" + card" if job["card"] else "")
            if job.get("share"):
                wants += f" shared, {job['vram']} GB of it"
            took = minutes(now - job.get("started", job["since"]))
            if "started" in job and job["minutes"]:
                took += f" of {job['minutes']}"
            reason = job.get("why")
            if state == "waiting" and "pid" in job and (reason is None or "the card: in use" in reason):
                reason = refusal(queued, job["pid"], free, card_left, held, now, holders=holders) or reason
            why = f", for {reason}" if reason else ""
            unit = f" [{job['detached']}]" if job.get("detached") else ""
            print(f"  {job.get('pid', '-')}: {wants}, {took}{why}  {short(job)}{unit}")
    waiting = {job_key(job): job for job in jobs if job["state"] == "waiting" and "pid" in job}
    in_force = [(rank, end, tilde(key) if key.startswith("/") else f"job {waiting[key]['pid']}")
                for key, (rank, end) in ranks.items() if key.startswith("/") or key in waiting]
    print(f"Ranks: {len(in_force) or 'none'}")
    for rank, end, name in in_force:
        print(f"  {rank}, {minutes(end - now)} left  {name}")


def under50_card_wait(lines, start_at=None):
    """(under50_s, unknown_s): seconds in which a job waited for the card while
    running card holders used under 50 % of it (or could not be established).

    Each logged row records device-wide `gpu_util` as `card_use`, so overlapping
    holders are compared as device-wide readings rather than summed: all < 50 is
    under 50 %, all >= 50 is at or above 50 %, and missing or conflicting readings
    are unknown. Only pure card waits (`wait_card > 0` with `wait_mem == 0` and
    `wait_order == 0`) count as definite card waiting; memory-only waits
    (`wait_card == 0` and `wait_order == 0`) are excluded; mixed, order-only
    (which can reflect a memory reservation), or unsplit waits count as unknown
    when no definite card waiter overlaps.
    """
    card_rows = []
    points = set()
    for line in lines:
        if not line.get("card"):
            continue
        end = line["ended"]
        ran = max(0, line.get("ran") or 0)
        start = end - ran
        waited = max(0, line.get("waited") or 0)
        arr = start - waited
        if start_at is not None:
            if end <= start_at:
                continue
            arr = max(arr, start_at)
            start = max(start, start_at)
        wait_kind = None
        if arr < start:
            if "wait_mem" in line:
                w_card = line.get("wait_card") or 0
                w_order = line.get("wait_order") or 0
                w_mem = line.get("wait_mem") or 0
                if w_card > 0 and w_mem == 0 and w_order == 0:
                    wait_kind = "definite"
                elif w_card > 0 or w_order > 0:
                    wait_kind = "ambiguous"
            else:
                wait_kind = "ambiguous"
        card_rows.append((arr, start, end, line.get("card_use"), wait_kind))
        points.update((arr, start, end))
    ordered = sorted(points)
    under50 = unknown = 0.0
    for t0, t1 in zip(ordered, ordered[1:]):
        dt = t1 - t0
        if dt <= 0:
            continue
        has_def = any(kind == "definite" and arr <= t0 < start for arr, start, _, _, kind in card_rows)
        has_amb = any(kind == "ambiguous" and arr <= t0 < start for arr, start, _, _, kind in card_rows)
        if not has_def and not has_amb:
            continue
        holders = [use for _, start, end, use, _ in card_rows if start <= t0 < end]
        if not holders:
            continue
        if any(use is None for use in holders):
            unknown += dt
        elif max(holders) < 50:
            if has_def:
                under50 += dt
            else:
                unknown += dt
        elif min(holders) < 50:
            unknown += dt
    return under50, unknown


def today(desk, files):
    midnight = time.mktime((*time.localtime(desk.now())[:3], 0, 0, 0, 0, 0, -1))
    all_lines = log_lines(files)[0]
    sums = {}
    tot_wait = wait_mem = wait_card = wait_order = unsplit = 0
    for line in all_lines:
        if line["ended"] >= midnight:
            row = sums.setdefault(line["worktree"], [0, 0, 0])
            for at, value in enumerate((line["waited"], line["ran"], 1)):
                row[at] += value
            tot_wait += line["waited"]
            if "wait_mem" in line:
                wait_mem += line["wait_mem"]
                wait_card += line.get("wait_card", 0)
                wait_order += line.get("wait_order", 0)
            else:
                unsplit += line["waited"]
    under50, unknown = under50_card_wait(all_lines, start_at=midnight)
    print("Finished today, longest wait first")
    extra = f", older {minutes(unsplit)}" if unsplit else ""
    print(f"Total waited: {minutes(tot_wait)} "
          f"(memory {minutes(wait_mem)}, card {minutes(wait_card)}, order {minutes(wait_order)}{extra})")
    unk = f" (unknown {minutes(unknown)})" if unknown else ""
    print(f"Card waited under 50 % use: {minutes(under50)}{unk}")
    for place, (waited, ran, count) in sorted(sums.items(), key=lambda item: -item[1][0]):
        print(f"  waited {minutes(waited)}, ran {minutes(ran)}, {count} jobs  {place}")


class Watch:
    """Finds what needs a person; each thing is told once."""

    def __init__(self, files):
        self.files, self.told, self.uses = files, set(), {}
        self.read = log_lines(files)[1]

    def step(self, jobs, card, now):
        for job in jobs:
            name = (job["unit"], job["state"])
            waited = now - job["since"]
            if job["state"] == "waiting":
                if waited > PATIENCE * MINUTE and name not in self.told:
                    self.told.add(name)
                    yield f"waits {minutes(waited)} for {job.get('why')}: {short(job)}"
            elif job["card"] and not job.get("share") and card and card["use"] is not None:
                uses = self.uses.setdefault(name, deque())
                uses.append((now, card["use"]))
                while now - uses[0][0] > IDLE_MINUTES * MINUTE + SAMPLE:
                    uses.popleft()
                mean = sum(use for _, use in uses) / len(uses)
                full = now - uses[0][0] >= IDLE_MINUTES * MINUTE
                if full and mean < IDLE_USE and name not in self.told:
                    self.told.add(name)
                    yield f"holds the card at {mean:.0f} % use for {IDLE_MINUTES} min: {short(job)}"
        ended, self.read = log_lines(self.files, self.read)
        for line in ended:
            if line["limit"]:
                yield f"ended by its time limit after {minutes(line['ran'])}: {short(line)}"


def watch(desk, files):
    watcher = Watch(files)
    while True:
        for line in watcher.step(everyone(files, desk.scopes() or {}), desk.card(), desk.now()):
            print(line, flush=True)
        time.sleep(SAMPLE)


# Command line

def without_flock(command, card):
    """The command without a leading `flock [-o] <the card's lock>`, and whether it had one."""
    at = 0
    if command[:1] == ["env"]:
        at = next((n for n, word in enumerate(command) if n and "=" not in word), 0)
    end = at + 1
    while command[end:end + 1] and command[end] in ("-o", "--close", "-x", "--exclusive"):
        end += 1
    rest = command[end + 1:]
    if (os.path.basename("".join(command[at:at + 1])) == "flock" and command[end:end + 1] == [str(card)]
            and rest and not rest[0].startswith("-")):
        return command[:at] + rest, True
    return command, False


def whole(least, most=None):
    def read(text):
        value = int(text)
        if value < least or (most and value > most):
            raise argparse.ArgumentTypeError(f"{value} is not {least} to {most or 'any'}")
        return value
    return read


def parse_rank(argv):
    parser = argparse.ArgumentParser(prog=f"telperion-heavy {argv[0]}", allow_abbrev=False)
    parser.add_argument("name", help="a worktree's path or a part of it, or a waiting job's number")
    if argv[0] != "normal":
        parser.add_argument("--hours", type=whole(1, MOST_HOURS), help="when the rank ends")
    options = parser.parse_args(argv[1:])
    return argv[0], options.name, getattr(options, "hours", None) or RANK_HOURS


def parse(argv, files):
    parser = argparse.ArgumentParser(
        prog="telperion-heavy", allow_abbrev=False, usage="see telperion-heavy --help",
        description=__doc__.format(SHARED_GPU=SHARED_GPU, RANK_HOURS=RANK_HOURS, MOST_HOURS=MOST_HOURS),
        formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mem", type=whole(1), help="GB of memory, the job's cap")
    parser.add_argument("--card", action="store_true", help="the job needs the graphics card")
    parser.add_argument("--share", action="store_true", help="others may use the card too; implies --card")
    parser.add_argument("--minutes", type=whole(1, MOST_MINUTES), help="a card job's time limit")
    parser.add_argument("--gpu", type=whole(0), help="GB of video memory; implies --card")
    parser.add_argument("--detach", action="store_true", help="run as a unit of the service manager")
    parser.add_argument("--threads", type=whole(1), default=12)
    split = argv.index("--") if "--" in argv else len(argv)
    options, (command, flock) = parser.parse_args(argv[:split]), without_flock(argv[split + 1:], files.card)
    if not command:
        parser.error("no command after --")
    options.gpu = options.gpu or (SHARED_GPU if options.share else 0)
    options.card = options.card or flock or options.gpu > 0
    if options.minutes and not options.card:
        parser.error("--minutes is the time limit of a --card job")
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
    if argv and argv[0] in RANKS:
        return set_rank(desk, files, *parse_rank(argv))
    parser, options, command = parse(argv, files)
    # It would wait for ever, and hold the others up once it is the oldest.
    most = desk.memory()[0] / GB - RESERVE
    if options.mem > most:
        parser.error(f"{options.mem} GB asked; the desk has {most:.0f} for jobs")
    if options.card and os.environ.get("TELPERION_CARD"):
        parser.error("this command already runs inside a --card job; run it directly")
    if options.detach:
        return detach(files, argv)
    return Run(desk, files, options, command)()


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except KeyboardInterrupt:
        sys.exit(130)
