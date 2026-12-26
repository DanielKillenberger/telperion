"""The queue's tests: python3 -m unittest scripts/test_telperion_heavy.py

None needs a card, large memory or the desk's own queue: each has its own state
folder, and memory, card and clock are replaced. One runs a real systemd scope
and is skipped where there is no user manager. HEAVY=<script> runs the black-box
tests against another script, which is how the one it replaced is shown red.
"""
import contextlib
import fcntl
import importlib.util
import io
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
SCRIPT = os.environ.get("HEAVY", str(HERE / "telperion_heavy.py"))
spec = importlib.util.spec_from_file_location("telperion_heavy", HERE / "telperion_heavy.py")
heavy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(heavy)

GB = heavy.GB
QUIET = {"total": 10240, "free": 9000, "foreign": 1000, "use": 50, "scopes": {}}

SMI = """<nvidia_smi_log><gpu>
<fb_memory_usage><total>10240 MiB</total><used>900 MiB</used><free>9000 MiB</free></fb_memory_usage>
<utilization><gpu_util>50 %</gpu_util></utilization>
<processes>APPS</processes></gpu></nvidia_smi_log>"""

SYSTEMD_RUN = """#!/bin/bash
while [[ $1 == -* ]]; do
  case $1 in
    --unit=*) unit=${1#--unit=}; unit=${unit%.scope}.scope ;;
    -p) shift; [[ $1 == MemoryMax=* ]] && max=${1//[^0-9]/} ;;
  esac
  shift
done
echo $((max << 30)) > "$FAKE/scopes/$unit"
"$@"; code=$?
rm "$FAKE/scopes/$unit"
exit $code
"""
SYSTEMCTL = """#!/bin/bash
cd "$FAKE/scopes" || exit 1
case "$2 $*" in
  list-units*) ls ;;
  show*--value*) if [[ $* == *MemoryMax* ]]; then cat "${@: -1}"; else echo 0; fi ;;
  show*) for unit in *; do
    [[ -e $unit ]] && printf 'Id=%s\\nMemoryMax=%s\\nMemoryCurrent=0\\nControlGroup=/none\\n\\n' "$unit" "$(cat "$unit")"
  done ;;
esac
exit 0
"""
FREE = """#!/bin/bash
unit=1; [[ $1 == -b ]] && unit=$((1 << 30))
echo "total used free shared buff/cache available"
echo "Mem: $((64 * unit)) 0 0 0 0 $((14 * unit))"
"""


def eventually(check, seconds=8):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if check():
            return True
        time.sleep(0.05)
    return False


class FakeDesk:
    """A desk with 62 GB, `free` of them available, and a clock the test moves."""

    def __init__(self, free=20, card=QUIET):
        self.free, self.card_now, self.clock, self.running = free, card, 1_000_000, {}

    def now(self):
        return self.clock

    def memory(self):
        return 62 * GB, self.free * GB

    def scopes(self):
        return self.running

    def card(self):
        return self.card_now


class OwnState(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.at = Path(folder.name)
        self.env = {"TELPERION_HEAVY_STATE": str(self.at / "state")}
        self.files = heavy.Files(self.env)


def job(pid, since, mem, card=False, vram=0, share=False):
    return {"pid": pid, "since": since, "mem": mem, "card": card or share, "vram": vram,
            "share": share, "unit": f"u{pid}"}


class Turns(unittest.TestCase):
    def test_a_stream_of_small_jobs_cannot_hold_a_large_one_back(self):
        """10 GB free; 4 GB jobs of 6 minutes arrive every minute; one asks for 8."""
        large, starts = job(1, 0, 8), {}
        waiting, running = [large], [(180, 6)]  # something runs when the large one arrives
        for minute in range(40):
            now = minute * 60
            running = [(end, mem) for end, mem in running if end > now]
            waiting.append(job(100 + minute, now + 1, 4))
            for one in list(waiting):
                free = 10 - sum(mem for _, mem in running)
                if heavy.refusal(waiting, one["pid"], free, None, None, now) is None:
                    waiting.remove(one)
                    running.append((now + 360, one["mem"]))
                    starts[one["pid"]] = minute
            if large["pid"] in starts:
                break
        small = [minute for pid, minute in starts.items() if pid != 1]
        self.assertTrue(small, "younger jobs pass at first")
        self.assertLess(max(small), 10, "none passes once the oldest waited 10 minutes")
        self.assertLessEqual(starts[1], 16, "it starts when the last that passed ends")

    def test_an_older_job_that_can_start_goes_first(self):
        waiting = [job(1, 0, 6), job(2, 1, 6)]
        self.assertIsNone(heavy.refusal(waiting, 1, 10, None, None, 5))
        self.assertIn("memory", heavy.refusal(waiting, 2, 10, None, None, 5))

    def test_what_the_oldest_needs_is_kept_for_it_after_ten_minutes(self):
        waiting = [{**job(1, 0, 8, card=True), "need_ran": None},
                   {**job(2, 1, 4), "need_ran": None},
                   {**job(3, 2, 1, card=True), "need_ran": None}]
        # The card is free and only memory is short: R8 keeps memory from a younger CPU job,
        # while a smaller card job still passes until minute 10.
        self.assertIn("kept for card job 1", heavy.refusal(waiting, 2, 5, QUIET, None, 599))
        self.assertIn("memory", heavy.refusal(waiting, 2, 5, QUIET, None, 600))
        self.assertIsNone(heavy.refusal(waiting, 3, 5, QUIET, None, 599))
        self.assertIn("card", heavy.refusal(waiting, 3, 5, QUIET, None, 600))
        # When the head is a CPU job (or the card is held alone), a smaller CPU job passes until minute 10.
        cpu_head = [job(1, 0, 8), job(2, 1, 4)]
        self.assertIsNone(heavy.refusal(cpu_head, 2, 5, None, None, 599))
        self.assertIn("memory", heavy.refusal(cpu_head, 2, 5, None, None, 600))

    def test_an_overdue_job_lends_its_memory_while_the_card_is_all_it_lacks(self):
        """10 GB free; the oldest wants 8 and the card, which is held to minute 30, and
        4 GB jobs of 6 minutes arrive every minute."""
        oldest, starts, waiting, running = job(1, 0, 8, card=True), {}, [], []
        waiting.append(oldest)
        for minute in range(60):
            now = minute * 60
            running = [(end, mem) for end, mem in running if end > now]
            waiting.append(job(100 + minute, now + 1, 4))
            for one in list(waiting):
                free = 10 - sum(mem for _, mem in running)
                held = heavy.ALONE if minute < 30 else None
                if heavy.refusal(waiting, one["pid"], free, QUIET, held, now) is None:
                    waiting.remove(one)
                    running.append((now + 360, one["mem"]))
                    starts[one["pid"]] = minute
            if 1 in starts:
                break
        lent = [minute for pid, minute in starts.items() if pid != 1 and 10 < minute < 30]
        self.assertGreater(len(lent), 2, "others start while it waits for the card")
        self.assertLessEqual(starts[1], 30 + heavy.CARD_MINUTES, "it still gets its memory")
        self.assertIn("memory", heavy.refusal([oldest, job(2, 1, 4)], 2, 6, QUIET, heavy.ALONE, 600),
                      "nothing is lent once it lacks memory too")

    def test_shared_jobs_hold_the_card_together_while_their_video_memory_fits(self):
        one, two, alone = job(1, 0, 1, share=True, vram=3), job(2, 1, 1, share=True, vram=3), job(3, 2, 1, card=True)
        for held, starts in ((None, True), (heavy.SHARED, True), (heavy.ALONE, False)):
            self.assertEqual(heavy.refusal([one], 1, 9, QUIET, held, 0) is None, starts)
            self.assertEqual(heavy.refusal([alone], 3, 9, QUIET, held, 0) is None, held is None)
        # 8.8 GB free: the first took 1 of its 3, so 6.8 are left; two more jobs and a margin need 7.
        card = heavy.unclaimed({**QUIET, "scopes": {"u9": 1024}}, [job(9, 0, 1, share=True, vram=3)])
        self.assertIsNone(heavy.refusal([one, two], 1, 9, card, heavy.SHARED, 0))
        self.assertIn("3.8 GB free of the 4", heavy.refusal([one, two], 2, 9, card, heavy.SHARED, 0))

    def test_a_job_that_needs_the_card_alone_is_not_starved_by_shared_ones(self):
        waiting = [job(1, 0, 1, card=True), job(2, 1, 1, share=True, vram=1)]
        self.assertIsNone(heavy.refusal(waiting, 2, 9, QUIET, heavy.SHARED, 599))
        self.assertIn("card", heavy.refusal(waiting, 2, 9, QUIET, heavy.SHARED, 600))

    def test_the_queue_steps_back_from_a_card_the_owner_uses(self):
        waiting = [job(1, 0, 1, card=True, vram=4)]
        self.assertIsNone(heavy.refusal(waiting, 1, 9, QUIET, None, 0))
        game = {**QUIET, "foreign": 6000}
        self.assertIn("other programs", heavy.refusal(waiting, 1, 9, game, None, 0))
        full = {**QUIET, "free": 4000}
        self.assertIn("needs", heavy.refusal(waiting, 1, 9, full, None, 0))
        self.assertIn("no reading", heavy.refusal(waiting, 1, 9, {}, None, 0))
        self.assertIsNone(heavy.refusal(waiting, 1, 9, None, None, 0), "a desk without a card")


class Ranks(OwnState):
    """Which rank a job gets, and what the queue and `status` make of it."""

    def setUp(self):
        super().setUp()
        self.desk, self.children = FakeDesk(), []
        self.addCleanup(lambda: [(child.kill(), child.wait()) for child in self.children])
        self.git = ""  # what `git worktree list` prints
        output = mock.patch.object(heavy, "output", lambda *_: self.git)
        output.start()
        self.addCleanup(output.stop)

    def ticket(self, place, since, state="waiting", **more):
        """A ticket held by a process of its own; its number."""
        self.children.append(subprocess.Popen(["sleep", "60"]))
        pid = self.children[-1].pid
        heavy.save(self.files, {**job(pid, self.desk.clock + since, 8), "born": heavy.born(pid), "state": state,
                                "worktree": place, "command": "x", "minutes": None, "ranked": True, **more})
        return pid

    def call(self, *argv):
        out, told = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(told):
            code = heavy.main([str(word) for word in argv], self.desk, self.files)
        return code or 0, out.getvalue() + told.getvalue()

    def order(self):
        """The waiting jobs' numbers as `status` lists them."""
        lines = self.call("status")[1].split("Waiting:")[1].split("Ranks:")[0].splitlines()[1:]
        return [int(line.split(":")[0]) for line in lines]

    def test_first_and_last_worktrees_and_jobs_and_back(self):
        a, b, c = (self.ticket(f"/w/{name}", since) for since, name in enumerate(("aa", "bb", "cc")))
        self.assertEqual(self.order(), [a, b, c])
        self.assertEqual(self.call("first", "/w/cc")[0], 0)
        self.assertEqual(self.call("last", "aa")[0], 0)
        self.assertEqual(self.order(), [c, b, a])
        late = self.ticket("/w/cc", 9)
        self.assertEqual(self.order(), [c, late, b, a], "one queued later has the rank too")
        self.call("last", c)
        self.assertEqual(self.order(), [late, b, a, c], "a job's own rank goes before its worktree's")
        self.assertIn("first, as its worktree", self.call("normal", c)[1])
        self.assertEqual(self.order(), [c, late, b, a])
        self.call("normal", "cc")
        self.call("normal", "aa")
        self.assertEqual(self.order(), [a, b, c, late])

    def test_a_rank_ends_by_itself_and_starts_anew_when_set_again(self):
        a, b = self.ticket("/w/aa", 0), self.ticket("/w/bb", 1)
        self.call("first", "bb")
        self.desk.clock += 3 * 3600
        self.assertIn("first, 60 min left  /w/bb", self.call("status")[1])
        self.call("first", "bb")
        self.desk.clock += 4 * 3600 - 1
        self.assertEqual(self.order(), [b, a])
        self.desk.clock += 1
        self.assertEqual(self.order(), [a, b])
        self.assertIn("Ranks: none", self.call("status")[1])
        self.call("first", b, "--hours", "24")
        self.assertIn(f"first, 1440 min left  job {b}", self.call("status")[1])
        for hours in ("0", "25"):
            with self.assertRaises(SystemExit):
                self.call("first", "bb", "--hours", hours)

    def test_a_rank_set_while_another_call_looks_for_its_worktree_is_kept(self):
        a, b, c = (self.ticket(f"/w/{name}", since) for since, name in enumerate(("aa", "bb", "cc")))
        find = heavy.find_worktree

        def slowly(name, known):
            if name == "bb":
                self.desk.clock += 120
                self.call("first", "cc", "--hours", "24")
            return find(name, known)
        with mock.patch.object(heavy, "find_worktree", slowly):
            self.call("first", "bb")
        self.assertEqual(self.order(), [b, c, a])

    def test_a_missing_or_damaged_file_holds_no_ranks(self):
        a, b = self.ticket("/w/aa", 0), self.ticket("/w/bb", 1)
        for text in (None, "", "{", "[1]", "3", '{"/w/bb": 1}', '{"/w/bb": ["first"]}',
                     '{"/w/bb": ["first", "x"]}', '{"/w/bb": ["first", 1e999]}',
                     f'{{"/w/bb": ["first", {self.desk.clock + 60}], "/w/aa": ["2nd", 1]}}',
                     '{"/w/bb": [[], 9e9]}', "\0\0"):
            with self.subTest(text):
                if text is not None:
                    self.files.ranks.write_text(text)
                self.assertEqual(self.order(), [a, b])
        self.call("first", "bb")
        self.assertEqual(self.order(), [b, a], "and a new rank replaces it")

    def test_a_name_must_fit_one_worktree(self):
        self.ticket("/w/pine-one", 0)
        running = self.ticket("/w/pine-two", 1, state="running")
        code, told = self.call("first", "pine-")
        self.assertEqual(code, 1)
        self.assertIn("'pine-' fits 2 worktrees\n  /w/pine-one\n  /w/pine-two", told)
        for name in ("no-such-tree", "", running, 1):
            with self.subTest(name):
                code, told = self.call("first", name)
                self.assertEqual(code, 1)
                self.assertIn(f"no waiting job {name}" if name in (running, 1) else f"{name!r} fits no worktrees",
                              told)
        self.assertFalse(self.files.ranks.exists())
        self.ticket("/w/pine", 2)
        self.assertIn("/w/pine\n", self.call("first", "/w/pine")[1], "a whole path is never ambiguous")

    def test_a_folder_is_named_by_its_path_before_any_job_is_queued(self):
        tree, scratch = self.at / "tree", self.at / "scratch"
        for folder in (tree / ".git", tree / "src", scratch):
            folder.mkdir(parents=True)
        self.ticket(f"{scratch}-two", 0)
        self.ticket(f"{scratch}/child", 0)
        self.assertIn(f"{tree}\n", self.call("first", tree / "src")[1])
        with mock.patch.dict(os.environ, {"PATH": ""}):  # git is asked only where there is one
            self.assertIn(f"{scratch}\n", self.call("first", f"{scratch}/")[1])
        late = self.ticket(str(scratch), 5)
        self.assertEqual(self.order()[0], late)

    def test_a_worktree_of_this_checkout_is_known_before_its_first_job(self):
        self.git = "worktree /w/new-one\nHEAD 1\n\nworktree /w/other\n"
        self.assertIn("/w/new-one\n", self.call("first", "new-")[1])

    def test_jobs_of_the_script_before_ranks_keep_their_order(self):
        a, b = (self.ticket(f"/w/{name}", since, ranked=None) for since, name in enumerate(("aa", "bb")))
        self.call("first", "bb")
        self.assertEqual(self.order(), [a, b], "the younger one will not go first")
        self.assertIn("keeps its turn", self.call("first", b)[1])

    def test_a_job_never_waits_for_a_younger_one_that_knows_no_ranks(self):
        """That one waits for every older job, so each would wait for the other."""
        new, old = self.ticket("/w/aa", 0, card=True), self.ticket("/w/bb", 1, card=True, ranked=None)
        for call in (("first", "bb"), ("last", "aa")):
            self.call(*call)
            self.assertEqual(self.order(), [new, old], call)
            jobs = heavy.in_order(heavy.tickets(self.files, {}), heavy.ranks_in_force(self.files, self.desk.clock))
            self.assertIsNone(heavy.refusal(jobs, new, 20, QUIET, None, self.desk.clock))
        ranked = self.ticket("/w/cc", 2)
        self.call("first", ranked)
        self.assertEqual(self.order(), [ranked, new, old])

    def test_a_first_job_that_arrives_late_gets_the_kept_room(self):
        """5 GB free: neither 8 GB job fits, and a 4 GB one does."""
        old, late = self.ticket("/w/aa", 0, need_ran=None), self.ticket("/w/bb", 1200, card=True, need_ran=None)
        small = self.ticket("/w/cc", 1300, mem=4, need_ran=None)
        self.call("first", "bb")
        jobs = heavy.in_order(heavy.tickets(self.files, {}),
                              heavy.ranks_in_force(self.files, self.desk.clock))
        self.assertEqual([one["pid"] for one in jobs], [late, old, small])

        def why(pid, free, minute, held=None):
            return heavy.refusal(jobs, pid, free, QUIET, held, self.desk.clock + minute * 60)
        self.assertIsNone(why(small, 5, 29, heavy.ALONE), "the oldest is overdue, but it is not the head")
        self.assertIn("kept for card", why(small, 5, 29, None), "when the card is free, R8 keeps memory for late")
        self.assertIn("memory", why(small, 5, 30, heavy.ALONE), "now the head is")
        self.assertIn("memory", why(small, 5, 30, None))
        self.assertIsNone(why(old, 9, 30, heavy.ALONE), "the head lacks only the card, which this one does not take")
        self.assertIsNone(why(late, 8, 22))
        self.assertIn("memory", why(old, 8, 22), "what the head can start with is left to it")


class Card(unittest.TestCase):
    def test_each_scope_s_memory_counts_whatever_kind_of_process_took_it(self):
        apps = "".join(f"<process_info><pid>{pid}</pid><type>{kind}</type><used_memory>{taken}</used_memory>"
                       "</process_info>" for pid, kind, taken in (
                           (1, "G", "200 MiB"), (2, "C+G", "300 MiB"), (3, "G", "150 MiB"), (2, "C", "N/A")))
        groups = {"1": b"0::/app.slice/telperion-heavy-7.scope\n", "2": b"0::/app.slice/telperion-heavy-7.scope\n"}
        with mock.patch.object(heavy, "output", lambda *_: SMI.replace("APPS", apps)), \
                mock.patch.object(heavy, "proc", lambda pid, name: groups.get(pid, b"") if name == "cgroup" else b""), \
                mock.patch.object(heavy.shutil, "which", lambda _: "nvidia-smi"):
            self.assertEqual(heavy.Desk().card(), {"total": 10240, "free": 9000, "foreign": 400, "use": 50,
                                                   "scopes": {"telperion-heavy-7.scope": 500}})
        with mock.patch.object(heavy, "output", lambda *_: None), \
                mock.patch.object(heavy.shutil, "which", lambda _: "nvidia-smi"):
            self.assertEqual(heavy.Desk().card(), {}, "no reading")


class CommandLine(OwnState):
    def parsed(self, *argv):
        _, options, command = heavy.parse(list(argv), self.files)
        return options, command

    def test_the_old_form_is_a_card_job(self):
        lock = str(self.files.card)
        for old in (["flock", lock], ["flock", "-o", lock], ["/usr/bin/flock", "--close", lock]):
            options, command = self.parsed("5", "--threads", "3", "--", *old, "cargo", "test")
            self.assertEqual((options.card, options.minutes, command), (True, 10, ["cargo", "test"]))
        options, command = self.parsed("5", "--", "env", "A=1", "flock", "-o", lock, "x")
        self.assertEqual((options.card, command), (True, ["env", "A=1", "x"]))
        for other in (["flock", "-o", "/other", "x"], ["cat", lock], ["flock", lock, "-c", "x"],
                      ["printf", "%s", "flock", "-o", lock, "x"], ["env"], ["env", "A=1"]):
            options, command = self.parsed("5", "--", *other)
            self.assertEqual((options.card, command), (False, other))

    def test_a_shared_job_names_its_video_memory_or_gets_the_default(self):
        for argv, vram in ((["--share"], heavy.SHARED_GPU), (["--card", "--share", "--gpu", "1"], 1)):
            options, _ = self.parsed("5", *argv, "--", "x")
            self.assertEqual((options.card, options.share, options.gpu), (True, True, vram))
        options, _ = self.parsed("5", "--card", "--", "x")
        self.assertEqual((options.card, options.share, options.gpu), (True, False, 0))

    def test_what_is_refused(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for argv in (["8", "--card", "--minutes", "31", "--", "x"], ["8", "--minutes", "5", "--", "x"],
                     ["8", "--card"], ["0", "--", "x"], ["61", "--", "x"],
                     ["8", "--gpu", "10", "--", "x"]):
            with self.subTest(argv), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as refused:
                    heavy.main(argv, FakeDesk(), self.files)
                self.assertEqual(refused.exception.code, 2)


class Whole(OwnState):
    """The script as builders call it, with systemd, free and the card faked."""

    def setUp(self):
        super().setUp()
        (self.at / "scopes").mkdir()
        (self.at / "bin").mkdir()
        fakes = {"systemd-run": SYSTEMD_RUN, "systemctl": SYSTEMCTL, "free": FREE,
                 "nvidia-smi": f"#!/bin/bash\necho '{SMI}'\n"}
        for name, text in fakes.items():
            (self.at / "bin" / name).write_text(text)
            (self.at / "bin" / name).chmod(0o755)
        self.env = {**os.environ, **self.env, "FAKE": str(self.at), "XDG_RUNTIME_DIR": str(self.at),
                    "TELPERION_HEAVY_RESERVE": "2", "PATH": f"{self.at}/bin:{os.environ['PATH']}"}
        self.env.pop("TELPERION_CARD", None)
        self.lock = str(self.files.card)

    def heavy(self, *argv):
        child = subprocess.Popen([SCRIPT, *argv], env=self.env, cwd=self.at, start_new_session=True,
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

        def end():
            with contextlib.suppress(ProcessLookupError):
                os.killpg(child.pid, signal.SIGKILL)
            child.wait()
        self.addCleanup(end)
        return child

    def marks(self, name, then="sleep 60"):
        return ["bash", "-c", f"touch {self.at}/{name}; {then}"]

    def running(self, name):
        """A job that leaves its mark and ends once `done` is there."""
        return ["--", *self.marks(name, f"while [ ! -e {self.at}/done ]; do sleep 0.1; done")]

    def ran(self, name, seconds=8):
        return eventually((self.at / name).exists, seconds)

    def test_a_job_that_waits_for_the_card_leaves_its_memory_to_others(self):
        """12 GB: 2 run with the card, 8 wait for it, and 8 that need no card start."""
        self.heavy("2", "--", "flock", "-o", self.lock, *self.marks("first"))
        self.assertTrue(self.ran("first"))
        self.heavy("8", "--", "flock", "-o", self.lock, *self.marks("second"))
        time.sleep(4)
        self.heavy("8", "--", *self.marks("third"))
        self.assertTrue(self.ran("third"), "the job that needs no card waits for memory")
        self.assertFalse((self.at / "second").exists())

    def test_a_direct_user_of_the_lock_and_a_card_job_exclude_each_other(self):
        with open(self.lock, "a") as direct:
            fcntl.flock(direct, fcntl.LOCK_EX)
            self.heavy("1", "--card", "--", *self.marks(
                "card", f"readlink /proc/self/fd/* > {self.at}/open; touch {self.at}/read; "
                f"while [ ! -e {self.at}/done ]; do sleep 0.1; done"))
            self.assertFalse(self.ran("card", 3))
        self.assertTrue(self.ran("read"))
        with open(self.lock, "a") as direct:
            with self.assertRaises(BlockingIOError):
                fcntl.flock(direct, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertNotIn(".lock", (self.at / "open").read_text())
            (self.at / "done").touch()

            def free():
                with contextlib.suppress(BlockingIOError):
                    fcntl.flock(direct, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    return True
            self.assertTrue(eventually(free))

    def test_shared_jobs_run_together_and_hold_the_lock_against_the_rest(self):
        self.heavy("1", "--share", *self.running("one"))
        self.heavy("1", "--share", *self.running("two"))
        self.assertTrue(self.ran("one") and self.ran("two"))
        with open(self.lock, "a") as direct:
            fcntl.flock(direct, fcntl.LOCK_SH | fcntl.LOCK_NB)  # held shared, so this gets it
            fcntl.flock(direct, fcntl.LOCK_UN)
            with self.assertRaises(BlockingIOError):
                fcntl.flock(direct, fcntl.LOCK_EX | fcntl.LOCK_NB)
        self.heavy("1", "--card", *self.running("alone"))
        self.assertFalse(self.ran("alone", 3))
        (self.at / "done").touch()
        self.assertTrue(self.ran("alone"), "it starts once both have ended")

    def test_a_shared_job_waits_for_one_that_has_the_card_alone(self):
        self.heavy("1", "--card", *self.running("alone"))
        self.assertTrue(self.ran("alone"))
        self.heavy("1", "--share", *self.running("shared"))
        self.assertFalse(self.ran("shared", 3))
        (self.at / "done").touch()
        self.assertTrue(self.ran("shared"))

    def test_cancel_ends_the_job_with_that_number_and_no_other(self):
        ends = self.heavy("1", "--card", *self.running("ends"))
        self.assertTrue(self.ran("ends"))
        waits, stays = (self.heavy("1", "--card", *self.running(name)) for name in ("waits", "stays"))
        tickets = [self.files.jobs / f"{child.pid}.json" for child in (waits, stays)]
        self.assertTrue(eventually(lambda: all(ticket.exists() for ticket in tickets)))
        self.assertEqual(self.heavy("cancel", str(waits.pid)).wait(10), 0)
        self.assertEqual(waits.wait(10), 128 + signal.SIGTERM)
        self.assertIsNone(ends.poll())
        self.assertEqual(self.heavy("cancel", str(ends.pid)).wait(10), 0)
        self.assertEqual(ends.wait(10), 128 + signal.SIGTERM)
        self.assertTrue(self.ran("stays"), "the one left gets the card")
        self.assertFalse((self.at / "waits").exists())
        self.assertEqual(self.heavy("cancel", "1").wait(10), 1)

    def test_a_rank_reaches_the_jobs_that_already_wait(self):
        self.heavy("1", "--card", *self.running("holds"))
        self.assertTrue(self.ran("holds"))
        older = self.heavy("1", "--card", "--", *self.marks("older"))
        self.assertTrue(eventually((self.files.jobs / f"{older.pid}.json").exists))
        younger = self.heavy("1", "--card", "--", *self.marks("younger"))
        self.assertTrue(eventually((self.files.jobs / f"{younger.pid}.json").exists))
        self.assertEqual(self.heavy("first", str(younger.pid)).wait(10), 0)
        (self.at / "done").touch()
        self.assertTrue(self.ran("younger"))
        self.assertFalse((self.at / "older").exists())

    def test_a_queue_process_told_to_end_ends_its_job(self):
        child = self.heavy("1", "--card", "--", *self.marks("up", "exec sleep 60"))
        self.assertTrue(self.ran("up"))
        child.terminate()
        self.assertEqual(child.wait(10), 128 + signal.SIGTERM)
        self.assertEqual(list(self.files.jobs.iterdir()), [])
        self.assertEqual(heavy.log_lines(self.files)[0][0]["exit"], 128 + signal.SIGTERM)

    def test_learned_history_admits_two_jobs_together_while_keeping_their_cap(self):
        """12 GB free after 2 GB reserve: two 8 GB jobs would not fit on their caps,
        but past runs peaking at 1.5 GB let both run concurrently with MemoryMax=8G."""
        cmd = " ".join(self.marks("one", f"while [ ! -e {self.at}/done ]; do sleep 0.1; done"))
        seed = {"ended": int(time.time()) - 60, "worktree": str(self.at), "command": cmd,
                "waited": 0, "ran": 60, "asked_gb": 8, "peak_gb": 1.5, "card": False,
                "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False}
        self.files.log.write_text(json.dumps(seed) + "\n")
        # Both jobs run the same work signature (file path arg normalized via bash script).
        script = self.at / "job.sh"
        script.write_text(f"#!/bin/bash\ntouch \"$1\"\nwhile [ ! -e {self.at}/done ]; do sleep 0.1; done\n")
        script.chmod(0o755)
        seed["command"] = f"bash {script} {self.at}/prev.txt"
        self.files.log.write_text(json.dumps(seed) + "\n")
        a = self.heavy("8", "--", "bash", str(script), str(self.at / "a.txt"))
        b = self.heavy("8", "--", "bash", str(script), str(self.at / "b.txt"))
        self.assertTrue(self.ran("a.txt") and self.ran("b.txt"), "both run concurrently using history")
        caps = [int(p.read_text()) for p in (self.at / "scopes").iterdir()]
        self.assertEqual(caps, [8 * GB, 8 * GB], "each scope keeps its full 8 GB cap")
        (self.at / "done").touch()
        self.assertEqual((a.wait(10), b.wait(10)), (0, 0))
        lines = heavy.log_lines(self.files)[0][1:]
        self.assertEqual(len(lines), 2)
        for line in lines:
            self.assertIn("wait_mem", line)
            self.assertIn("wait_card", line)
            self.assertIn("wait_order", line)
            self.assertIs(line["share"], False)

    def test_child_started_inside_queued_job_inherits_parent_turn(self):
        """An outer queued job begins first; a middle job waits on the card; a child
        started inside the outer job counts its turn from the outer job and goes first."""
        holder = self.heavy("1", "--card", *self.running("holder"))
        self.assertTrue(self.ran("holder"))
        outer = self.heavy("1", "--", "bash", "-c",
                           f"touch {self.at}/outer_up; "
                           f"while [ ! -e {self.at}/launch_child ]; do sleep 0.1; done; "
                           f"{SCRIPT} 1 --card -- bash -c 'touch {self.at}/child_ran; "
                           f"while [ ! -e {self.at}/child_done ]; do sleep 0.1; done'")
        self.assertTrue(self.ran("outer_up"))
        time.sleep(0.2)
        middle = self.heavy("1", "--card", "--", *self.marks("middle_ran", "sleep 60"))
        self.assertTrue(eventually((self.files.jobs / f"{middle.pid}.json").exists))
        (self.at / "launch_child").touch()
        self.assertTrue(eventually(lambda: len(list(self.files.jobs.glob("*.json"))) >= 4))
        (self.at / "done").touch()
        self.assertTrue(self.ran("child_ran"), "child inherited outer turn ahead of middle")
        self.assertFalse((self.at / "middle_ran").exists())
        (self.at / "child_done").touch()
        self.assertEqual(outer.wait(10), 0)
        self.assertTrue(self.ran("middle_ran"))


class RealScope(OwnState):
    def setUp(self):
        super().setUp()
        try:
            subprocess.run(["systemd-run", "--user", "--scope", "--quiet", "true"], check=True,
                           stderr=subprocess.DEVNULL, timeout=10)
        except (OSError, subprocess.SubprocessError):
            self.skipTest("no systemd user manager")
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for name in ("MINUTE", "KILL_AFTER"):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
        heavy.KILL_AFTER = 1
        # Real scopes, memory and card replaced: the desk may be full or its owner playing.
        self.desk = heavy.Desk()
        self.desk.memory = lambda: (62 * GB, 1000 * GB)
        unit = f"telperion-heavy-{os.getpid()}.scope"
        self.desk.card = lambda: {**QUIET, "use": 40, "scopes": {unit: 1536}}

    def queue(self, *argv):
        told = io.StringIO()
        with contextlib.redirect_stderr(told):
            code = heavy.main(list(argv), self.desk, self.files)
        return code, told.getvalue(), heavy.log_lines(self.files)[0][-1]

    def leaves(self, after):
        """A command that starts a helper outside its process tree, deaf to TERM."""
        deaf = f"trap '' TERM; echo $$ >> {self.at}/pids; while :; do sleep 0.2; done"
        return ["bash", "-c", f'setsid -f bash -c "$0"; sleep 0.5; {after}', deaf]

    def assert_ended(self, count):
        pids = [int(pid) for pid in (self.at / "pids").read_text().split()]
        self.assertEqual(len(pids), count)
        self.assertEqual([pid for pid in pids if heavy.born(pid)], [])
        with open(self.files.card, "a") as lock:  # raises if anything still holds the card
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def started(self, command, delay=0):
        """The script on real scopes, with room for all and a quiet card."""
        (self.at / "bin").mkdir()
        shims = {"nvidia-smi": f"echo '{SMI}'",
                 "systemd-run": f'sleep {delay}; exec {shutil.which("systemd-run")} "$@"'}
        for name, text in shims.items():
            (self.at / "bin" / name).write_text(f"#!/bin/bash\n{text}\n")
            (self.at / "bin" / name).chmod(0o755)
        env = {**os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000",
               "PATH": f"{self.at}/bin:{os.environ['PATH']}"}
        env.pop("TELPERION_CARD", None)
        child = subprocess.Popen([HERE / "telperion_heavy.py", "1", "--card", "--", "bash", "-c", command],
                                 env=env, stderr=subprocess.DEVNULL)
        self.addCleanup(child.wait)
        self.addCleanup(child.kill)
        return child

    def test_the_card_stays_taken_until_a_killed_queue_process_s_job_has_ended(self):
        child = self.started(f"""setsid -f bash -c "trap 'sleep 1; exit' TERM; echo \\$\\$ > {self.at}/pids; """
                             'while :; do sleep 0.1; done"; sleep 60')
        self.assertTrue(eventually(lambda: (self.at / "pids").exists() and (self.at / "pids").read_text()))
        pid = int((self.at / "pids").read_text())
        child.kill()
        child.wait()
        self.assertIsNone(heavy.lock(self.files.card), "a direct user of the lock still waits")
        self.assertTrue(eventually(lambda: heavy.lock(self.files.card)))
        self.assertIsNone(heavy.born(pid))

    def test_a_queue_process_killed_while_it_starts_its_job_leaves_nothing(self):
        child = self.started(f"echo $$ > {self.at}/pids; exec sleep 60", delay=1)
        self.assertTrue(eventually(lambda: any(
            '"running"' in ticket.read_text() for ticket in self.files.jobs.glob("*.json"))))
        child.kill()
        child.wait()
        time.sleep(2)  # the launch would be through by now
        self.assertFalse((self.at / "pids").exists(), "the job never starts")
        self.assertTrue(heavy.lock(self.files.card))

    def test_a_queue_process_told_to_end_while_it_starts_its_job_leaves_nothing(self):
        child = self.started(f"echo $$ > {self.at}/pids; exec sleep 60", delay=1)
        self.assertTrue(eventually(lambda: any(
            '"running"' in ticket.read_text() for ticket in self.files.jobs.glob("*.json"))))
        child.terminate()
        self.assertEqual(child.wait(15), 128 + signal.SIGTERM)
        for pid in (self.at / "pids").read_text().split() if (self.at / "pids").exists() else []:
            self.assertIsNone(heavy.born(int(pid)))

    def test_a_detached_job_outlives_its_caller_and_gives_its_exit_code(self):
        env = {**os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000", "MARK": "a b"}
        env.pop("TELPERION_CARD", None)
        call = [HERE / "telperion_heavy.py"]

        def ask(*argv):
            return subprocess.run([*call, *argv], env=env, cwd=self.at, capture_output=True, text=True,
                                  timeout=30)
        command = 'echo "$MARK in $PWD"; while [ ! -e done ]; do sleep 0.1; done; exit 7'
        # The caller's whole session ends as it returns; the job goes on.
        started = subprocess.run([*call, "1", "--detach", "--", "bash", "-c", command], env=env, cwd=self.at,
                                 capture_output=True, text=True, timeout=30, start_new_session=True)
        unit = started.stdout.strip()
        self.addCleanup(subprocess.run, ["systemctl", "--user", "stop", unit], stderr=subprocess.DEVNULL)
        log = self.files.detached / f"{unit}.log"
        self.assertIn(str(log), started.stderr)
        self.assertTrue(eventually(lambda: f"a b in {self.at}" in log.read_text()), log.read_text())
        self.assertIn(f"[{unit}]", ask("status").stdout)
        (self.at / "done").touch()
        self.assertEqual(ask("wait", unit).returncode, 7)
        self.assertEqual(ask("wait", "no-such-unit").returncode, 2)

    def test_the_time_limit_ends_a_deaf_process_and_the_helper_it_left(self):
        heavy.MINUTE = 2
        code, told, line = self.queue("1", "--card", "--minutes", "1", "--", *self.leaves('eval "$0"'))
        self.assertEqual(code, 124)
        self.assertIn("TIME LIMIT", told)
        self.assertTrue(line["limit"])
        self.assertEqual((line["card_use"], line["asked_gb"], line["exit"]), (40, 1, 124))
        self.assertGreater(line["peak_gb"], 0)
        self.assertEqual((line["asked_gpu_gb"], line["peak_gpu_gb"]), (0, 1.5))
        self.assert_ended(2)

    def test_a_card_job_that_finishes_takes_its_helper_with_it(self):
        code, _, line = self.queue("1", "--card", "--", *self.leaves("exit 3"))
        self.assertEqual((code, line["exit"], line["limit"]), (3, 3, False))
        self.assert_ended(1)


class Reports(OwnState):
    def ticket(self, state, since, **more):
        """A ticket held by this process, or by its parent for a second one."""
        pid = more.pop("pid", os.getpid())
        one = {**job(pid, since, 8, card=True), "born": heavy.born(pid), "unit": f"u{pid}",
               "state": state, "worktree": "/w/one", "command": "cargo test", "minutes": 10, **more}
        heavy.save(self.files, one)

    def printed(self, *argv, desk):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(list(argv), desk, self.files)
        return out.getvalue()

    def finished(self, **more):
        line = {"ended": 1_000_000, "worktree": "/w/one", "command": "cargo test", "waited": 600,
                "ran": 120, "limit": False, **more}
        with open(self.files.log, "a") as log:
            log.write(json.dumps(line) + "\n")

    def test_status_names_who_holds_and_who_waits(self):
        desk = FakeDesk()
        self.ticket("running", desk.clock - 900, started=desk.clock - 240)
        self.ticket("waiting", desk.clock - 720, pid=os.getppid(), worktree="/w/two",
                    why="the card: in use")
        text = self.printed("status", desk=desk)
        self.assertIn("Card: held, 50 % in use", text)
        self.assertIn("8 GB + card, 4 min of 10  /w/one: cargo test", text)
        self.assertIn(f"8 GB + card, 12 min, for the card, held alone by job {os.getpid()}  /w/two: cargo test", text)
        self.assertNotIn("the card: in use", text)

    def test_status_says_when_the_card_is_shared(self):
        desk = FakeDesk()
        self.ticket("running", desk.clock - 60, started=desk.clock, share=True, vram=3)
        text = self.printed("status", desk=desk)
        self.assertIn("Card: shared by 1", text)
        self.assertIn("8 GB + card shared, 3 GB of it", text)

    def test_a_command_that_asks_for_over_twice_its_peak_is_told_what_to_ask_for(self):
        asks = {**job(1, 0, 7, share=True, vram=3), "command": "draw"}
        runs = [{"command": "draw", "peak_gb": peak, "peak_gpu_gb": 1.7} for peak in (6.0, 0.5, 3.0, 1.0, 2.0, 0.8)]
        told = heavy.advice(runs, asks)  # the first run is the sixth from the end
        self.assertEqual(told, "7 GB of memory asked, at most 3.0 used in the last 5 runs: ask for 4")
        self.assertIn("ask for --gpu 1", heavy.advice([{**run, "peak_gpu_gb": 0.5} for run in runs], asks))
        self.assertEqual(heavy.advice(runs, {**asks, "mem": 6}), "", "twice the peak is still right")
        self.assertEqual(heavy.advice(runs[2:], asks), "", "four runs say too little")
        self.assertEqual(heavy.advice(runs, {**asks, "command": "other"}), "")
        old = [{"command": "draw", "peak_gb": None} for _ in runs]  # from before video memory was kept
        self.assertEqual(heavy.advice(old, asks), "")

    def test_a_spoiled_line_of_the_log_stops_no_job(self):
        self.files.log.write_bytes(b'{"command": "a"}\n\0\0\0\n{"command": "b"}\n')
        self.assertEqual([line["command"] for line in heavy.log_lines(self.files)[0]], ["a", "b"])

    def test_today_sums_each_worktree(self):
        desk = FakeDesk()
        for more in ({}, {"waited": 60}, {"worktree": "/w/two", "waited": 6000},
                     {"ended": desk.clock - 200_000}):
            self.finished(**more)
        text = self.printed("status", "--today", desk=desk)
        self.assertIn("waited 11 min, ran 4 min, 2 jobs  /w/one", text)
        self.assertLess(text.index("/w/two"), text.index("/w/one"))

    def test_watch_speaks_once_and_only_when_needed(self):
        self.finished(limit=True)  # before the watch began
        watch, said = heavy.Watch(self.files), []
        holder = {"unit": "a", "state": "running", "card": True, "since": 0,
                  "worktree": "/w/one", "command": "ue"}
        waiter = {**holder, "unit": "b", "state": "waiting", "why": "the card: in use"}
        for now in range(0, 1200, 5):
            use = 50 if now < 300 else 4
            said += [(now, line) for line in watch.step([holder, waiter], {**QUIET, "use": use}, now)]
            if now < 600:  # a shared job is not blamed for the card's use
                self.assertEqual(list(watch.step([{**holder, "unit": "c", "share": True}],
                                                 {**QUIET, "use": 0}, now)), [])
        self.assertEqual(len(said), 2, said)
        self.assertIn("holds the card", said[0][1])
        self.assertTrue(300 < said[0][0] <= 490, said)
        self.assertIn("waits 10 min", said[1][1])
        self.finished(limit=True, ran=600)
        self.finished()
        self.assertEqual(list(watch.step([], QUIET, 1200)),
                         ["ended by its time limit after 10 min: /w/one: cargo test"])

    def test_a_dead_queue_process_keeps_only_what_its_scope_holds(self):
        gone = subprocess.Popen(["true"])
        gone.wait()
        self.ticket("running", 1, pid=gone.pid, born=1.5, unit="left")
        self.assertEqual(len(heavy.tickets(self.files, {"left": {}})), 1)
        self.assertEqual(heavy.tickets(self.files, {}), [])
        self.assertEqual(list(self.files.jobs.iterdir()), [])


class UnrealScript(OwnState):
    def on_card(self, env):
        """Runs the script's own on_card with a stage lock open, as the script has it."""
        text = (HERE / "ue-visual-qa.sh").read_text()
        body = text[text.index("on_card() {"):]
        body = body[:body.index("\n}\n") + 3]
        lock = self.files.card
        probe = f"readlink /proc/self/fd/*; flock -n {lock} echo free || echo taken"
        return subprocess.run(
            ["bash", "-c", f"GPU_LOCK={lock}; exec 9>{self.at}/stage.lock\n{body}on_card bash -c '{probe}'"],
            env={**os.environ, **env}, capture_output=True, text=True, timeout=10).stdout

    def test_it_takes_the_lock_alone_but_not_inside_a_card_job(self):
        for env, lock in (({"TELPERION_CARD": ""}, "taken"), ({"TELPERION_CARD": "1"}, "free")):
            out = self.on_card(env)
            self.assertEqual(out.split()[-1], lock)
            self.assertNotIn(".lock", out, "no child inherits a lock")


class SimDesk:
    """Simulated desk memory and card for log replay through the queue's own admission code."""

    def __init__(self, avail_gb=26.0, vram_total_mib=10240, foreign_mib=1800, total_ram_gb=62.0):
        self.avail_gb, self.total_ram_gb = avail_gb, total_ram_gb
        self.vram_total_mib, self.foreign_mib = vram_total_mib, foreign_mib
        self.used_ram_gb, self.used_vram_mib, self.scope_vram = 0.0, 0.0, {}

    def memory(self):
        avail = max(0.0, self.avail_gb - self.used_ram_gb)
        return int(self.total_ram_gb * GB), int(avail * GB)

    def card(self):
        free = self.vram_total_mib - self.foreign_mib - self.used_vram_mib
        return {"total": self.vram_total_mib, "free": free, "foreign": self.foreign_mib,
                "use": 50, "scopes": dict(self.scope_vram)}


def _parse_time(value):
    if isinstance(value, (int, float)):
        return float(value)
    import datetime
    return datetime.datetime.fromisoformat(value).timestamp()


def _resolve_ranks(ranks, worktrees):
    """Expand rank entries `(start, end, worktree_or_substr, rank)` to full worktree paths."""
    resolved = []
    for entry in ranks:
        if isinstance(entry, dict):
            start, end, target, rank = entry["start"], entry["end"], entry["worktree"], entry["rank"]
        else:
            start, end, target, rank = entry
        start_ts = _parse_time(start)
        end_ts = float("inf") if end is None else _parse_time(end)
        matches = [wt for wt in worktrees if target == wt or target in wt] or [target]
        for wt in matches:
            resolved.append((start_ts, end_ts, wt, rank))
    return resolved


def _is_gate_part(item):
    cmd = item["command"]
    return (item["card"]
            and "nextest run" in cmd
            and any(tag in cmd for tag in (
                "a_graphics_card_answers", "package(telperion-render)", "package(telperion-tune)",
                "-p telperion-render", "-p telperion-tune")))


def replay(rows, *, module=heavy, pre_rows=(), avail_gb=26.0, foreign_mib=1800,
           vram_total_mib=10240, profile="const", ranks=(), holds=(), inherit_parents=True):
    """Replay log rows through `module`'s own admission code (no copy of the rules).

    Assumptions where log.jsonl lacks fields (pre-R7 logs):
    - Arrival time is `ended - ran - waited` (open-loop; fixed arrivals).
    - `share` is `row["share"]` if present, else `card and (asked_gpu_gb or 0) > 0`.
    - Desk available RAM before RESERVE is `avail_gb`, card VRAM is `vram_total_mib` MiB
      with `foreign_mib` MiB held by the desktop, optional timed `ranks` and external card `holds`.
    - Usage `profile`: "const" (job sits at its recorded peak for the whole run),
      "ramp" (linear 20%..100% over the first half, steady after), or "late60"
      (20% RAM and 0 VRAM for min(60s, half duration), then peak).
    """
    has_smart = hasattr(module, "add_history")
    has_r1 = hasattr(module, "drain_end")
    has_r3 = hasattr(module, "turn_of")
    history = {}
    if has_smart:
        module.add_history(history, pre_rows)

    parent_gates = []
    if inherit_parents and has_r3:
        for row in rows:
            if "gate.py --device" in row.get("command", ""):
                st = row["ended"] - max(0, row["ran"])
                parent_gates.append((st - row["waited"], st, row["ended"], row["worktree"]))

    items = []
    for idx, row in enumerate(rows):
        end = row["ended"]
        ran = max(0, row["ran"])
        arr = end - ran - row["waited"]
        agpu = row.get("asked_gpu_gb") or 0
        card = bool(row.get("card"))
        share = bool(row["share"]) if "share" in row else (card and agpu > 0)
        mins = row.get("minutes") if card else None
        item = {
            "pid": idx + 1, "born": 1, "since": arr, "ran": ran, "mem": row["asked_gb"],
            "peak_real": row["asked_gb"] if row.get("peak_gb") is None else row["peak_gb"],
            "card": card, "share": share, "vram": agpu if card else 0,
            "gpu_peak_real": (agpu if card else 0) if row.get("peak_gpu_gb") is None else row["peak_gpu_gb"],
            "unit": f"u{idx + 1}", "command": row["command"], "worktree": row["worktree"],
            "ranked": True, "minutes": mins, "raw": row,
        }
        if parent_gates and _is_gate_part(item):
            for parr, pst, pend, pwt in parent_gates:
                if row["worktree"] == pwt and pst <= arr <= pend and end <= pend + 2:
                    item["origin"] = parr
                    break
        items.append(item)
    items.sort(key=lambda item: (item["since"], item["pid"]))

    worktrees = sorted({item["worktree"] for item in items})
    rank_sched = _resolve_ranks(ranks, worktrees)
    hold_sched = [(_parse_time(h["start"]), _parse_time(h["end"])) if isinstance(h, dict)
                  else (_parse_time(h[0]), _parse_time(h[1])) for h in holds]
    event_times = sorted({ts for s, e, _, _ in rank_sched for ts in (s, e) if ts != float("inf")}
                         | {ts for s, e in hold_sched for ts in (s, e)})

    def ranks_at(now):
        return {wt: (rank, e) for s, e, wt, rank in rank_sched if s <= now < e}

    def turn(job_w):
        return module.turn_of(job_w) if has_r3 else job_w["since"]

    desk = SimDesk(avail_gb=avail_gb, vram_total_mib=vram_total_mib, foreign_mib=foreign_mib)
    waiting, running = [], {}
    next_i, n = 0, len(items)
    total_wait = card_wait = noncard_wait = wait_mem = wait_card = wait_order = 0.0
    card_under50_s = card_under50_unknown_s = 0.0
    max_short_wait = max_short_share_wait = max_alone_wait = 0.0
    max_peak_ram = max_peak_vram = 0.0
    ram_overshoots = vram_overshoots = alone_overlaps = 0
    r1_passes = 0
    r1_delays = []
    ram_limit = avail_gb - module.RESERVE
    vram_free = (vram_total_mib - foreign_mib) / 1024
    t = items[0]["since"] if items else 0

    def sample_usage(rj, start, end, now):
        elapsed = now - start
        dur = max(1, end - start)
        if profile == "const":
            cram, cvram = rj["peak_real"], rj["gpu_peak_real"]
            return cram, cvram, cram, start, cvram, (start if cvram > 0 else None)
        if profile == "ramp":
            ramp_end = dur * 0.5
            frac = min(1.0, 0.2 + 0.8 * (elapsed / max(1, ramp_end)))
            cram, cvram = rj["peak_real"] * frac, rj["gpu_peak_real"] * frac
            pat = now if elapsed < ramp_end else start + ramp_end
            return cram, cvram, cram, pat, cvram, (pat if cvram > 0 else None)
        spike = min(60, dur * 0.5)
        if elapsed < spike:
            cram = rj["peak_real"] * 0.2
            return cram, 0.0, cram, start, 0.0, None
        cram, cvram = rj["peak_real"], rj["gpu_peak_real"]
        return cram, cvram, cram, start + spike, cvram, (start + spike if cvram > 0 else None)

    def build_state(now):
        scopes, run_all, run_card = {}, [], []
        desk.used_ram_gb = desk.used_vram_mib = 0.0
        desk.scope_vram = {}
        for start, end, rj in running.values():
            cram, cvram, sram, pat, svram, gpat = sample_usage(rj, start, end, now)
            desk.used_ram_gb += cram
            scopes[rj["unit"]] = {"max": int(rj["mem"] * module.GB),
                                  "now": int(cram * module.GB), "peak": int(sram * module.GB)}
            rj["peak_gb"], rj["peak_at"] = sram, pat
            rj["gpu_peak_gb"], rj["gpu_peak_at"] = svram, gpat
            run_all.append(rj)
            if rj["card"]:
                run_card.append(rj)
                desk.used_vram_mib += cvram * 1024
                desk.scope_vram[rj["unit"]] = cvram * 1024
        active_ranks = ranks_at(now)
        held = None if not run_card else (module.SHARED if all(j.get("share") for j in run_card) else module.ALONE)
        if held is None and any(s <= now < e for s, e in hold_sched):
            held = module.ALONE
        drain_at = None
        if has_smart:
            for job_w in waiting:
                mem, vram = module.estimate(history, job_w)
                job_w.update(need_mem=mem, need_vram=vram)
                if has_r1:
                    job_w["need_ran"] = module.estimate_ran(history, job_w) if job_w.get("share") else None
            free = module.room(desk, scopes, run_all, now)
            card = module.unclaimed(desk.card(), run_card, now)
            if has_r1 and held == module.SHARED:
                drain_at = module.drain_end(history, run_card, now)
            ordered = module.serve_order(waiting, active_ranks, held, now)
        else:
            free = module.room(desk, scopes)
            card = module.unclaimed(desk.card(), run_card)
            ordered = module.in_order(waiting, active_ranks)
        return scopes, run_all, run_card, free, card, held, ordered, drain_at

    def ask_refusal(ordered, pid, free, card, held, now, drain_at, run_card):
        if has_r1:
            return module.refusal(ordered, pid, free, card, held, now, drain_at=drain_at, holders=run_card)
        return module.refusal(ordered, pid, free, card, held, now)

    def admit(now):
        nonlocal total_wait, card_wait, noncard_wait, max_short_wait, max_short_share_wait, max_alone_wait
        nonlocal max_peak_ram, max_peak_vram, ram_overshoots, vram_overshoots, alone_overlaps, r1_passes
        changed = True
        while changed and waiting:
            changed = False
            scopes, run_all, run_card, free, card, held, ordered, drain_at = build_state(now)
            for job_w in ordered:
                why = ask_refusal(ordered, job_w["pid"], free, card, held, now, drain_at, run_card)
                if why is None:
                    if (has_r1 and job_w.get("share") and held == module.SHARED and run_card
                            and any(not j.get("share") and j["card"] and (
                                (idx == 0 and now - turn(j) >= module.PATIENCE * module.MINUTE)
                                or now - turn(j) >= module.RANK_PATIENCE * module.MINUTE)
                                for idx, j in enumerate(ordered[:ordered.index(job_w)]))):
                        r1_passes += 1
                        actual_drain = max(end for _, end, rj in running.values() if rj["card"])
                        r1_delays.append(max(0.0, (now + job_w["ran"]) - actual_drain))
                    waiting.remove(job_w)
                    w = now - job_w["since"]
                    total_wait += w
                    if job_w["card"]:
                        card_wait += w
                        if not job_w["share"]:
                            max_alone_wait = max(max_alone_wait, w)
                        elif job_w["ran"] < 180:
                            max_short_share_wait = max(max_short_share_wait, w)
                    else:
                        noncard_wait += w
                    if job_w["ran"] < 180:
                        max_short_wait = max(max_short_wait, w)
                    job_w["started"] = now
                    running[job_w["pid"]] = (now, now + job_w["ran"], job_w)
                    cur_card = [rj for _, _, rj in running.values() if rj["card"]]
                    if len(cur_card) > 1 and any(not rj.get("share") for rj in cur_card):
                        alone_overlaps += 1
                    sum_ram = sum(rj["peak_real"] for _, _, rj in running.values())
                    sum_vram = sum(rj["gpu_peak_real"] for _, _, rj in running.values() if rj["card"])
                    max_peak_ram = max(max_peak_ram, sum_ram)
                    max_peak_vram = max(max_peak_vram, sum_vram)
                    if sum_ram > ram_limit:
                        ram_overshoots += 1
                    if sum_vram > vram_free:
                        vram_overshoots += 1
                    changed = True
                    break

    while next_i < n or running or waiting:
        cands = []
        if next_i < n:
            cands.append(items[next_i]["since"])
        if running:
            cands.append(min(end for _, end, _ in running.values()))
        for ts in event_times:
            if ts > t:
                cands.append(ts)
                break
        if waiting:
            thresholds = [module.PATIENCE]
            if hasattr(module, "RANK_PATIENCE") and module.RANK_PATIENCE != module.PATIENCE:
                thresholds.append(module.RANK_PATIENCE)
            for job_w in waiting:
                base = turn(job_w)
                for mins in thresholds:
                    due = base + mins * module.MINUTE
                    if due > t:
                        cands.append(due)
            if has_smart:
                gpu_settle = getattr(module, "GPU_SETTLE", module.SETTLE)
                gpu_steady = getattr(module, "GPU_STEADY", module.STEADY)
                for start, end, rj in running.values():
                    dur = max(1, end - start)
                    pairs = ((module.SETTLE, module.STEADY),)
                    if rj.get("share") and (gpu_settle, gpu_steady) != (module.SETTLE, module.STEADY):
                        pairs += ((gpu_settle, gpu_steady),)
                    for settle_s, steady_s in pairs:
                        if profile == "const":
                            wake = start + max(settle_s, steady_s)
                        elif profile == "ramp":
                            wake = max(start + settle_s, start + dur * 0.5 + steady_s)
                        else:
                            wake = max(start + settle_s, start + min(60, dur * 0.5) + steady_s)
                        if t < wake < end:
                            cands.append(wake)
        if not cands:
            raise ValueError(f"replay could not admit {len(waiting)} job(s)")
        nt = min(cands)
        dt = nt - t
        if dt > 0 and waiting:
            scopes, run_all, run_card, free, card, held, ordered, drain_at = build_state(t)
            card_waiter = False
            for job_w in ordered:
                why = ask_refusal(ordered, job_w["pid"], free, card, held, t, drain_at, run_card)
                if why is not None:
                    if job_w["card"] and "card" in why:
                        card_waiter = True
                    solo = ask_refusal([job_w], job_w["pid"], free, card, held, t, None, run_card)
                    if solo is None:
                        wait_order += dt
                    elif "memory" in solo and "card" in solo:
                        wait_mem += dt / 2
                        wait_card += dt / 2
                    elif "memory" in solo:
                        wait_mem += dt
                    else:
                        wait_card += dt
            if card_waiter and held is not None:
                if not run_card:
                    card_under50_unknown_s += dt
                else:
                    uses = [rj["raw"].get("card_use") for rj in run_card]
                    if any(u is None for u in uses):
                        card_under50_unknown_s += dt
                    elif len(uses) == 1:
                        if uses[0] < 50:
                            card_under50_s += dt
                    elif sum(uses) < 50:
                        card_under50_s += dt
                    elif min(uses) < 50:
                        card_under50_unknown_s += dt
        t = nt
        for pid in [pid for pid, (_, end, _) in running.items() if end <= t]:
            _, _, rj = running.pop(pid)
            if has_smart:
                module.add_history(history, [rj["raw"]])
        while next_i < n and items[next_i]["since"] <= t:
            waiting.append(items[next_i])
            next_i += 1
        admit(t)

    return {
        "jobs": n, "total_wait_s": total_wait, "card_wait_s": card_wait,
        "noncard_wait_s": noncard_wait, "wait_mem_s": wait_mem,
        "wait_card_s": wait_card, "wait_order_s": wait_order,
        "max_short_wait_s": max_short_wait, "max_short_share_wait_s": max_short_share_wait,
        "max_alone_wait_s": max_alone_wait, "alone_overlaps": alone_overlaps,
        "card_under50_s": card_under50_s, "card_under50_unknown_s": card_under50_unknown_s,
        "r1_passes": r1_passes, "r1_max_delay_s": max(r1_delays, default=0.0),
        "r1_sum_delay_s": sum(r1_delays),
        "max_peak_ram_gb": round(max_peak_ram, 2), "ram_limit_gb": round(ram_limit, 2),
        "max_peak_vram_gb": round(max_peak_vram, 2), "vram_free_gb": round(vram_free, 2),
        "ram_overshoots": ram_overshoots, "vram_overshoots": vram_overshoots,
    }


class Counting(unittest.TestCase):
    def test_work_key_groups_same_work_across_worktrees_hashes_and_args_and_separates_slices(self):
        a = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/aaaa-1111/.config/nextest.toml")
        a2 = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
              "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        b = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:9/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        self.assertEqual(heavy.work_key(a), heavy.work_key(a2))
        self.assertNotEqual(heavy.work_key(a), heavy.work_key(b))
        self.assertEqual(heavy.slice_fallback(heavy.work_key(a)), heavy.slice_fallback(heavy.work_key(b)))
        self.assertEqual(
            heavy.work_key("target/sweep/species.sh target/sweep/teak.json target/sweep/oak.json"),
            heavy.work_key("target/sweep/species.sh target/sweep/lime.json target/sweep/birch.json"),
        )
        self.assertEqual(
            heavy.work_key("target/ci/deps/telperion_render-80f84ae92f1bf324 --exact foo"),
            heavy.work_key("target/ci/deps/telperion_render-abcdef0123456789 --exact foo"),
        )
        self.assertEqual(
            heavy.work_key("bash /w/one/run.sh /w/one/a.json", "/w/one"),
            heavy.work_key("bash /w/two/run.sh /w/two/b.json", "/w/two"),
        )
        self.assertEqual(
            heavy.work_key("env PICTURES=/tmp/v1/a npm run test:landscape"),
            heavy.work_key("env PICTURES=/tmp/v2/b npm run test:landscape"),
        )
        self.assertNotEqual(
            heavy.work_key("cargo test -p telperion-render --lib -- compile_size"),
            heavy.work_key("cargo test -p telperion-render --lib -- cost_tests"),
        )
        # Absolute interpreter paths keep distinct script identities and match bare interpreter calls.
        self.assertNotEqual(
            heavy.work_key("/usr/bin/python3 /w/scripts/light.py /tmp/out.json"),
            heavy.work_key("/usr/bin/python3 /w/scripts/heavy.py /tmp/in.json"),
        )
        self.assertEqual(
            heavy.work_key("/usr/bin/python3 scripts/light.py /tmp/a.json"),
            heavy.work_key("python3 scripts/light.py /tmp/b.json"),
        )

    def test_estimate_learns_ram_vram_and_ignores_short_failures(self):
        history = {}
        heavy.add_history(history, [
            {"command": "bash /w/one/draw.sh a.json", "worktree": "/w/one", "peak_gb": 0.05, "peak_gpu_gb": 0.0, "ran": 2, "exit": 1},
            {"command": "bash /w/two/draw.sh b.json", "worktree": "/w/two", "peak_gb": 2.0, "peak_gpu_gb": 1.0, "ran": 80, "exit": 0},
            {"command": "bash /w/two/draw.sh c.json", "worktree": "/w/two", "peak_gb": 2.4, "peak_gpu_gb": 1.2, "ran": 95, "exit": 1},
        ])
        asks = {**job(1, 0, 8, share=True, vram=4), "command": "bash /w/three/draw.sh d.json", "worktree": "/w/three"}
        # Short failure (2s, exit 1) is ignored; long failure (95s >= 30s) counts.
        self.assertEqual(heavy.estimate(history, asks), (3.0, 1.5))
        # Unknown work counts in full.
        unknown = {**asks, "command": "brand-new"}
        self.assertEqual(heavy.estimate(history, unknown), (8.0, 4.0))
        # Estimate never exceeds the asked cap.
        small_ask = {**asks, "mem": 2, "vram": 1}
        self.assertEqual(heavy.estimate(history, small_ask), (2.0, 1.0))

    def test_gate_part_uses_own_slice_history_and_falls_back_when_absent(self):
        history = {}
        cmd = lambda n: f"sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:{n}/12"
        heavy.add_history(history, [
            {"command": cmd(4), "worktree": "/w/one", "peak_gb": 0.6, "peak_gpu_gb": 0.96, "ran": 40, "exit": 0},
            {"command": cmd(5), "worktree": "/w/two", "peak_gb": 2.4, "peak_gpu_gb": 2.0, "ran": 120, "exit": 0},
        ])
        part = lambda n: {**job(n, 0, 4, share=True, vram=3), "command": cmd(n), "worktree": "/w/three"}
        # Part 4 is counted for its own past peak (0.6*1.25=0.75 RAM, 0.96*1.25=1.2 VRAM), not part 5's.
        self.assertEqual(heavy.estimate(history, part(4)), (0.75, 1.2))
        self.assertEqual(heavy.estimate_ran(history, part(4)), 50.0)
        # Part 5 keeps its own larger peak.
        self.assertEqual(heavy.estimate(history, part(5)), (3.0, 2.5))
        self.assertEqual(heavy.estimate_ran(history, part(5)), 150.0)
        # Part 7 has no history of its own and keeps today's pooled slice estimate (from parts 4 and 5).
        self.assertEqual(heavy.estimate(history, part(7)), (3.0, 2.5))
        self.assertEqual(heavy.estimate_ran(history, part(7)), 150.0)
        # A brand-new slice family with no pooled history falls back to asked caps.
        other = {**job(1, 0, 4, share=True, vram=3), "command": "cargo test --partition slice:1/6", "worktree": "/w/three"}
        self.assertEqual(heavy.estimate(history, other), (4.0, 3.0))
        self.assertIsNone(heavy.estimate_ran(history, other))

    def test_running_job_lowers_count_only_after_settle_and_steady_and_snaps_back_on_growth(self):
        desk = FakeDesk(free=12)
        running = {**job(1, 0, 8, share=True, vram=4), "started": 100, "need_mem": 8.0, "need_vram": 4.0,
                   "peak_gb": 2.0, "peak_at": 110, "gpu_peak_gb": 1.0, "gpu_peak_at": 102}
        scopes = {"u1": {"max": 8 * GB, "now": 2 * GB, "peak": 2 * GB}}
        card = {**QUIET, "scopes": {"u1": 1024}}
        # Before GPU_SETTLE (100 + 15): full 4 GB VRAM counted -> promised = 3 GB VRAM.
        self.assertAlmostEqual(heavy.unclaimed(card, [running], 114)["free"], 9000 - 3072, places=0)
        # At GPU_SETTLE (115) with gpu_peak_at=102 (13s >= GPU_STEADY): VRAM lowers to 1.0*1.35=1.35 GB.
        self.assertAlmostEqual(heavy.unclaimed(card, [running], 115)["free"], 9000 - 0.35 * 1024, places=0)
        # If GPU peak is not yet steady (gpu_peak_at=110, only 5s < GPU_STEADY): stays at full 4 GB until 120.
        gpu_rising = {**running, "gpu_peak_at": 110}
        self.assertAlmostEqual(heavy.unclaimed(card, [gpu_rising], 119)["free"], 9000 - 3072, places=0)
        self.assertAlmostEqual(heavy.unclaimed(card, [gpu_rising], 120)["free"], 9000 - 0.35 * 1024, places=0)
        # If live VRAM jumps past recorded gpu_peak_gb + 64 MiB: immediately cancels VRAM discount.
        gpu_spiked = {**QUIET, "scopes": {"u1": 1200}}
        self.assertAlmostEqual(heavy.unclaimed(gpu_spiked, [running], 120)["free"], 9000 - (4096 - 1200), places=0)
        # Before RAM SETTLE (100 + 60): full 8 GB RAM counted -> promised = 6 GB RAM.
        self.assertAlmostEqual(heavy.room(desk, scopes, [running], 159), 4.0, places=2)
        # At RAM SETTLE (160) with peak_at=110 (50s >= STEADY): RAM counts 2.0*1.35=2.7.
        self.assertAlmostEqual(heavy.room(desk, scopes, [running], 160), 10.0 - 0.7, places=2)
        # If RAM peak is not yet steady (peak_at = 140, only 20s < STEADY): stays at full 8 GB.
        rising = {**running, "peak_at": 140}
        self.assertAlmostEqual(heavy.room(desk, scopes, [rising], 160), 4.0, places=2)
        # If live cgroup peak jumps past recorded peak + 64 MiB: immediately cancels discount.
        spiked = {"u1": {"max": 8 * GB, "now": 2 * GB, "peak": int(2.2 * GB)}}
        self.assertAlmostEqual(heavy.room(desk, spiked, [running], 160), 4.0, places=2)
        # If job grows past what it was counted for (say need_mem=3, now=5): room reflects live 5 GB.
        over = {**running, "need_mem": 3.0}
        desk_low = FakeDesk(free=9)  # 12 - 3 extra GB taken by the growing job
        over_scopes = {"u1": {"max": 8 * GB, "now": 5 * GB, "peak": 5 * GB}}
        self.assertAlmostEqual(heavy.room(desk_low, over_scopes, [over], 160), 7.0, places=2)
        # VRAM never lowers before the job has used the card (gpu_peak_gb == 0).
        no_gpu = {**running, "gpu_peak_gb": 0.0, "gpu_peak_at": 110}
        self.assertAlmostEqual(heavy.unclaimed({**QUIET, "scopes": {}}, [no_gpu], 200)["free"],
                               9000 - 4096, places=0)

    def test_old_script_scopes_and_tickets_still_count_full_cap(self):
        desk = FakeDesk(free=12)
        scopes = {"old.scope": {"max": 8 * GB, "now": 1 * GB}}
        # No ticket for old.scope -> counts full 8 GB cap.
        self.assertAlmostEqual(heavy.room(desk, scopes, [], 200), 3.0, places=2)
        # Old-format ticket without need_mem / need_vram -> counts full mem / vram.
        old_ticket = {**job(1, 0, 8, share=True, vram=3), "unit": "old.scope", "started": 0}
        self.assertAlmostEqual(heavy.room(desk, scopes, [old_ticket], 200), 3.0, places=2)
        self.assertAlmostEqual(heavy.unclaimed({**QUIET, "scopes": {}}, [old_ticket], 200)["free"],
                               9000 - 3072, places=0)

    def test_exclusive_card_jobs_run_one_after_another_when_card_is_free(self):
        s1 = {**job(1, 0, 2, share=True, vram=2), "ranked": True, "worktree": "/w/a", "born": 1, "need_mem": 2.0}
        a1 = {**job(2, 10, 2, card=True), "ranked": True, "worktree": "/w/b", "born": 1, "need_mem": 2.0}
        a2 = {**job(3, 20, 2, card=True), "ranked": True, "worktree": "/w/c", "born": 1, "need_mem": 2.0}
        cpu = {**job(4, 5, 8), "ranked": True, "worktree": "/w/d", "born": 1, "need_mem": 8.0}
        # Card free, head not overdue -> exclusive card jobs go ahead of sharing jobs in same rank.
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1, a2], {}, None, 100)], [2, 3, 1])
        # Relative order before the first sharing job is preserved (CPU does not jump ahead of earlier exclusive).
        a0 = {**job(5, 0, 2, card=True), "ranked": True, "worktree": "/w/e", "born": 1, "need_mem": 2.0}
        s2 = {**job(6, 15, 2, share=True, vram=2), "ranked": True, "worktree": "/w/f", "born": 1, "need_mem": 2.0}
        self.assertEqual([j["pid"] for j in heavy.serve_order([a0, cpu, s2], {}, None, 100)], [5, 4, 6])
        # Card held SHARED -> order unchanged.
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1], {}, heavy.SHARED, 100)], [1, 2])
        # Head overdue (>= 10 min) -> sharing job is not starved by exclusive jobs.
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1], {}, None, 600)], [1, 2])
        # Ranks still win: a `first` sharing job stays ahead of a `normal` exclusive job.
        ranks = {"/w/a": ("first", 9999)}
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1], ranks, None, 100)], [1, 2])
        # Mixed-version compatibility: an old-script card ticket (no `need_mem`, ranked=True) keeps common in_order.
        old_a = {**job(7, 10, 2, card=True), "ranked": True, "worktree": "/w/g", "born": 1}
        mixed = [s1, old_a]
        new_order = heavy.serve_order(mixed, {}, None, 100)
        old_order = heavy.in_order(mixed, {})
        self.assertEqual([j["pid"] for j in new_order], [j["pid"] for j in old_order])
        self.assertIsNone(heavy.refusal(new_order, s1["pid"], 10, QUIET, None, 100))
        self.assertIn("card", heavy.refusal(old_order, old_a["pid"], 10, QUIET, None, 100))

    def test_overdue_head_keeps_ten_minute_patience_rule(self):
        alone = {**job(1, 0, 2, card=True), "need_mem": 2.0, "need_vram": 0.0}
        short_s = {**job(2, 20, 2, share=True, vram=2), "need_mem": 2.0, "need_vram": 1.0}
        self.assertIsNone(heavy.refusal([alone, short_s], 2, 10, QUIET, heavy.SHARED, 599))
        self.assertIn("card", heavy.refusal([alone, short_s], 2, 10, QUIET, heavy.SHARED, 600))


class WaitAccountingAndReplay(OwnState):
    def test_gradual_continuous_growth_never_qualifies_as_steady(self):
        for ram_step, gpu_step in ((512 * 1024, 12), (4 * 1024, 1)):
            with self.subTest(ram_step=ram_step, gpu_step=gpu_step):
                desk = FakeDesk(free=12)
                _, opts, cmd = heavy.parse(["8", "--share", "--gpu", "4", "--", "echo", "hi"], self.files)
                run = heavy.Run(desk, self.files, opts, cmd)
                run.job.update(state="running", started=desk.clock, need_mem=8.0, need_vram=4.0)
                group = self.at / f"cgroup_{ram_step}"
                group.mkdir()
                run.scope = {"group": group, "max": 8 * GB, "now": 0}
                start = desk.clock
                ram_bytes, gpu_mib = 100 * (1 << 20), 100
                for step in range(260):
                    desk.clock = start + step * 0.25
                    ram_bytes += ram_step
                    (group / "memory.peak").write_text(str(ram_bytes))
                    run.read_peak()
                    if step % 8 == 0:
                        gpu_mib += gpu_step
                        desk.card_now = {**QUIET, "scopes": {run.job["unit"]: gpu_mib}}
                        run.sample_peaks()
                scope = {"max": 8 * GB, "now": ram_bytes, "peak": ram_bytes}
                self.assertAlmostEqual(heavy.counted_mem(run.job, scope, desk.clock), 8.0, places=2)
                self.assertAlmostEqual(heavy.counted_vram(run.job, gpu_mib, desk.clock), 4.0, places=2)
                # Once growth stops for STEADY seconds, both lower cleanly.
                desk.clock += heavy.STEADY + 1
                self.assertLess(heavy.counted_mem(run.job, scope, desk.clock), 1.0)
                self.assertLess(heavy.counted_vram(run.job, gpu_mib, desk.clock), 1.0)

    def test_log_records_share_and_wait_split_and_today_prints_them(self):
        desk = FakeDesk(free=4)
        entries = [
            {"ended": desk.clock, "worktree": "/w/one", "command": "a", "waited": 180,
             "wait_mem": 120, "wait_card": 60, "wait_order": 0, "ran": 60, "share": True, "limit": False},
            {"ended": desk.clock, "worktree": "/w/two", "command": "b", "waited": 240,
             "wait_mem": 0, "wait_card": 180, "wait_order": 60, "ran": 30, "share": False, "limit": False},
        ]
        self.files.log.write_text("\n".join(json.dumps(e) for e in entries) + "\n")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status", "--today"], desk, self.files)
        text = out.getvalue()
        self.assertIn("Total waited: 7 min (memory 2 min, card 4 min, order 1 min)", text)
        self.assertIn("waited 4 min, ran 0 min, 1 jobs  /w/two", text)
        # Mixed legacy (without wait_mem) and new entries show legacy waiting explicitly.
        legacy = {"ended": desk.clock, "worktree": "/w/old", "command": "c", "waited": 600, "ran": 30, "limit": False}
        with open(self.files.log, "a") as log:
            log.write(json.dumps(legacy) + "\n")
        out2 = io.StringIO()
        with contextlib.redirect_stdout(out2):
            heavy.main(["status", "--today"], desk, self.files)
        self.assertIn("Total waited: 17 min (memory 2 min, card 4 min, order 1 min, older 10 min)", out2.getvalue())

    def test_status_displays_waiting_jobs_in_serve_order(self):
        desk = FakeDesk()
        s_proc = subprocess.Popen(["sleep", "60"])
        a_proc = subprocess.Popen(["sleep", "60"])
        self.addCleanup(lambda: [(p.kill(), p.wait()) for p in (s_proc, a_proc)])
        heavy.save(self.files, {**job(s_proc.pid, desk.clock, 2, share=True, vram=2), "born": heavy.born(s_proc.pid),
                                "state": "waiting", "worktree": "/w/a", "command": "share", "minutes": 10,
                                "ranked": True, "need_mem": 2.0})
        heavy.save(self.files, {**job(a_proc.pid, desk.clock + 10, 2, card=True), "born": heavy.born(a_proc.pid),
                                "state": "waiting", "worktree": "/w/b", "command": "alone", "minutes": 10,
                                "ranked": True, "need_mem": 2.0})
        desk.clock += 20
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status"], desk, self.files)
        waiting_section = out.getvalue().split("Waiting:")[1].split("Ranks:")[0]
        self.assertLess(waiting_section.index(f"{a_proc.pid}:"), waiting_section.index(f"{s_proc.pid}:"))

    def test_run_records_share_and_initial_lock_wait_and_reconciles_rounding(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        desk = FakeDesk(free=20)
        _, opts, cmd = heavy.parse(["8", "--share", "--gpu", "3", "--", "echo", "hi"], self.files)
        run = heavy.Run(desk, self.files, opts, cmd)
        # Simulate 0.9 s initial queue-lock wait before immediate admission.
        def slow_look():
            desk.clock += 0.9
            return None, None
        run.look = slow_look
        run.start = lambda: run.job.update(state="running", started=desk.clock)
        run.wait_turn()
        run.child = object()
        desk.clock += 5
        run.close(0)
        logged = heavy.log_lines(self.files)[0][-1]
        self.assertTrue(logged["share"])
        self.assertEqual((logged["waited"], logged["wait_mem"], logged["wait_card"], logged["wait_order"]),
                         (1, 0, 0, 1))
        # Rounding reconciliation keeps splits summing to waited.
        run2 = heavy.Run(desk, self.files, opts, cmd)
        run2.record_wait("mem", 0.4)
        run2.record_wait("card", 0.4)
        run2.record_wait("order", 0.4)
        run2.child = object()
        run2.job["started"] = run2.job["since"] + 1.2
        desk.clock = run2.job["started"] + 5
        run2.close(0)
        logged2 = heavy.log_lines(self.files)[0][-1]
        self.assertEqual(logged2["waited"], logged2["wait_mem"] + logged2["wait_card"] + logged2["wait_order"])

    def test_replay_rejects_unadmitted_jobs_and_does_not_clip_peaks(self):
        impossible = [{"ended": 1000, "worktree": "/w/a", "command": "big", "waited": 0, "ran": 60,
                       "asked_gb": 25, "peak_gb": 10.0, "card": False, "asked_gpu_gb": 0,
                       "peak_gpu_gb": None, "exit": 0, "limit": False}]
        with self.assertRaises(ValueError):
            replay(impossible, module=heavy, avail_gb=26.0)
        # Three concurrent jobs whose recorded peaks exceed their caps (8.01 GB each) trip R4 on 24 GB.
        over = [{"ended": 1060, "worktree": "/w/a", "command": f"j{i}", "waited": 0, "ran": 60,
                 "asked_gb": 7, "peak_gb": 8.01, "card": False, "asked_gpu_gb": 0,
                 "peak_gpu_gb": None, "exit": 0, "limit": False} for i in range(3)]
        res = replay(over, module=heavy, avail_gb=26.0)
        self.assertGreater(res["ram_overshoots"], 0)
        self.assertAlmostEqual(res["max_peak_ram_gb"], 24.03, places=2)

    def test_replay_reduces_waiting_and_never_exceeds_safe_memory(self):
        # Synthetic burst: repeated 6 GB / 3 GB-VRAM jobs that peak at 1.5 GB / 0.8 GB,
        # plus long one-off scripts and an exclusive card job.
        t0 = 1_000_000
        pre = [
            {"ended": t0 - 100, "worktree": "/w/base", "command": "cargo test --partition slice:1/12",
             "waited": 0, "ran": 60, "asked_gb": 6, "peak_gb": 1.5, "card": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.8, "exit": 0, "limit": False},
        ]
        rows = []
        for i in range(12):
            arr = t0 + i * 10
            rows.append({
                "ended": arr + 90, "worktree": f"/w/wt{i % 3}",
                "command": f"cargo test --partition slice:{i + 1}/12",
                "waited": 0, "ran": 90, "asked_gb": 6, "peak_gb": 1.5, "card": True,
                "asked_gpu_gb": 3, "peak_gpu_gb": 0.8, "exit": 0, "limit": False,
            })
        # Add 3 long no-history scripts asking 8 GB (peak 1.5 GB)
        for i in range(3):
            arr = t0 + i * 15
            rows.append({
                "ended": arr + 240, "worktree": f"/w/s{i}", "command": f"bash /tmp/oneoff_{i}.sh",
                "waited": 0, "ran": 240, "asked_gb": 8, "peak_gb": 1.5, "card": False,
                "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False,
            })
        # Baseline: old full-cap rules (no history, no decay) via a minimal wrapper calling heavy.refusal
        # without smart fields.
        class OldRules:
            GB = heavy.GB
            MINUTE = heavy.MINUTE
            PATIENCE = heavy.PATIENCE
            RESERVE = heavy.RESERVE
            SHARED = heavy.SHARED
            ALONE = heavy.ALONE
            room = staticmethod(lambda desk, scopes: heavy.room(desk, scopes))
            unclaimed = staticmethod(lambda card, running: heavy.unclaimed(card, running))
            in_order = staticmethod(heavy.in_order)
            refusal = staticmethod(lambda w, me, f, c, h, now: heavy.refusal(w, me, f, c, h, now))

        before = replay(rows, module=OldRules, avail_gb=18.0, foreign_mib=1800)
        for prof in ("const", "ramp", "late60"):
            after = replay(rows, module=heavy, pre_rows=pre, avail_gb=18.0, foreign_mib=1800, profile=prof)
            self.assertLess(after["total_wait_s"], before["total_wait_s"] * 0.5, (prof, before, after))
            self.assertEqual(after["ram_overshoots"], 0, (prof, after))
            self.assertEqual(after["vram_overshoots"], 0, (prof, after))


class ShortJobsAndDrain(OwnState):
    def test_short_sharing_job_with_history_passes_overdue_alone_job_before_drain(self):
        history = {}
        heavy.add_history(history, [
            {"command": "long_share", "worktree": "/w/a", "ran": 1200, "exit": 0, "limit": False},
            {"command": "long_share", "worktree": "/w/a", "ran": 1500, "exit": 0, "limit": False},
            {"command": "long_share", "worktree": "/w/a", "ran": 45, "exit": 143, "limit": False},  # signal kill ignored
            {"command": "long_share", "worktree": "/w/a", "ran": 1800, "exit": 124, "limit": True},  # time limit kept
            {"command": "short_share", "worktree": "/w/b", "ran": 80, "exit": 0, "limit": False},
            {"command": "short_share", "worktree": "/w/b", "ran": 100, "exit": 0, "limit": False},
            {"command": "too_long_share", "worktree": "/w/c", "ran": 1400, "exit": 0, "limit": False},
        ])
        running = {**job(90, 0, 4, share=True, vram=2), "started": 100, "minutes": 30,
                   "command": "long_share", "worktree": "/w/a"}
        # Median of [1200, 1500, 1800] = 1500 -> expected end = 1600.
        self.assertEqual(heavy.drain_end(history, [running], 700), 1600)
        # Running job with no history -> drain_end is None.
        no_hist_run = {**running, "command": "brand_new"}
        self.assertIsNone(heavy.drain_end(history, [no_hist_run], 700))

        alone = {**job(1, 0, 4, card=True), "command": "alone", "worktree": "/w/x", "need_ran": None}
        short_s = {**job(2, 50, 2, share=True, vram=2), "command": "short_share", "worktree": "/w/b",
                   "need_ran": heavy.estimate_ran(history, {"command": "short_share", "worktree": "/w/b"})}
        no_hist_s = {**job(3, 60, 2, share=True, vram=2), "command": "unknown_share", "worktree": "/w/b", "need_ran": None}
        long_s = {**job(4, 70, 2, share=True, vram=2), "command": "too_long_share", "worktree": "/w/c",
                  "need_ran": heavy.estimate_ran(history, {"command": "too_long_share", "worktree": "/w/c"})}
        waiting = [alone, short_s, no_hist_s, long_s]
        now = 700  # alone has waited 700s >= 600s; running finishes at 1600 (900s left).
        drain = heavy.drain_end(history, [running], now)
        # short_s (need_ran = 125s <= 900s) passes!
        self.assertIsNone(heavy.refusal(waiting, 2, 16, QUIET, heavy.SHARED, now, drain_at=drain, holders=[running]))
        # no_hist_s (without history) and long_s (1750s > 900s) stay blocked behind alone job 1!
        why_no_hist = heavy.refusal(waiting, 3, 16, QUIET, heavy.SHARED, now, drain_at=drain, holders=[running])
        why_long = heavy.refusal(waiting, 4, 16, QUIET, heavy.SHARED, now, drain_at=drain, holders=[running])
        self.assertIn("behind alone job 1", why_no_hist)
        self.assertIn("draining job 90", why_no_hist)
        self.assertIn("behind alone job 1", why_long)
        # Without drain_at (running job has no history), short_s does NOT pass either.
        self.assertIsNotNone(heavy.refusal(waiting, 2, 16, QUIET, heavy.SHARED, now, drain_at=None, holders=[running]))
        # A second short sharing job still respects remaining VRAM after the first passing one claims its VRAM.
        short_s2 = {**short_s, "pid": 5, "vram": 4}
        tight_card = {**QUIET, "free": 6144}  # 6 GB free: short_s takes 2, leaving 4 < 4+1 for short_s2
        self.assertIsNone(heavy.refusal([alone, short_s, short_s2], 2, 16, tight_card, heavy.SHARED, now,
                                        drain_at=drain, holders=[running]))
        why_s2 = heavy.refusal([alone, short_s, short_s2], 5, 16, tight_card, heavy.SHARED, now,
                               drain_at=drain, holders=[running])
        self.assertIn("4.0 GB free of the 5", why_s2)
        self.assertIn("behind job 2", why_s2)

    def test_ranked_sharing_jobs_cannot_keep_alone_job_out_forever_and_respect_old_scripts(self):
        ranks = {"/w/first": ("first", 99999)}
        first_s = {**job(1, 500, 2, share=True, vram=2), "ranked": True, "worktree": "/w/first", "born": 1,
                   "need_mem": 2.0, "need_ran": None}
        first_short = {**job(2, 510, 2, share=True, vram=2), "ranked": True, "worktree": "/w/first", "born": 1,
                       "need_mem": 2.0, "need_ran": 100.0}
        alone = {**job(3, 0, 2, card=True), "ranked": True, "worktree": "/w/norm", "born": 1,
                 "need_mem": 2.0, "need_ran": None}
        # Before RANK_PATIENCE (599s): first sharing jobs stay ahead of normal alone job.
        self.assertEqual([j["pid"] for j in heavy.serve_order([first_s, alone], ranks, heavy.SHARED, 599)], [1, 3])
        # At RANK_PATIENCE (600s): alone job moves ahead of higher-rank sharing jobs.
        ordered = heavy.serve_order([first_s, first_short, alone], ranks, heavy.SHARED, 600)
        self.assertEqual([j["pid"] for j in ordered], [3, 1, 2])
        # While shared with drain_at=1200: first_s (no history) is blocked, first_short (100s <= 600s) still runs!
        self.assertIsNotNone(heavy.refusal(ordered, 1, 16, QUIET, heavy.SHARED, 600, drain_at=1200))
        self.assertIsNone(heavy.refusal(ordered, 2, 16, QUIET, heavy.SHARED, 600, drain_at=1200))
        # When card drains (held=None): alone job starts immediately ahead of first_s!
        ordered_free = heavy.serve_order([first_s, alone], ranks, None, 600)
        self.assertEqual([j["pid"] for j in ordered_free], [3, 1])
        self.assertIsNone(heavy.refusal(ordered_free, 3, 16, QUIET, None, 600))
        self.assertIn("behind job 3", heavy.refusal(ordered_free, 1, 16, QUIET, None, 600))
        # Higher-rank alone job keeps precedence over normal capped alone job even when queued
        # AFTER first_s, while first_s defers behind both and is still blocked by drain!
        first_alone = {**job(4, 550, 2, card=True), "ranked": True, "worktree": "/w/first", "born": 1,
                       "need_mem": 2.0, "need_ran": None}
        ordered_two_alone = heavy.serve_order([first_s, first_alone, alone], ranks, heavy.SHARED, 600)
        self.assertEqual([j["pid"] for j in ordered_two_alone], [4, 3, 1])
        self.assertIn("behind alone job 3", heavy.refusal(ordered_two_alone, 1, 16, QUIET, heavy.SHARED, 600))
        # Inherited origin on a same-rank sharing gate part cannot bypass an overdue alone job's drain or free-card turn.
        gate_s = {**job(6, 590, 2, share=True, vram=2), "ranked": True, "worktree": "/w/norm", "born": 1,
                  "origin": 10, "need_mem": 2.0, "need_ran": None}
        ordered_gate = heavy.serve_order([gate_s, alone], {}, heavy.SHARED, 600)
        self.assertEqual([j["pid"] for j in ordered_gate], [3, 6])
        self.assertIn("behind alone job 3", heavy.refusal([gate_s, alone], 6, 16, QUIET, heavy.SHARED, 600))
        self.assertEqual([j["pid"] for j in heavy.serve_order([gate_s, alone], {}, None, 600)], [3, 6])
        # A genuinely older same-rank sharing job keeps its turn ahead of a younger overdue alone job.
        older_s = {**job(8, 0, 2, share=True, vram=2), "ranked": True, "worktree": "/w/norm", "born": 1,
                   "need_mem": 2.0, "need_ran": None}
        younger_a = {**job(9, 100, 2, card=True), "ranked": True, "worktree": "/w/norm", "born": 1,
                     "need_mem": 2.0, "need_ran": None}
        self.assertEqual([j["pid"] for j in heavy.serve_order([older_s, younger_a], {}, heavy.SHARED, 700)], [8, 9])
        self.assertIsNone(heavy.refusal([older_s, younger_a], 8, 16, QUIET, heavy.SHARED, 700))
        # Mixed-version safety: old-script alone ticket (no `need_ran`) is not promoted ahead of new first_s,
        # and an old-script first_alone between first_s and new alone prevents reordering across it.
        old_alone = {**job(5, 0, 2, card=True), "ranked": True, "worktree": "/w/norm", "born": 1, "need_mem": 2.0}
        self.assertEqual([j["pid"] for j in heavy.serve_order([first_s, old_alone], ranks, None, 600)], [1, 5])
        old_first_alone = {**job(7, 550, 2, card=True), "ranked": True, "worktree": "/w/first", "born": 1, "need_mem": 2.0}
        # On a shared card, R2 does not defer first_s across old_first_alone (no `need_ran`);
        # on a free card, #395's batching puts old_first_alone ahead of first_s in both versions.
        self.assertEqual([j["pid"] for j in heavy.serve_order([first_s, old_first_alone, alone], ranks, heavy.SHARED, 600)],
                         [1, 7, 3])
        self.assertEqual([j["pid"] for j in heavy.serve_order([first_s, old_first_alone, alone], ranks, None, 600)],
                         [7, 1, 3])

    def test_nested_job_inherits_parent_turn_without_skewing_logged_wait(self):
        # Unit check on inherited_since and turn_of
        self.assertEqual(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "500"}), 500.0)
        self.assertIsNone(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "1500"}))  # future ignored
        self.assertIsNone(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "bogus"}))
        self.assertIsNone(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "nan"}))
        alone = {**job(1, 200, 2, card=True), "ranked": True, "worktree": "/w/a", "born": 1, "need_ran": None}
        gate_part = {**job(2, 500, 2, share=True, vram=2), "ranked": True, "worktree": "/w/b", "born": 1,
                     "origin": 100, "need_ran": 60.0}
        # Gate part arrived at 500, after alone (200), but its gate began at 100 -> goes ahead of alone!
        self.assertEqual([j["pid"] for j in heavy.in_order([alone, gate_part], {})], [2, 1])
        # Logged wait in Run.close still uses own `since`, not `origin`.
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        desk = FakeDesk(free=20)
        desk.clock = 500
        _, opts, cmd = heavy.parse(["2", "--", "echo", "hi"], self.files)
        with mock.patch.dict(os.environ, {"TELPERION_HEAVY_SINCE": "100"}):
            run = heavy.Run(desk, self.files, opts, cmd)
        self.assertEqual(run.job["origin"], 100.0)
        self.assertEqual(run.job["since"], 500)
        run.job["started"] = 505
        run.record_wait("order", 5)
        run.child = object()
        desk.clock = 520
        run.close(0)
        logged = heavy.log_lines(self.files)[0][-1]
        self.assertEqual(logged["waited"], 5)

    def test_status_explains_who_holds_and_behind_whom_each_job_waits(self):
        desk = FakeDesk(free=10)
        procs = [subprocess.Popen(["sleep", "60"]) for _ in range(4)]
        self.addCleanup(lambda: [(p.kill(), p.wait()) for p in procs])
        r_pid, a_pid, s_pid, m_pid = [p.pid for p in procs]
        # r_pid shares the card, a_pid (overdue alone) waits for it to drain, s_pid waits behind a_pid,
        # m_pid waits on memory behind overdue a_pid? Give desk tight memory only when a_pid lacks mem.
        heavy.save(self.files, {**job(r_pid, desk.clock - 1000, 2, share=True, vram=2), "born": heavy.born(r_pid),
                                "state": "running", "started": desk.clock - 800, "worktree": "/w/r",
                                "command": "long_share", "minutes": 30, "ranked": True})
        heavy.save(self.files, {**job(a_pid, desk.clock - 700, 4, card=True), "born": heavy.born(a_pid),
                                "state": "waiting", "worktree": "/w/a", "command": "alone", "minutes": 10,
                                "ranked": True, "need_mem": 4.0, "need_ran": None})
        heavy.save(self.files, {**job(s_pid, desk.clock - 60, 2, share=True, vram=2), "born": heavy.born(s_pid),
                                "state": "waiting", "worktree": "/w/s", "command": "share", "minutes": 10,
                                "ranked": True, "need_mem": 2.0, "need_ran": None})
        heavy.save(self.files, {**job(m_pid, desk.clock - 30, 12), "born": heavy.born(m_pid),
                                "state": "waiting", "worktree": "/w/m", "command": "cpu", "minutes": None,
                                "ranked": True, "need_mem": 12.0, "need_ran": None})
        desk.running = {f"u{r_pid}": {"max": 2 * GB, "now": 2 * GB, "peak": 2 * GB}}
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status"], desk, self.files)
        text = out.getvalue()
        self.assertIn(f"the card to drain (shared by job {r_pid})", text)
        self.assertIn(f"the card behind alone job {a_pid} (draining job {r_pid})", text)
        self.assertIn("memory: 8 GB free of 12", text)
        self.assertNotIn("the card: in use", text)

    def test_replay_with_ranks_cuts_afternoon_pileup_with_zero_overshoots(self):
        # Synthetic afternoon pile-up: ranked-first long sharing jobs back-to-back, a waiting alone job,
        # short sharing jobs with history, and a multi-part gate.
        t0 = 1_000_000
        pre = [
            {"ended": t0 - 2000, "worktree": "/w/r", "command": "env STEPS_TREES=grown npm run test:three",
             "waited": 0, "ran": 1400, "asked_gb": 8, "peak_gb": 2.0, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.6, "exit": 0, "limit": False},
            {"ended": t0 - 100, "worktree": "/w/g",
             "command": "sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:1/12",
             "waited": 0, "ran": 90, "asked_gb": 4, "peak_gb": 1.2, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 1.1, "exit": 0, "limit": False},
        ]
        rows = [
            # Outer gate job starting at t0 + 10
            {"ended": t0 + 4200, "worktree": "/w/g", "command": "python3 scripts/gate.py --device",
             "waited": 0, "ran": 4190, "asked_gb": 1, "peak_gb": 0.1, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            # Ranked-first long sharing jobs back-to-back
            {"ended": t0 + 1400, "worktree": "/w/r", "command": "env STEPS_TREES=grown npm run test:three",
             "waited": 0, "ran": 1400, "asked_gb": 8, "peak_gb": 2.0, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.6, "exit": 0, "limit": False},
            {"ended": t0 + 2800, "worktree": "/w/r", "command": "env STEPS_TREES=grown npm run test:three",
             "waited": 0, "ran": 1400, "asked_gb": 8, "peak_gb": 2.0, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.6, "exit": 0, "limit": False},
            {"ended": t0 + 4200, "worktree": "/w/r", "command": "env STEPS_TREES=grown npm run test:three",
             "waited": 0, "ran": 1400, "asked_gb": 8, "peak_gb": 2.0, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.6, "exit": 0, "limit": False},
            # Normal alone job arrives at t0 + 60
            {"ended": t0 + 4600, "worktree": "/w/a", "command": "bench_alone",
             "waited": 4140, "ran": 400, "asked_gb": 8, "peak_gb": 3.0, "card": True, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": 3.0, "exit": 0, "limit": False},
            # Gate part arrives at t0 + 700 (after alone is overdue)
            {"ended": t0 + 4100, "worktree": "/w/g",
             "command": "sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12",
             "waited": 3310, "ran": 90, "asked_gb": 4, "peak_gb": 1.2, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 1.1, "exit": 0, "limit": False},
            # Unrelated short sharing job arrives at t0 + 720 (tests R1 passing behind overdue alone!)
            {"ended": t0 + 4100, "worktree": "/w/other",
             "command": "sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:3/12",
             "waited": 3290, "ran": 90, "asked_gb": 4, "peak_gb": 1.2, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 1.1, "exit": 0, "limit": False},
        ]
        ranks = [(t0, t0 + 5000, "/w/r", "first")]
        # Compare against #395 rules (no R1/R2/R3):
        class Prev395:
            GB = heavy.GB
            MINUTE = heavy.MINUTE
            PATIENCE = heavy.PATIENCE
            RESERVE = heavy.RESERVE
            SHARED = heavy.SHARED
            ALONE = heavy.ALONE
            SETTLE = heavy.SETTLE
            STEADY = heavy.STEADY
            CARD_MINUTES = heavy.CARD_MINUTES
            MOST_MINUTES = heavy.MOST_MINUTES
            add_history = staticmethod(heavy.add_history)
            estimate = staticmethod(heavy.estimate)
            room = staticmethod(heavy.room)
            unclaimed = staticmethod(heavy.unclaimed)
            serve_order = staticmethod(lambda w, r, h, now: heavy.in_order(w, r))
            refusal = staticmethod(lambda w, me, f, c, h, now: heavy.refusal(w, me, f, c, h, now, drain_at=None))

        before = replay(rows, module=Prev395, pre_rows=pre, ranks=ranks, inherit_parents=False)
        after = replay(rows, module=heavy, pre_rows=pre, ranks=ranks)
        self.assertLess(after["card_wait_s"], before["card_wait_s"] * 0.5, (before, after))
        self.assertLess(after["max_short_wait_s"], 60, after)
        self.assertEqual(after["r1_passes"], 2, after)
        self.assertEqual(after["r1_max_delay_s"], 0.0, after)
        self.assertEqual((after["ram_overshoots"], after["vram_overshoots"], after["alone_overlaps"]), (0, 0, 0))

    def test_cpu_jobs_do_not_take_memory_from_card_ready_jobs_until_cpu_patience(self):
        # Card is free (or shared with room left) and card job lacks only memory -> CPU job waits.
        card_j = {**job(1, 100, 8, share=True, vram=2), "need_mem": 8.0, "need_ran": None}
        cpu_after = {**job(2, 110, 6), "need_mem": 6.0, "need_ran": None}
        cpu_before = {**job(3, 90, 6), "need_mem": 6.0, "need_ran": None}
        # CPU behind card_j when free=6 (<8) and card is free or shared with room: blocked until CPU patience!
        for held in (None, heavy.SHARED):
            why = heavy.refusal([card_j, cpu_after], 2, 6, QUIET, held, 200)
            self.assertIn("kept for card job 1", why)
            # Once CPU has waited PATIENCE (110 + 600 = 710) and card_j is NOT overdue? (card_j arrived 100 -> overdue at 700!)
            # Test CPU ahead of card_j when CPU reaches patience at 90 + 600 = 690: CPU cannot starve!
            self.assertIn("kept for card job 1", heavy.refusal([cpu_before, card_j], 3, 6, QUIET, held, 689))
            self.assertIsNone(heavy.refusal([cpu_before, card_j], 3, 6, QUIET, held, 690))
            # Even when free=10 (enough for card_j alone, not both 6+8=14), CPU ahead of card_j steps aside
            # so card_j starts immediately!
            self.assertIn("kept for card job 1", heavy.refusal([cpu_before, card_j], 3, 10, QUIET, held, 200))
            self.assertIsNone(heavy.refusal([cpu_before, card_j], 1, 10, QUIET, held, 200))
            # When free=14 (enough for BOTH 6+8=14), CPU starts immediately too!
            self.assertIsNone(heavy.refusal([cpu_before, card_j], 3, 14, QUIET, held, 200))
        # When card is held ALONE (not ready for card_j), CPU job starts freely on that memory.
        self.assertIsNone(heavy.refusal([card_j, cpu_after], 2, 6, QUIET, heavy.ALONE, 200))
        self.assertIsNone(heavy.refusal([cpu_before, card_j], 3, 6, QUIET, heavy.ALONE, 200))
        # Mixed-version safety: CPU job does not defer to an old-script card job behind it (no `need_ran`),
        # and does not defer across an intervening old-script job (prevents 3-job mixed-version stalls).
        old_card = {**job(4, 100, 8, share=True, vram=2), "need_mem": 8.0}
        self.assertIsNone(heavy.refusal([cpu_before, old_card], 3, 10, QUIET, None, 200))
        old_cpu = {**job(5, 10, 6), "need_mem": 6.0}
        new_first_cpu = {**job(6, 190, 4), "need_mem": 4.0, "need_ran": None}
        new_share = {**job(7, 195, 6, share=True, vram=2), "need_mem": 6.0, "need_ran": None}
        self.assertIsNone(heavy.refusal([new_first_cpu, old_cpu, new_share], 6, 6, QUIET, None, 200))
        old_excl = {**job(8, 100, 4, card=True), "need_mem": 4.0}
        self.assertIsNone(heavy.refusal([new_first_cpu, old_excl, new_share], 6, 6, QUIET, None, 200))

    def test_status_replaces_combined_legacy_card_refusal(self):
        desk = FakeDesk(free=6)
        procs = [subprocess.Popen(["sleep", "60"]) for _ in range(2)]
        self.addCleanup(lambda: [(p.kill(), p.wait()) for p in procs])
        r_pid, w_pid = procs[0].pid, procs[1].pid
        heavy.save(self.files, {**job(r_pid, desk.clock - 300, 2, card=True), "born": heavy.born(r_pid),
                                "state": "running", "started": desk.clock - 200, "worktree": "/w/r",
                                "command": "alone", "minutes": 10, "ranked": True})
        heavy.save(self.files, {**job(w_pid, desk.clock - 60, 8, card=True), "born": heavy.born(w_pid),
                                "state": "waiting", "worktree": "/w/w", "command": "waiter", "minutes": 10,
                                "ranked": True, "why": "memory: 4 GB free of 8, the card: in use"})
        desk.running = {f"u{r_pid}": {"max": 2 * GB, "now": 2 * GB, "peak": 2 * GB}}
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status"], desk, self.files)
        text = out.getvalue()
        self.assertIn(f"held alone by job {r_pid}", text)
        self.assertNotIn("the card: in use", text)

    def test_under50_card_wait_counts_low_use_and_unknown_without_guessing(self):
        # Device-wide readings are NOT summed:
        # [100, 200): holder 1 (20%) -> under50 (100s)
        # [200, 300): holder 1 (20%) + holder 2 (30%) -> both < 50% -> under50 (100s), NOT 20+30=50!
        # [300, 400): holder 1 (20%) + holder 3 (60%) -> conflicting -> unknown (100s)
        # [400, 500): holder 1 (20%) + holder 4 (None) -> missing -> unknown (100s)
        # Waiter 5 waits [100, 500) with definite card wait (wait_mem=0, wait_card=400).
        lines = [
            {"ended": 500, "ran": 400, "waited": 0, "card": True, "card_use": 20, "worktree": "/w/a", "command": "a"},
            {"ended": 300, "ran": 100, "waited": 0, "card": True, "card_use": 30, "worktree": "/w/b", "command": "b"},
            {"ended": 400, "ran": 100, "waited": 0, "card": True, "card_use": 60, "worktree": "/w/c", "command": "c"},
            {"ended": 500, "ran": 100, "waited": 0, "card": True, "card_use": None, "worktree": "/w/d", "command": "d"},
            {"ended": 560, "ran": 60, "waited": 400, "wait_mem": 0, "wait_card": 400, "wait_order": 0,
             "card": True, "card_use": 80, "worktree": "/w/e", "command": "e"},
        ]
        self.assertEqual(heavy.under50_card_wait(lines), (200.0, 200.0))
        # A memory-only wait (wait_card=0, wait_order=0) is excluded!
        mem_only = [
            {"ended": 200, "ran": 100, "waited": 0, "card": True, "card_use": 20, "worktree": "/w/a", "command": "a"},
            {"ended": 250, "ran": 50, "waited": 100, "wait_mem": 100, "wait_card": 0, "wait_order": 0,
             "card": True, "card_use": 20, "worktree": "/w/b", "command": "b"},
        ]
        self.assertEqual(heavy.under50_card_wait(mem_only), (0.0, 0.0))
        # Replay excludes memory-only waits and counts external holds as unknown!
        rep_mem = [
            {"ended": 200, "ran": 100, "waited": 0, "asked_gb": 16, "peak_gb": 16.0, "card": True, "share": True,
             "asked_gpu_gb": 2, "peak_gpu_gb": 1.0, "card_use": 20, "worktree": "/w/a", "command": "a", "exit": 0, "limit": False},
            {"ended": 250, "ran": 50, "waited": 100, "asked_gb": 12, "peak_gb": 12.0, "card": True, "share": True,
             "asked_gpu_gb": 2, "peak_gpu_gb": 1.0, "card_use": 20, "worktree": "/w/b", "command": "b", "exit": 0, "limit": False},
        ]
        res_mem = replay(rep_mem, module=heavy, avail_gb=26.0)
        self.assertEqual((res_mem["card_under50_s"], res_mem["card_under50_unknown_s"]), (0.0, 0.0))
        rep_hold = [
            {"ended": 250, "ran": 50, "waited": 100, "asked_gb": 4, "peak_gb": 2.0, "card": True, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": 1.0, "card_use": 50, "worktree": "/w/a", "command": "a", "exit": 0, "limit": False},
        ]
        res_hold = replay(rep_hold, module=heavy, holds=[(100, 220)])
        self.assertEqual((res_hold["card_under50_s"], res_hold["card_under50_unknown_s"]), (0.0, 120.0))
        # Verify `status --today` prints the metric line!
        desk = FakeDesk()
        base = desk.clock - 1000
        today_lines = [{**row, "ended": base + row["ended"]} for row in lines]
        self.files.log.write_text("\n".join(json.dumps(e) for e in today_lines) + "\n")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status", "--today"], desk, self.files)
        self.assertIn("Card waited under 50 % use: 3 min (unknown 3 min)", out.getvalue())

    def test_under50_order_only_wait_counts_as_unknown(self):
        # Order-only waits (wait_card=0, wait_order>0) can be memory reservations behind an
        # overdue CPU job, so status --today classifies them as unknown rather than definite low-use card wait.
        lines = [
            {"ended": 300, "ran": 200, "waited": 0, "card": True, "card_use": 20, "worktree": "/w/h", "command": "h"},
            {"ended": 250, "ran": 50, "waited": 100, "wait_mem": 0, "wait_card": 0, "wait_order": 100,
             "card": True, "card_use": 80, "worktree": "/w/s", "command": "s"},
        ]
        self.assertEqual(heavy.under50_card_wait(lines), (0.0, 100.0))

    def test_mixed_version_old_cpu_job_does_not_stall_with_deferred_sharing_or_r8(self):
        # S1 repro: 6 GB free, older installed-version CPU job (no need_ran), overdue new alone job,
        # and new first-ranked sharing job each needing 6 GB. Each process runs its own version's admission.
        old_cpu = {**job(1, 0, 6), "ranked": True, "born": 1, "worktree": "/w/a", "need_mem": 6.0}  # #395 ticket: no need_ran
        overdue_alone = {**job(2, 10, 6, card=True), "ranked": True, "born": 1, "worktree": "/w/b", "need_mem": 6.0, "need_ran": None}
        first_share = {**job(3, 20, 6, share=True, vram=2), "ranked": True, "born": 1, "worktree": "/w/f", "need_mem": 6.0, "need_ran": None}
        ranks = {"/w/f": ("first", 2000)}
        now = 700

        def old_395_refusal(line_old, me, free, card, held, at=now):
            for place, j in enumerate(line_old):
                mem = heavy.need_mem(j)
                short = free < mem
                why = []
                if short:
                    why.append("memory")
                if j["card"] and (held == heavy.ALONE or (held and not j.get("share"))):
                    why.append("card")
                if j["pid"] == me:
                    return ", ".join(why) or None
                overdue = place == 0 and at - j["since"] >= heavy.PATIENCE * heavy.MINUTE
                if why and not overdue:
                    continue
                if not why or (overdue and short):
                    free -= mem
                if j["card"]:
                    held = heavy.SHARED if j.get("share") and held != heavy.ALONE else heavy.ALONE
            return "missing"

        waiting = [old_cpu, overdue_alone, first_share]
        for held in (None, heavy.SHARED):
            new_order = heavy.serve_order(waiting, ranks, held, now, free=6, card=QUIET)
            old_order = heavy.in_order(waiting, ranks, use_origin=False)
            # Both versions agree first_share stays ahead of old_cpu -> first_share starts (no deadlock).
            self.assertEqual([j["pid"] for j in new_order], [3, 1, 2])
            self.assertEqual([j["pid"] for j in old_order], [3, 1, 2])
            self.assertIsNone(heavy.refusal(new_order, 3, 6, QUIET, held, now))
            self.assertIsNotNone(old_395_refusal(old_order, 1, 6, QUIET, held))

        # S1 inherited-origin repro: 6 GB free, shared holder, old CPU (6 GB), new first exclusive
        # queued at 900 with origin 200 (overdue by origin, not by since), new first share at 995.
        # At t=1000, #395 admits only share (blocking old_cpu); new script must also admit share.
        inh_excl = {**job(20, 900, 6, card=True), "ranked": True, "born": 1, "worktree": "/w/f",
                    "origin": 200, "need_mem": 6.0, "need_ran": None}
        inh_share = {**job(21, 995, 6, share=True, vram=2), "ranked": True, "born": 1, "worktree": "/w/f",
                     "need_mem": 6.0, "need_ran": None}
        inh_waiting = [old_cpu, inh_excl, inh_share]
        old_inh = heavy.in_order(inh_waiting, ranks, use_origin=False)
        new_inh = heavy.serve_order(inh_waiting, ranks, heavy.SHARED, 1000, free=6, card=QUIET)
        self.assertEqual([j["pid"] for j in old_inh], [20, 21, 1])
        self.assertEqual([j["pid"] for j in new_inh], [20, 21, 1])
        self.assertIsNotNone(old_395_refusal(old_inh, 1, 6, QUIET, heavy.SHARED, at=1000))
        self.assertIsNone(old_395_refusal(old_inh, 21, 6, QUIET, heavy.SHARED, at=1000))
        self.assertIsNone(heavy.refusal(new_inh, 21, 6, QUIET, heavy.SHARED, 1000))

        # R8 mixed-version 3-job case: [new_cpu 4GB, new_card 8GB, old_cpu 4GB] with 6 GB free.
        # new_cpu must not refuse itself while old_cpu sits behind it (old_cpu would assume new_cpu runs).
        new_cpu = {**job(10, 100, 4), "need_mem": 4.0, "need_ran": None}
        new_card = {**job(11, 110, 8, share=True, vram=2), "need_mem": 8.0, "need_ran": None}
        old_tail = {**job(12, 120, 4), "need_mem": 4.0}
        self.assertIsNone(heavy.refusal([new_cpu, new_card, old_tail], 10, 6, QUIET, None, 200))

        # S10 repro: an unstartable installed-version `last` 12 GB CPU ticket on 6 GB free must NOT
        # disable R2 or R8 for new jobs ahead of it.
        old_last_big = {**job(30, 50, 12), "ranked": True, "born": 1, "worktree": "/w/l", "need_mem": 12.0}
        ranks_s10 = {"/w/f": ("first", 2000), "/w/l": ("last", 2000)}
        # S10 case 1 (R2): new first share without history must NOT start ahead of overdue new alone.
        s10_share = {**job(31, 600, 2, share=True, vram=2), "ranked": True, "born": 1, "worktree": "/w/f",
                     "need_mem": 2.0, "need_ran": None}
        s10_alone = {**job(32, 0, 6, card=True), "ranked": True, "born": 1, "worktree": "/w/b",
                     "need_mem": 6.0, "need_ran": None}
        s10_r2_jobs = [s10_share, s10_alone, old_last_big]
        s10_r2_order = heavy.serve_order(s10_r2_jobs, ranks_s10, heavy.SHARED, now, free=6, card=QUIET)
        self.assertEqual([j["pid"] for j in s10_r2_order], [32, 31, 30])
        self.assertIn("behind alone job 32", heavy.refusal(s10_r2_order, 31, 6, QUIET, heavy.SHARED, now))
        self.assertIn("memory", old_395_refusal(heavy.in_order(s10_r2_jobs, ranks_s10, use_origin=False),
                                                30, 6, QUIET, heavy.SHARED))
        # S10 case 2 (R8): with the card free, new 4 GB CPU must keep memory for new 8 GB card job.
        s10_cpu = {**job(33, 100, 4), "ranked": True, "born": 1, "worktree": "/w/a", "need_mem": 4.0, "need_ran": None}
        s10_card = {**job(34, 110, 8, share=True, vram=2), "ranked": True, "born": 1, "worktree": "/w/b",
                    "need_mem": 8.0, "need_ran": None}
        s10_r8_jobs = [s10_cpu, s10_card, old_last_big]
        s10_r8_order = heavy.serve_order(s10_r8_jobs, ranks_s10, None, 200, free=6, card=QUIET)
        self.assertIn("kept for card job 34", heavy.refusal(s10_r8_order, 33, 6, QUIET, None, 200))
        self.assertIn("memory", old_395_refusal(heavy.in_order(s10_r8_jobs, ranks_s10, use_origin=False),
                                                30, 6, QUIET, None, at=200))

    def test_overdue_alone_behind_blocked_cpu_keeps_card_when_free(self):
        # S9 repro: 6 GB free, card just became free; first 2 GB share (no history), first 10 GB CPU,
        # and overdue normal 8 GB alone. Deferring share puts alone behind blocked CPU, yet alone
        # must still keep the free card so share does not grab it before memory frees up 5 s later.
        first_share = {**job(1, 640, 2, share=True, vram=2), "ranked": True, "born": 1, "worktree": "/w/f", "need_mem": 2.0, "need_ran": None}
        first_cpu = {**job(2, 650, 10), "ranked": True, "born": 1, "worktree": "/w/f", "need_mem": 10.0, "need_ran": None}
        overdue_alone = {**job(3, 0, 8, card=True), "ranked": True, "born": 1, "worktree": "/w/a", "need_mem": 8.0, "need_ran": None}
        ranks = {"/w/f": ("first", 2000)}
        now = 700
        order = heavy.serve_order([first_share, first_cpu, overdue_alone], ranks, None, now)
        self.assertEqual([j["pid"] for j in order], [2, 3, 1])
        # At 6 GB free, first_cpu waits for memory, overdue_alone waits for memory, and first_share
        # is refused behind overdue_alone instead of taking the newly free card.
        self.assertIn("memory", heavy.refusal(order, 2, 6, QUIET, None, now))
        self.assertIn("memory", heavy.refusal(order, 3, 6, QUIET, None, now))
        why_share = heavy.refusal(order, 1, 6, QUIET, None, now)
        self.assertIsNotNone(why_share)
        self.assertIn("the card behind job 3", why_share)
        # 5 seconds later, 2 GB frees up (8 GB free): overdue_alone starts immediately!
        self.assertIsNone(heavy.refusal(order, 3, 8, QUIET, None, now + 5))

    def test_replay_does_not_inherit_gate_origin_for_cpu_nextest(self):
        # Contracts S7: a CPU-only nextest run in the same worktree during gate.py --device
        # is not a device gate part and must not inherit the gate's origin.
        t0 = 1_000_000
        rows = [
            {"ended": t0 + 1000, "worktree": "/w/g", "command": "python3 scripts/gate.py --device",
             "waited": 0, "ran": 1000, "asked_gb": 1, "peak_gb": 0.1, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            # Blocker occupying 22 GB RAM for 600s from t0+100
            {"ended": t0 + 700, "worktree": "/w/b", "command": "big_cpu",
             "waited": 0, "ran": 600, "asked_gb": 22, "peak_gb": 22.0, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            # Earlier normal CPU job arriving at t0+200 (needs 12 GB, waits for big_cpu)
            {"ended": t0 + 900, "worktree": "/w/o", "command": "other_cpu",
             "waited": 500, "ran": 200, "asked_gb": 12, "peak_gb": 12.0, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            # Unrelated CPU-only cargo-nextest in /w/g arriving LATER at t0+300 (needs 12 GB)
            {"ended": t0 + 950, "worktree": "/w/g", "command": "cargo-nextest nextest run -p telperion-core",
             "waited": 500, "ran": 150, "asked_gb": 12, "peak_gb": 12.0, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
        ]
        # With 24 GB usable (avail=26 - RESERVE=2), big_cpu (22 GB) runs t0+100..t0+700.
        # At t0+700, other_cpu (arr t0+200) must go BEFORE telperion-core (arr t0+300):
        # other_cpu waits 500s (t0+200..t0+700), telperion-core waits 600s (t0+300..t0+900) -> total 1100s.
        # (If telperion-core wrongly inherited origin=t0, it would jump ahead of other_cpu -> 1050s.)
        res = replay(rows, module=heavy, avail_gb=26.0)
        self.assertEqual(res["total_wait_s"], 1100.0)

    def test_live_sampler_1826_episode_drains_and_fills_card(self):
        # Live sampler case (2026-12-26 18:26:40-18:33, /tmp/chat/q/idle.jsonl):
        # Overdue alone job 19922 (arrived 18:11:44) stood in front while first-ranked 033c7d79
        # gate parts kept taking the shared card one by one (~9% busy) and 8 sharing jobs waited
        # behind 19922. Both halves must be gone: short sharing jobs fill the card before drain,
        # and once 19922 is overdue nothing new starts ahead of it whatever its rank.
        t0 = 1_000_000  # corresponds to 18:11:44
        # History for the long shared holder (360s) and two short sharing jobs (60s)
        pre = [
            {"ended": t0 - 1000, "worktree": "/w/long", "command": "long_share",
             "waited": 0, "ran": 360, "asked_gb": 6, "peak_gb": 3.0, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 1.0, "card_use": 20, "exit": 0, "limit": False},
            {"ended": t0 - 500, "worktree": "/w/s1", "command": "short_share_hist",
             "waited": 0, "ran": 60, "asked_gb": 4, "peak_gb": 1.5, "card": True, "share": True,
             "asked_gpu_gb": 2, "peak_gpu_gb": 1.0, "card_use": 15, "exit": 0, "limit": False},
        ]
        # Card held alone until t0 + 540 (18:20:44), while long_share arrived at t0-100 and 19922 arrived at t0.
        holds = [(t0 - 200, t0 + 540)]
        rows = [
            # Long shared holder arrived BEFORE 19922 (like 17:45:24 < 18:11:44), runs t0+540..t0+900
            {"ended": t0 + 900, "worktree": "/w/long", "command": "long_share",
             "waited": 640, "ran": 360, "asked_gb": 6, "peak_gb": 3.0, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 1.0, "card_use": 20, "exit": 0, "limit": False},
            # Overdue alone job 19922 arrives at t0 (overdue at t0+600)
            {"ended": t0 + 1800, "worktree": "/w/ee1b225d", "command": "/tmp/lit-split/part-alone",
             "waited": 1650, "ran": 150, "asked_gb": 7, "peak_gb": 4.0, "card": True, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": 3.0, "card_use": 40, "exit": 0, "limit": False},
            # First-ranked 033c7d79 gate parts arriving overlapping back-to-back from t0+545..t0+1250
            *[
                {"ended": t0 + 545 + i * 70 + 80, "worktree": "/w/033c7d79",
                 "command": f"sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:{i+1}/12",
                 "waited": 0, "ran": 80, "asked_gb": 4, "peak_gb": 1.5, "card": True, "share": True,
                 "asked_gpu_gb": 3, "peak_gpu_gb": 1.0, "card_use": 9, "exit": 0, "limit": False}
                for i in range(8)
            ],
            # 2 short sharing jobs WITH history arriving at t0+620 (while long_share runs to t0+900 -> Half 1!)
            *[
                {"ended": t0 + 1700, "worktree": "/w/s1", "command": "short_share_hist",
                 "waited": 1020, "ran": 60, "asked_gb": 4, "peak_gb": 1.5, "card": True, "share": True,
                 "asked_gpu_gb": 2, "peak_gpu_gb": 1.0, "card_use": 15, "exit": 0, "limit": False}
                for _ in range(2)
            ],
            # 6 sharing jobs without history arriving at t0+650..t0+900 (blocked behind 19922 under #395!)
            *[
                {"ended": t0 + 1800, "worktree": f"/w/sh{i}", "command": f"share_job_{i}",
                 "waited": 1050 - i * 40, "ran": 60, "asked_gb": 4, "peak_gb": 1.5, "card": True, "share": True,
                 "asked_gpu_gb": 2, "peak_gpu_gb": 0.5, "card_use": 10, "exit": 0, "limit": False}
                for i in range(6)
            ],
        ]
        ranks = [(t0 - 200, t0 + 3000, "/w/033c7d79", "first")]

        class Prev395:
            GB, MINUTE, PATIENCE, RESERVE = heavy.GB, heavy.MINUTE, heavy.PATIENCE, heavy.RESERVE
            SHARED, ALONE, SETTLE, STEADY = heavy.SHARED, heavy.ALONE, heavy.SETTLE, heavy.STEADY
            CARD_MINUTES, MOST_MINUTES = heavy.CARD_MINUTES, heavy.MOST_MINUTES
            add_history = staticmethod(heavy.add_history)
            estimate = staticmethod(heavy.estimate)
            room = staticmethod(heavy.room)
            unclaimed = staticmethod(heavy.unclaimed)
            serve_order = staticmethod(lambda w, r, h, now: heavy.in_order(w, r))
            refusal = staticmethod(lambda w, me, f, c, h, now: heavy.refusal(w, me, f, c, h, now, drain_at=None))

        before = replay(rows, module=Prev395, pre_rows=pre, ranks=ranks, holds=holds)
        after = replay(rows, module=heavy, pre_rows=pre, ranks=ranks, holds=holds)
        # Under #395, 19922 waits past the whole first-ranked chain (> 1100s) and blocks the 8 sharing jobs.
        self.assertGreater(before["max_alone_wait_s"], 1100, before)
        # Under the new rules: short sharing jobs fill the card before drain (r1_passes >= 2),
        # 19922 starts right when long_share ends (~900s wait), and card wait + under-50% wait drop sharply.
        self.assertGreaterEqual(after["r1_passes"], 2, after)
        self.assertLessEqual(after["max_alone_wait_s"], 910, after)
        self.assertLess(after["card_wait_s"], before["card_wait_s"] * 0.70, (before, after))
        self.assertLessEqual(after["card_under50_s"], before["card_under50_s"] - 180, (before, after))
        self.assertEqual((after["ram_overshoots"], after["vram_overshoots"], after["alone_overlaps"]), (0, 0, 0))

    def test_per_slice_history_and_faster_gpu_settle_cut_gate_burst_wait_without_overshoot(self):
        # 6 gate slices arriving together: slice 5 peaked at 2.1 GB, the others at 0.9 GB.
        # Under pooled history + 60 s GPU settle, each needs 2.1*1.25+1 = 3.625 GB and never settles
        # during a 50 s run, so only 2 fit on 8.24 GB free. With R1+R2, light slices use their own
        # history and running jobs release unused VRAM at 15 s (10 s steady), admitting more at once.
        t0 = 1_000_000
        cmd = lambda n: f"sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:{n}/12"
        pre = [
            {"ended": t0 - 200, "worktree": "/w/base", "command": cmd(n),
             "waited": 0, "ran": 50, "asked_gb": 4, "peak_gb": 0.6, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 2.1 if n == 5 else 0.9, "card_use": 20, "exit": 0, "limit": False}
            for n in range(1, 7)
        ]
        rows = [
            {"ended": t0 + 50, "worktree": "/w/run", "command": cmd(n),
             "waited": 0, "ran": 50, "asked_gb": 4, "peak_gb": 0.6, "card": True, "share": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 2.1 if n == 5 else 0.9, "card_use": 20, "exit": 0, "limit": False}
            for n in range(1, 7)
        ]

        class OldGpuSettle:
            GB, MINUTE, PATIENCE, RESERVE = heavy.GB, heavy.MINUTE, heavy.PATIENCE, heavy.RESERVE
            RANK_PATIENCE = heavy.RANK_PATIENCE
            SHARED, ALONE, SETTLE, STEADY = heavy.SHARED, heavy.ALONE, heavy.SETTLE, heavy.STEADY
            CARD_MINUTES, MOST_MINUTES = heavy.CARD_MINUTES, heavy.MOST_MINUTES
            turn_of = staticmethod(heavy.turn_of)
            room = staticmethod(heavy.room)
            serve_order = staticmethod(heavy.serve_order)
            refusal = staticmethod(heavy.refusal)
            drain_end = staticmethod(heavy.drain_end)
            estimate_ran = staticmethod(heavy.estimate_ran)

            @staticmethod
            def add_history(history, lines):
                for line in lines:
                    key = heavy.SLICE_RE.sub(r"slice:*/\1", heavy.work_key(line["command"], line.get("worktree")))
                    history.setdefault(key, heavy.deque(maxlen=heavy.HISTORY)).append(line)

            @staticmethod
            def estimate(history, job_w):
                key = heavy.SLICE_RE.sub(r"slice:*/\1", heavy.work_key(job_w["command"], job_w.get("worktree")))
                runs = history.get(key, ())
                rp = [r["peak_gb"] for r in runs if r.get("peak_gb") is not None]
                gp = [r["peak_gpu_gb"] for r in runs if r.get("peak_gpu_gb") is not None]
                mem = min(job_w["mem"], max(heavy.MIN_RAM, max(rp) * heavy.MARGIN)) if rp else float(job_w["mem"])
                vram = min(job_w["vram"], max(heavy.MIN_VRAM, max(gp) * heavy.MARGIN)) if gp else float(job_w["vram"])
                return round(mem, 3), round(vram, 3)

            @staticmethod
            def unclaimed(card, running, now=None):
                if not card:
                    return card
                promised = 0.0
                for j in running:
                    if not j.get("share"):
                        continue
                    now_mib = card["scopes"].get(j["unit"], 0)
                    est = heavy.need_vram(j)
                    peak = max(j.get("gpu_peak_gb") or 0.0, now_mib / 1024)
                    if peak > est:
                        counted = peak
                    elif (now is not None and j.get("started") is not None and j.get("gpu_peak_at") is not None
                          and peak > 0 and now - j["started"] >= heavy.SETTLE
                          and now - j["gpu_peak_at"] >= heavy.STEADY
                          and peak <= (j.get("gpu_peak_gb") or 0.0) + 0.064):
                        counted = min(est, max(heavy.MIN_VRAM, peak * heavy.RUN_MARGIN))
                    else:
                        counted = est
                    promised += max(0.0, counted * 1024 - now_mib)
                return {**card, "free": card["free"] - promised}

        before = replay(rows, module=OldGpuSettle, pre_rows=pre, avail_gb=26.0, foreign_mib=1800, profile="const")
        after = replay(rows, module=heavy, pre_rows=pre, avail_gb=26.0, foreign_mib=1800, profile="const")
        self.assertLess(after["card_wait_s"], before["card_wait_s"] * 0.25, (before, after))
        self.assertEqual((after["ram_overshoots"], after["vram_overshoots"], after["alone_overlaps"]), (0, 0, 0))


def _replay_cli(argv):
    import argparse
    parser = argparse.ArgumentParser(description="Replay a telperion-heavy log.jsonl before and after.")
    parser.add_argument("--replay", required=True, help="path to log.jsonl")
    parser.add_argument("--hours", type=float, default=24.0, help="trailing hours to replay (0 = all)")
    parser.add_argument("--start", help="start unix timestamp or ISO local time (overrides --hours)")
    parser.add_argument("--until", help="end unix timestamp or ISO local time (default: last row)")
    parser.add_argument("--avail", type=float, default=26.0, help="desk available RAM GB before reserve")
    parser.add_argument("--foreign", type=int, default=1800, help="desktop VRAM MiB")
    parser.add_argument("--ranks", help="JSON file of timed ranks [{worktree, rank, start, end}]")
    parser.add_argument("--holds", help="JSON file of external card holds [{start, end}]")
    parser.add_argument("--before", help="path to older telperion_heavy.py for before comparison")
    parser.add_argument("--profile", choices=("const", "ramp", "late60"), default="const")
    args = parser.parse_args(argv)
    rows = [json.loads(line) for line in Path(args.replay).read_text().splitlines() if line.strip()]
    until = _parse_time(int(args.until) if args.until and args.until.isdigit() else args.until) if args.until else rows[-1]["ended"]
    if args.start:
        start = _parse_time(int(args.start) if args.start.isdigit() else args.start)
        pre = [row for row in rows if row["ended"] < start]
        window = [row for row in rows if start <= row["ended"] <= until]
    elif args.hours > 0:
        start = until - args.hours * 3600
        pre = [row for row in rows if row["ended"] < start]
        window = [row for row in rows if start <= row["ended"] <= until]
    else:
        pre, window = [], [row for row in rows if row["ended"] <= until]
    ranks = json.loads(Path(args.ranks).read_text()) if args.ranks else ()
    holds = json.loads(Path(args.holds).read_text()) if args.holds else ()
    real_wait = sum(row["waited"] for row in window) / 60
    real_card = sum(row["waited"] for row in window if row.get("card")) / 60
    real_short = max((row["waited"] for row in window if row["ran"] < 180), default=0) / 60
    real_u50, real_unk = heavy.under50_card_wait(window)
    print(f"Window: {len(window)} jobs (real logged wait: {real_wait:.1f} min, "
          f"card {real_card:.1f} min, max <3m {real_short:.1f} min, "
          f"under50 {real_u50/60:.1f}m [unk {real_unk/60:.1f}m])")

    def fmt(label, res):
        print(f"{label:7} total={res['total_wait_s']/60:.1f} min ({res['total_wait_s']/3600:.2f} h) "
              f"[card={res['card_wait_s']/60:.1f} min, noncard={res['noncard_wait_s']/60:.1f} min | "
              f"mem={res['wait_mem_s']/60:.1f}m, card={res['wait_card_s']/60:.1f}m, "
              f"order={res['wait_order_s']/60:.1f}m] "
              f"under50={res['card_under50_s']/60:.1f}m (unk={res['card_under50_unknown_s']/60:.1f}m) "
              f"max<3m={res['max_short_wait_s']/60:.1f}m (share={res['max_short_share_wait_s']/60:.1f}m) "
              f"maxAlone={res['max_alone_wait_s']/60:.1f}m "
              f"r1=({res['r1_passes']} passes, max_delay={res['r1_max_delay_s']:.0f}s) "
              f"peaks=({res['max_peak_ram_gb']}/{res['ram_limit_gb']} GB, "
              f"{res['max_peak_vram_gb']}/{res['vram_free_gb']} GB) "
              f"over=({res['ram_overshoots']},{res['vram_overshoots']},{res['alone_overlaps']})")

    if args.before:
        old_spec = importlib.util.spec_from_file_location("telperion_heavy_old", args.before)
        old_mod = importlib.util.module_from_spec(old_spec)
        old_spec.loader.exec_module(old_mod)
        before = replay(window, module=old_mod, pre_rows=pre, avail_gb=args.avail, foreign_mib=args.foreign,
                        profile=args.profile, ranks=ranks, holds=holds)
        fmt("Before:", before)
    after = replay(window, module=heavy, pre_rows=pre, avail_gb=args.avail, foreign_mib=args.foreign,
                   profile=args.profile, ranks=ranks, holds=holds)
    fmt("After:", after)
    return 0


if __name__ == "__main__":
    if "--replay" in sys.argv:
        sys.exit(_replay_cli(sys.argv[1:]))
    sys.exit(unittest.main())
