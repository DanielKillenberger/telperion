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
                st = row["ended"] - max(0, row["ran"]) - max(0, row.get("paused") or 0)
                parent_gates.append((st - row["waited"], st, row["ended"], row["worktree"]))

    items = []
    for idx, row in enumerate(rows):
        end = row["ended"]
        ran = max(0, row["ran"])
        arr = end - ran - row.get("paused", 0) - row["waited"]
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
    def test_work_key_groups_same_work_across_worktrees_slices_hashes_and_args(self):
        a = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/aaaa-1111/.config/nextest.toml")
        a2 = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
              "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        b = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:9/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        self.assertEqual(heavy.work_key(a), heavy.work_key(b))
        self.assertEqual(heavy.work_key(a, keep_slice=True), heavy.work_key(a2, keep_slice=True))
        self.assertNotEqual(heavy.work_key(a, keep_slice=True), heavy.work_key(b, keep_slice=True))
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

    def test_gate_part_uses_own_slice_vram_history_and_keeps_ram_pooled(self):
        history = {}
        cmd = lambda n: f"sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:{n}/12"
        heavy.add_history(history, [
            {"command": cmd(4), "worktree": "/w/one", "peak_gb": 0.6, "peak_gpu_gb": 0.96, "ran": 40, "exit": 0},
            {"command": cmd(5), "worktree": "/w/two", "peak_gb": 2.4, "peak_gpu_gb": 2.0, "ran": 120, "exit": 0},
        ])
        part = lambda n: {**job(n, 0, 4, share=True, vram=3), "command": cmd(n), "worktree": "/w/three"}
        # Part 4 uses its own VRAM peak (0.96*1.25=1.2) while desk RAM stays pooled (2.4*1.25=3.0).
        self.assertEqual(heavy.estimate(history, part(4)), (3.0, 1.2))
        # Part 5 keeps its own larger VRAM peak.
        self.assertEqual(heavy.estimate(history, part(5)), (3.0, 2.5))
        # Part 7 has no history of its own and keeps today's pooled slice estimate (from parts 4 and 5).
        self.assertEqual(heavy.estimate(history, part(7)), (3.0, 2.5))
        # A brand-new slice family with no pooled history falls back to asked caps.
        other = {**job(1, 0, 4, share=True, vram=3), "command": "cargo test --partition slice:1/6", "worktree": "/w/three"}
        self.assertEqual(heavy.estimate(history, other), (4.0, 3.0))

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

    def test_replay_accounts_for_paused_seconds_when_reconstructing_arrival(self):
        # Job 1 ended at 120 with ran=100, paused=20, waited=0 -> arrived at 0 (not 20).
        # Job 2 arrived at 10 (ended at 130, ran=10, waited=110) needing the same card alone ->
        # must wait 90 s behind Job 1 (0..100), not 0 s!
        rows = [
            {"ended": 120, "worktree": "/w/a", "command": "a", "waited": 0, "ran": 100, "paused": 20,
             "asked_gb": 2, "peak_gb": 1.0, "card": True, "share": False, "asked_gpu_gb": 0,
             "peak_gpu_gb": None, "exit": 0, "limit": False},
            {"ended": 130, "worktree": "/w/b", "command": "b", "waited": 110, "ran": 10, "paused": 0,
             "asked_gb": 2, "peak_gb": 1.0, "card": True, "share": False, "asked_gpu_gb": 0,
             "peak_gpu_gb": None, "exit": 0, "limit": False},
        ]
        res = replay(rows, module=heavy, avail_gb=26.0)
        self.assertEqual(res["total_wait_s"], 90)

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


class QuietDesk(FakeDesk):
    """FakeDesk with freeze/thaw, guard and card_apps/card_busy tracking."""

    def __init__(self):
        super().__init__(free=20, card=QUIET)
        self.frozen = set()
        self.freeze_calls = []
        self.thaw_calls = []
        self.fail_freeze = set()
        self.fail_thaw = set()
        self.guards_started = []
        self.guards_stopped = []
        self.apps = {"total": 10240, "foreign": 1000, "pids": {}}
        self.busy = {}

    def freeze(self, unit):
        self.freeze_calls.append(unit)
        if unit in self.fail_freeze:
            return False
        self.frozen.add(unit)
        return True

    def thaw(self, unit):
        self.thaw_calls.append(unit)
        if unit in self.fail_thaw:
            return False
        self.frozen.discard(unit)
        return True

    def freezer_state(self, unit):
        return "frozen" if unit in self.frozen else "running"

    def card_apps(self):
        return self.apps

    def card_busy(self):
        return self.busy

    def start_guard(self, files, pid, my_born, token, deadline):
        unit = f"fake-guard-{pid}-{len(self.guards_started)}.service"
        self.guards_started.append((unit, pid, token, deadline))
        return unit

    def stop_guard(self, unit):
        if unit:
            self.guards_stopped.append(unit)


class QuietUnits(OwnState):
    """Unit tests for R2, R4, R5 quiet-window rules using a fake Desk."""

    def setUp(self):
        super().setUp()
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        self.desk = QuietDesk()
        self.children = []
        self.addCleanup(lambda: [(c.kill(), c.wait()) for c in self.children])
        for name, val in (("QUIET_DRAIN", 0.0), ("QUIET_POLL", 0.05), ("QUIET_GAP", 0.0)):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
            setattr(heavy, name, val)

    def running_ticket(self, card=True, share=True, pause_budget=300, minutes=10):
        proc = subprocess.Popen(["sleep", "60"])
        self.children.append(proc)
        unit = f"telperion-heavy-{proc.pid}.scope"
        t = {
            **job(proc.pid, self.desk.clock - 5, 4, card=card, share=share, vram=2 if share else 0),
            "born": heavy.born(proc.pid), "state": "running", "started": self.desk.clock - 5,
            "unit": unit, "worktree": "/w/a", "command": "x",
            "minutes": minutes if card else None, "ranked": True,
        }
        if pause_budget is not None:
            t["pause_budget"] = pause_budget
        heavy.save(self.files, t)
        self.desk.running[unit] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}
        return t

    def run_quiet(self, owner_unit, seconds, *, close_after=0.05, on_ready=None):
        import threading
        r_fd, w_fd = os.pipe()
        out = io.StringIO()
        err = io.StringIO()
        ready_ev = threading.Event()
        stop_ev = threading.Event()
        orig_write = out.write

        def hooked_write(s):
            res = orig_write(s)
            if "quiet\n" in s:
                ready_ev.set()
            return res
        out.write = hooked_write

        def driver():
            try:
                if close_after is not None:
                    while not ready_ev.wait(timeout=0.05):
                        if stop_ev.is_set():
                            return
                    if on_ready:
                        on_ready()
                    if close_after > 0:
                        stop_ev.wait(timeout=close_after)
            finally:
                with contextlib.suppress(OSError):
                    os.close(w_fd)

        t = threading.Thread(target=driver, daemon=True)
        t.start()
        try:
            with mock.patch.object(heavy, "own_scope", return_value=owner_unit), \
                    mock.patch.object(heavy, "ancestor_scopes", return_value={owner_unit}), \
                    contextlib.redirect_stderr(err):
                code = heavy.quiet(self.desk, self.files, seconds, stdin_fd=r_fd, out=out)
        finally:
            stop_ev.set()
            t.join(timeout=2.0)
            with contextlib.suppress(OSError):
                os.close(r_fd)
        return code, out.getvalue(), err.getvalue()

    def test_quiet_refuses_bad_seconds_and_non_card_callers(self):
        for bad in ("0", str(heavy.MAX_QUIET + 1), "-1"):
            with self.subTest(bad), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as refused:
                    heavy.parse_quiet(["quiet", "--seconds", bad])
                self.assertEqual(refused.exception.code, 2)
        with mock.patch.object(heavy, "own_scope", return_value=None), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(heavy.quiet(self.desk, self.files, 5), 2)
            self.assertIn("--card or --share", err.getvalue())
        cpu = self.running_ticket(card=False, share=False)
        with mock.patch.object(heavy, "own_scope", return_value=cpu["unit"]), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(heavy.quiet(self.desk, self.files, 5), 2)
            self.assertIn("--card or --share", err.getvalue())

    def test_quiet_freezes_only_other_ticketed_scopes_and_holds_queue_lock(self):
        owner = self.running_ticket(card=True, share=True)
        peer = self.running_ticket(card=True, share=True)
        cpu = self.running_ticket(card=False, share=False)
        row_wait = self.running_ticket(card=False, share=False)
        (self.files.runtime / f"{row_wait['unit']}.row-waiting").touch()
        # Unticketed scope (e.g. another checkout's private TELPERION_HEAVY_STATE) must never be frozen.
        self.desk.running["telperion-heavy-999999.scope"] = {"max": 4 * GB, "now": 0, "peak": 0}
        seen_during = {}

        def check_while_quiet():
            seen_during["frozen"] = set(self.desk.frozen)
            seen_during["queue_locked"] = heavy.lock(self.files.queue) is None
            seen_during["quiet_state"] = self.files.quiet_state.exists()
            self.desk.clock += 3.0

        code, out, _ = self.run_quiet(owner["unit"], 10, close_after=0.05, on_ready=check_while_quiet)
        self.assertEqual(code, 0)
        self.assertEqual(out, "quiet\n")
        self.assertEqual(seen_during["frozen"], {peer["unit"], cpu["unit"]})
        self.assertTrue(seen_during["queue_locked"])
        self.assertTrue(seen_during["quiet_state"])
        self.assertEqual(self.desk.frozen, set(), "all scopes thawed on exit")
        self.assertFalse(self.files.quiet_state.exists())
        self.assertEqual(len(self.desk.guards_started), 1)
        self.assertEqual(self.desk.guards_stopped, [self.desk.guards_started[0][0]])
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(peer), self.desk.clock), 3.0, places=2)
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(cpu), self.desk.clock), 3.0, places=2)
        self.assertEqual(heavy.paused_seconds(self.files, heavy.job_key(owner), self.desk.clock), 0.0)

    def test_quiet_serializes_concurrent_callers(self):
        import threading
        self.running_ticket(card=True, share=True)
        b = self.running_ticket(card=True, share=True)
        events = []
        q_lock = heavy.lock(self.files.quiet)
        self.assertIsNotNone(q_lock)

        def release_later():
            time.sleep(0.25)
            events.append("first_released")
            fcntl.flock(q_lock, fcntl.LOCK_UN)
            q_lock.close()

        tb = threading.Thread(target=release_later, daemon=True)
        tb.start()
        code, out, _ = self.run_quiet(b["unit"], 5, close_after=0.05,
                                      on_ready=lambda: events.append("b_start"))
        tb.join(timeout=3.0)
        self.assertEqual((code, out), (0, "quiet\n"))
        self.assertEqual(events, ["first_released", "b_start"])

    def test_quiet_respects_pause_budget_and_old_script_card_jobs(self):
        import threading
        owner = self.running_ticket(card=True, share=True)
        capped = self.running_ticket(card=True, share=True, pause_budget=10)
        # Pre-seed 8 s already paused -> asking for 5 s exceeds budget (8 + 5 > 10).
        heavy.save_as(self.files.pauses, json.dumps(
            {heavy.job_key(capped): {"total": 8.0, "token": "prev", "at": self.desk.clock - 10}}))
        # Also test legacy card AND legacy non-card jobs (no pause_budget field -> budget 0).
        old_card = self.running_ticket(card=True, share=True, pause_budget=None)
        old_cpu = self.running_ticket(card=False, share=False, pause_budget=None)
        released = threading.Event()

        def finish_blockers():
            time.sleep(0.25)
            # No blocker should have been frozen while running.
            self.assertEqual(self.desk.freeze_calls, [])
            for blocker in (capped, old_card, old_cpu):
                self.desk.running.pop(blocker["unit"], None)
                (self.files.jobs / f"{blocker['pid']}.json").unlink(missing_ok=True)
            released.set()

        t = threading.Thread(target=finish_blockers, daemon=True)
        t.start()
        code, out, _ = self.run_quiet(owner["unit"], 5, close_after=0.05)
        t.join(timeout=2.0)
        self.assertTrue(released.is_set())
        self.assertEqual(code, 0)
        self.assertEqual(out, "quiet\n")
        self.assertEqual(self.desk.freeze_calls, [])

    def test_quiet_exits_124_when_cut_short_by_limit(self):
        owner = self.running_ticket(card=True, share=True)
        peer = self.running_ticket(card=True, share=True)

        def advance_past_limit():
            self.desk.clock += 2.0

        code, out, err = self.run_quiet(owner["unit"], 1, close_after=0.5, on_ready=advance_past_limit)
        self.assertEqual(code, heavy.LIMIT_EXIT)
        self.assertEqual(out, "quiet\n")
        self.assertIn("1 s limit", err)
        self.assertEqual(self.desk.frozen, set())

    def test_quiet_exits_75_when_disturbed_by_outside_gpu_job(self):
        owner = self.running_ticket(card=True, share=True)
        peer = self.running_ticket(card=True, share=True)
        live_pid = os.getpid()

        # 1. Foreign holds >= half VRAM at start -> refused before printing quiet.
        self.desk.apps = {"total": 10240, "foreign": 6000, "pids": {}}
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("half the card", err)
        self.assertEqual(self.desk.frozen, set())

        # 2. Unqueued telperion process at start -> refused.
        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("user.slice", b"target/ci/examples/frames telperion", 400)}}
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("unqueued telperion", err)

        # 3. Quiet desktop client in baseline + own-scope child allowed; new foreign PID mid-window fails.
        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("app.slice", b"Hyprland", 200)}}
        self.desk.busy = {live_pid: 5}
        code, out, _ = self.run_quiet(
            owner["unit"], 5, close_after=0.1,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(
                os.getppid(), (owner["unit"], b"frames", 300)))
        self.assertEqual((code, out), (0, "quiet\n"))

        # Now inject a NEW non-queue process mid-window -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(live_pid, ("app.slice", b"blender", 500)))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("started on the card", err)
        self.assertEqual(self.desk.frozen, set())

        # 4. Existing baseline desktop process spikes SM >= FOREIGN_SM mid-window -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("app.slice", b"chrome", 300)}}
        self.desk.busy = {live_pid: 2}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.busy.__setitem__(live_pid, heavy.FOREIGN_SM))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("active at", err)
        self.assertEqual(self.desk.frozen, set())

        # 5. Failed nvidia-smi pmon (busy is None) -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = None
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("pmon", err)

        # 6. Exited newly observed GPU PID (empty cgroup, not in baseline) -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(99999999, ("", b"", 200)))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("started on the card", err)

        # 7. Paused sibling resumes early, disappears, or scope lookup fails -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.frozen.discard(peer["unit"]))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not stay frozen", err)

        # Disappeared frozen sibling mid-window (e.g. cancelled and exited between polls) -> exits 75.
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.running.pop(peer["unit"], None))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not stay frozen", err)
        self.desk.running[peer["unit"]] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}

        # Failed scope lookup mid-window -> exits 75.
        orig_scopes = self.desk.scopes
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: setattr(self.desk, "scopes", lambda: None))
        self.desk.scopes = orig_scopes
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not report paused scopes", err)

    def test_failed_freeze_aborts_and_thaws_already_frozen_and_failed_thaw_keeps_guard(self):
        owner = self.running_ticket(card=True, share=True)
        peer1 = self.running_ticket(card=True, share=True)
        peer2 = self.running_ticket(card=True, share=True)
        # Failed freeze on peer2 must abort before printing quiet and thaw peer1.
        self.desk.fail_freeze.add(peer2["unit"])
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (1, ""))
        self.assertIn("could not freeze", err)
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())
        self.assertEqual(len(self.desk.guards_stopped), len(self.desk.guards_started))

        # Failed freeze + failed scopes() lookup must still abort (never assume sibling exited).
        orig_scopes = self.desk.scopes
        orig_freeze = self.desk.freeze
        def freeze_then_drop_scopes(u):
            ok = orig_freeze(u)
            if not ok:
                self.desk.scopes = lambda: None
            return ok
        self.desk.freeze = freeze_then_drop_scopes
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.desk.freeze = orig_freeze
        self.desk.scopes = orig_scopes
        self.assertEqual((code, out), (1, ""))
        self.assertIn("could not freeze", err)
        self.assertEqual(self.desk.frozen, set())

        # Failed thaw + unavailable freezer_state() must retain quiet_state and guard.
        self.desk.fail_freeze.clear()
        self.desk.fail_thaw.add(peer1["unit"])
        orig_fs = self.desk.freezer_state
        orig_thaw = self.desk.thaw
        def thaw_then_drop_fs(u):
            ok = orig_thaw(u)
            if not ok:
                self.desk.freezer_state = lambda x: None if x == u else orig_fs(x)
            return ok
        self.desk.thaw = thaw_then_drop_fs
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.desk.thaw = orig_thaw
        self.desk.freezer_state = orig_fs
        self.assertEqual((code, out), (1, "quiet\n"))
        self.assertIn("could not thaw", err)
        self.assertIn(peer1["unit"], self.desk.frozen)
        self.assertTrue(self.files.quiet_state.exists())
        self.assertEqual(heavy.read_json(self.files.quiet_state)["units"], [peer1["unit"]])
        self.assertLess(len(self.desk.guards_stopped), len(self.desk.guards_started))
        # Once thaw works again, retry clears recovery state cleanly.
        self.desk.fail_thaw.clear()
        tok = heavy.read_json(self.files.quiet_state)["token"]
        self.assertTrue(heavy.finish_quiet(self.desk, self.files, tok))
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())

    def test_deadline_checked_before_readiness_and_before_accepting_eof(self):
        owner = self.running_ticket(card=True, share=True)
        self.running_ticket(card=True, share=True)
        # Case 1: clock already past deadline after baseline disturbance probe before readiness.
        orig_apps = self.desk.card_apps
        def slow_apps():
            self.desk.clock += 5.0
            return orig_apps()
        self.desk.card_apps = slow_apps
        code, out, err = self.run_quiet(owner["unit"], 2, close_after=0.05)
        self.desk.card_apps = orig_apps
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, ""))
        self.assertIn("before readiness", err)

        # Case 2: EOF pending, but clock moved past deadline while select was descheduled.
        def expire_then_eof():
            self.desk.clock += 5.0
        code, out, err = self.run_quiet(owner["unit"], 2, close_after=0.0, on_ready=expire_then_eof)
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, "quiet\n"))
        self.assertIn("2 s limit", err)

    def test_paused_seconds_no_gap_no_double_count_pid_reuse_and_run_close(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        u = "telperion-heavy-42.scope"
        key1 = "42 100.0"
        key2 = "42 200.0"  # same PID reused later with different born time
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "tok1", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "owner.scope", "units": [u], "keys": {u: key1},
            "since": 1000.0, "deadline": 1020.0, "guard": None,
        }))
        self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1007.0), 7.0)
        # Reversed read order: simulate finish_quiet committing + unlinking between the two reads.
        orig_read = heavy.read_json
        state_snap = orig_read(self.files.quiet_state)
        def interleaved_read(path):
            val = orig_read(path)
            if path == self.files.quiet_state and self.files.quiet_state.exists():
                heavy.commit_pause(self.files, state_snap, 1007.0, [u], {key1})
                self.files.quiet_state.unlink(missing_ok=True)
            return val
        with mock.patch.object(heavy, "read_json", side_effect=interleaved_read):
            self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1007.0), 7.0)
        # After unlink, committed total remains 7.0 and reused PID key2 sees 0.0!
        self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1009.0), 7.0)
        self.assertEqual(heavy.paused_seconds(self.files, key2, 1009.0), 0.0)
        # Run.close() subtracts paused from ran and logs paused; exclusive --card has pause_budget=0.
        _, opts, cmd = heavy.parse(["4", "--share", "--", "echo", "hi"], self.files)
        run = heavy.Run(self.desk, self.files, opts, cmd)
        run.job.update(pid=42, born=100.0, unit=u, state="running", started=self.desk.clock - 20)
        run.child = object()
        run.close(0)
        logged = heavy.log_lines(self.files)[0][-1]
        self.assertEqual((logged["ran"], logged["paused"]), (13, 7))
        _, excl_opts, _ = heavy.parse(["4", "--card", "--", "echo", "hi"], self.files)
        self.assertEqual(heavy.Run(self.desk, self.files, excl_opts, cmd).job["pause_budget"], 0)

    def test_reap_stale_quiet_and_thaw_guard_recover_and_ignore_old_tokens(self):
        peer = self.running_ticket(card=True, share=True)
        other = self.running_ticket(card=True, share=True)
        # Other job had an older pause record (> 60 s ago) that must survive recovery pruning.
        heavy.save_as(self.files.pauses, json.dumps(
            {heavy.job_key(other): {"total": 12.0, "token": "old", "at": self.desk.clock - 300}}))
        dead = subprocess.Popen(["true"])
        dead.wait()
        self.desk.frozen.add(peer["unit"])
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "dead-tok", "pid": dead.pid, "born": 0.1,
            "owner": "owner.scope", "units": [peer["unit"]],
            "keys": {peer["unit"]: heavy.job_key(peer)},
            "since": self.desk.clock - 4.0, "deadline": self.desk.clock + 10.0,
            "guard": "fake-guard-dead.service",
        }))
        self.assertTrue(heavy.reap_stale_quiet(self.desk, self.files))
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(peer), self.desk.clock), 4.0, places=2)
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(other), self.desk.clock), 12.0, places=2)
        # Stale _thaw call with old token must never thaw a newer quiet window.
        self.desk.frozen.add(peer["unit"])
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "new-tok", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "owner.scope", "units": [peer["unit"]],
            "keys": {peer["unit"]: heavy.job_key(peer)},
            "since": self.desk.clock, "deadline": self.desk.clock + 10.0, "guard": None,
        }))
        self.assertEqual(heavy._thaw(self.desk, self.files, dead.pid, 0.1, "dead-tok", self.desk.clock), 0)
        self.assertIn(peer["unit"], self.desk.frozen, "old guard token must not thaw newer quiet window")

    def test_start_guard_resolves_relative_state_path(self):
        captured = {}
        def fake_run(argv, **_kw):
            captured["argv"] = argv
            return mock.Mock(returncode=0)
        with mock.patch.dict(os.environ, {"TELPERION_HEAVY_STATE": "rel-state"}), \
                mock.patch.object(heavy.subprocess, "run", side_effect=fake_run):
            unit = heavy.Desk().start_guard(self.files, 123, 1.0, "tok", 999.0)
        self.assertEqual(unit, "telperion-quiet-guard-123.service")
        expected = f"--setenv=TELPERION_HEAVY_STATE={Path('rel-state').resolve()}"
        self.assertIn(expected, captured["argv"])


class QuietRealScope(OwnState):
    """End-to-end R2, R3, R4, R5, R7 tests on real systemd scopes and real freeze/thaw."""

    def setUp(self):
        super().setUp()
        try:
            subprocess.run(["systemd-run", "--user", "--scope", "--quiet", "true"], check=True,
                           stderr=subprocess.DEVNULL, timeout=10)
        except (OSError, subprocess.SubprocessError):
            self.skipTest("no systemd user manager")
        (self.at / "bin").mkdir()
        # Fake nvidia-smi with zero processes so live desk GPU jobs never disturb isolated tests.
        smi = self.at / "bin" / "nvidia-smi"
        smi.write_text(f"#!/bin/bash\nif [[ $1 == pmon ]]; then exit 0; fi\necho '{SMI.replace('APPS', '')}'\n")
        smi.chmod(0o755)
        self.env = {
            **os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000",
            "PATH": f"{self.at}/bin:{os.environ['PATH']}",
        }
        self.env.pop("TELPERION_CARD", None)
        self.env.pop("TELPERION_UNIT", None)
        self.procs = []
        self.units = []
        self.addCleanup(self._cleanup_all)

    def _cleanup_all(self):
        for u in self.units:
            subprocess.run(["systemctl", "--user", "thaw", u], stderr=subprocess.DEVNULL)
        for p in self.procs:
            if p.poll() is None:
                p.kill()
            with contextlib.suppress(Exception):
                p.wait(timeout=5)
            for stream in (p.stdout, p.stderr):
                if stream:
                    stream.close()
        for u in self.units:
            subprocess.run(["systemctl", "--user", "stop", u], stderr=subprocess.DEVNULL)
            subprocess.run(["systemctl", "--user", "reset-failed", u], stderr=subprocess.DEVNULL)

    def spawn_job(self, *args):
        p = subprocess.Popen(
            [sys.executable, str(HERE / "telperion_heavy.py"), *args],
            env=self.env, cwd=self.at, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )
        unit = f"telperion-heavy-{p.pid}.scope"
        self.procs.append(p)
        self.units.append(unit)
        return p, unit

    def freezer_state(self, unit):
        r = subprocess.run(["systemctl", "--user", "show", unit, "-p", "FreezerState", "--value"],
                           capture_output=True, text=True)
        return r.stdout.strip()

    def test_quiet_freezes_sibling_and_recovers_on_eof_crash_sigkill_cancel_and_timeout(self):
        ticks = self.at / "ticks"
        stop = self.at / "stop"
        sib_cmd = f"while [ ! -e {stop} ]; do echo x >> {ticks}; sleep 0.05; done"
        sib, sib_unit = self.spawn_job("1", "--share", "--", "bash", "-c", sib_cmd)
        self.assertTrue(eventually(lambda: ticks.exists() and len(ticks.read_text().splitlines()) >= 3))

        def assert_frozen_then_resumed(check_still_ticks_stopped=True):
            self.assertTrue(eventually(lambda: self.freezer_state(sib_unit) == "frozen", 8))
            if check_still_ticks_stopped:
                n0 = len(ticks.read_text().splitlines())
                time.sleep(0.25)
                self.assertEqual(len(ticks.read_text().splitlines()), n0, "sibling stopped while frozen")

        def assert_thawed_and_advancing():
            self.assertTrue(eventually(lambda: self.freezer_state(sib_unit) == "running", 8))
            n0 = len(ticks.read_text().splitlines())
            self.assertTrue(eventually(lambda: len(ticks.read_text().splitlines()) >= n0 + 3, 5))

        heavy_py = str(HERE / "telperion_heavy.py")

        # 1. Normal EOF: asking job holds quiet pipe, closes stdin -> exits 0, sibling thaws.
        mark1 = self.at / "m1"
        go1 = self.at / "go1"
        p1, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '8'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark1)!r}).touch()\n"
            f"while not pathlib.Path({str(go1)!r}).exists(): time.sleep(0.05)\n"
            f"q.stdin.close(); sys.exit(q.wait())\n")
        self.assertTrue(eventually(mark1.exists, 10))
        assert_frozen_then_resumed()
        go1.touch()
        self.assertEqual(p1.wait(10), 0)
        assert_thawed_and_advancing()

        # 2. Harness crash (SIGKILL of harness holding pipe): quiet sees EOF and thaws sibling.
        mark2 = self.at / "m2"
        hpid2 = self.at / "hpid2"
        p2, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import os, subprocess, sys, time, pathlib\n"
            f"pathlib.Path({str(hpid2)!r}).write_text(str(os.getpid()))\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '10'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark2)!r}).touch()\n"
            f"time.sleep(60)\n")
        self.assertTrue(eventually(mark2.exists, 10))
        assert_frozen_then_resumed(False)
        os.kill(int(hpid2.read_text()), signal.SIGKILL)
        p2.wait(10)
        assert_thawed_and_advancing()

        # 3. SIGKILL directly to `quiet`: external transient systemd guard wakes and thaws sibling!
        mark3 = self.at / "m3"
        qpid3 = self.at / "qpid3"
        p3, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '15'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"pathlib.Path({str(qpid3)!r}).write_text(str(q.pid))\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark3)!r}).touch()\n"
            f"q.wait()\n")
        self.assertTrue(eventually(mark3.exists, 10))
        assert_frozen_then_resumed(False)
        os.kill(int(qpid3.read_text()), signal.SIGKILL)
        p3.wait(10)
        assert_thawed_and_advancing()
        self.assertTrue(eventually(lambda: not self.files.quiet_state.exists(), 5))

        # 4. Cancel asking job (`telperion-heavy cancel <pid>`): sibling thaws!
        mark4 = self.at / "m4"
        p4, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '15'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark4)!r}).touch()\n"
            f"time.sleep(60)\n")
        self.assertTrue(eventually(mark4.exists, 10))
        assert_frozen_then_resumed(False)
        rc = subprocess.run([sys.executable, heavy_py, "cancel", str(p4.pid)],
                            env=self.env, capture_output=True, text=True, timeout=10).returncode
        self.assertEqual(rc, 0)
        p4.wait(10)
        assert_thawed_and_advancing()

        # 5. Seconds expire (`--seconds 1` while stdin stays open): quiet exits 124 and sibling thaws!
        p5, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '1'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"sys.exit(q.wait())\n")
        self.assertEqual(p5.wait(15), heavy.LIMIT_EXIT)
        assert_thawed_and_advancing()

        # 6. Cancel a FROZEN sibling job (`end_scope` thaws before stop so it exits cleanly).
        mark6 = self.at / "m6"
        go6 = self.at / "go6"
        p6, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '10'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark6)!r}).touch()\n"
            f"while not pathlib.Path({str(go6)!r}).exists(): time.sleep(0.05)\n"
            f"q.stdin.close(); sys.exit(q.wait())\n")
        self.assertTrue(eventually(mark6.exists, 10))
        assert_frozen_then_resumed(False)
        rc = subprocess.run([sys.executable, heavy_py, "cancel", str(sib.pid)],
                            env=self.env, capture_output=True, text=True, timeout=10).returncode
        self.assertEqual(rc, 0)
        self.assertEqual(sib.wait(10), 128 + signal.SIGTERM)
        go6.touch()
        # Cancelling a frozen sibling thaws/removes it mid-window, invalidating the quiet window.
        self.assertEqual(p6.wait(10), heavy.DISTURBED_EXIT)

    def test_real_scope_paused_time_excluded_from_limit_and_log(self):
        """A 4 s active-limit job paused for 3 s survives past 4 s wall, ends at ~7 s wall,
        and logs ran ~= 4 and paused >= 2."""
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for name in ("MINUTE", "KILL_AFTER"):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
        heavy.MINUTE = 4
        heavy.KILL_AFTER = 1

        desk = heavy.Desk()
        desk.memory = lambda: (62 * GB, 1000 * GB)
        desk.card = lambda: {**QUIET, "use": 40, "scopes": {}}

        import threading
        heavy_py = str(HERE / "telperion_heavy.py")
        started_mark = self.at / "victim.started"
        # Start a quiet caller in a sibling real scope once victim is running, holding for 3 s.
        def pause_victim():
            if not eventually(started_mark.exists, 10):
                return
            p, _ = self.spawn_job(
                "1", "--share", "--", sys.executable, "-c",
                f"import subprocess, sys, time\n"
                f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '4'], "
                f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
                f"assert q.stdout.readline().strip() == 'quiet'\n"
                f"time.sleep(3.0)\n"
                f"q.stdin.close(); sys.exit(q.wait())\n")
            p.wait(15)

        t = threading.Thread(target=pause_victim, daemon=True)
        t.start()
        t0 = time.monotonic()
        with contextlib.redirect_stderr(io.StringIO()):
            code = heavy.main(
                ["1", "--share", "--minutes", "1", "--", "bash", "-c",
                 f"touch {started_mark}; exec sleep 60"],
                desk, self.files,
            )
        wall = time.monotonic() - t0
        t.join(timeout=10)
        self.assertEqual(code, heavy.LIMIT_EXIT)
        self.assertGreaterEqual(wall, 6.0, f"should survive 3 s pause + 4 s active, wall={wall:.2f}s")
        lines = [l for l in heavy.log_lines(self.files)[0] if "victim.started" in l["command"]]
        self.assertEqual(len(lines), 1)
        row = lines[0]
        self.assertTrue(row["limit"])
        self.assertGreaterEqual(row["paused"], 2)
        self.assertLessEqual(row["ran"], 6, f"ran should exclude pause: {row}")

    def test_card_without_share_still_holds_card_alone(self):
        m_alone, m_share, done = self.at / "alone", self.at / "share", self.at / "done"
        p_alone, _ = self.spawn_job(
            "1", "--card", "--", "bash", "-c",
            f"touch {m_alone}; while [ ! -e {done} ]; do sleep 0.05; done")
        self.assertTrue(eventually(m_alone.exists, 10))
        p_share, _ = self.spawn_job("1", "--share", "--", "bash", "-c", f"touch {m_share}")
        time.sleep(1.5)
        self.assertFalse(m_share.exists(), "--share must wait while --card alone runs")
        done.touch()
        self.assertEqual(p_alone.wait(10), 0)
        self.assertTrue(eventually(m_share.exists, 10))
        self.assertEqual(p_share.wait(10), 0)


class QuietAndDrainIntegration(OwnState):
    """Checks #399 (short jobs / drain / patience / status) together with #401 (quiet pauses)."""

    def test_drain_end_and_need_ran_count_paused_time_out(self):
        history = {}
        # Past runs with ran=300, paused=120 -> active time is 300 (not 420) for both drain_end and need_ran.
        heavy.add_history(history, [
            {"command": "long_share", "worktree": "/w/a", "ran": 300, "paused": 120, "exit": 0, "limit": False},
            {"command": "short_share", "worktree": "/w/b", "ran": 80, "paused": 60, "exit": 0, "limit": False},
        ])
        short_job = {**job(2, 0, 2, share=True, vram=2), "command": "short_share", "worktree": "/w/b"}
        self.assertEqual(heavy.estimate_ran(history, short_job), 100.0, "need_ran uses active ran, excluding paused")

        running = {
            **job(1, 0, 4, share=True, vram=2), "born": 10.0, "started": 1000.0, "minutes": 10,
            "unit": "telperion-heavy-1.scope", "command": "long_share", "worktree": "/w/a",
        }
        key = heavy.job_key(running)
        # Without any pause: at now=1250, expected end is 1300 (only 50 s left -> short_share needing 100 s waits).
        self.assertEqual(heavy.drain_end(history, [running], 1250.0, self.files), 1300.0)
        # With 120 s committed pause: active elapsed is 130 s, so 170 s remain -> end is 1420 (not taken as ending soon!).
        heavy.save_as(self.files.pauses, json.dumps({key: {"total": 120.0, "token": "t1", "at": 1240.0}}))
        self.assertEqual(heavy.drain_end(history, [running], 1250.0, self.files), 1420.0)
        # While currently paused past started+dur+paused until quiet deadline: never predicted to end before deadline.
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "live", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "telperion-heavy-9.scope", "units": [running["unit"]],
            "keys": {running["unit"]: key}, "since": 1415.0, "deadline": 1435.0, "guard": None,
        }))
        self.assertGreaterEqual(heavy.drain_end(history, [running], 1425.0, self.files), 1435.0)

    def test_patience_and_rank_patience_count_paused_time_out(self):
        # Alone job with inherited parent_key whose enclosing scope spent 120 s paused:
        # at wall wait 650 s, effective unpaused wait is 530 s (< 600 s = 10 min patience).
        parent_key = "50 1.0"
        heavy.save_as(self.files.pauses, json.dumps({parent_key: {"total": 120.0, "token": "p1", "at": 1500.0}}))
        alone = {
            **job(10, 1000.0, 4, card=True), "born": 2.0, "ranked": True, "worktree": "/w/a",
            "pause_budget": 0, "need_mem": 4.0, "need_vram": 0.0, "need_ran": None,
            "parent_key": parent_key, "parent_paused": 0.0,
        }
        first_share = {
            **job(11, 1010.0, 2, share=True, vram=2), "born": 3.0, "ranked": True, "worktree": "/w/b",
            "pause_budget": 300, "need_mem": 2.0, "need_vram": 2.0, "need_ran": 60.0,
        }
        ranks = {"/w/b": ("first", 9999.0)}
        # At now=1650: wall wait is 650 s, unpaused wait is 530 s -> first-ranked share still stays ahead.
        order_530 = heavy.serve_order([alone, first_share], ranks, heavy.SHARED, 1650.0, files=self.files)
        self.assertEqual([j["pid"] for j in order_530], [11, 10])
        self.assertIsNone(heavy.refusal(order_530, 11, 16, QUIET, heavy.SHARED, 1650.0, files=self.files))
        # At now=1720: unpaused wait reaches 600 s (10 min) -> alone job now triggers RANK_PATIENCE!
        order_600 = heavy.serve_order([alone, first_share], ranks, heavy.SHARED, 1720.0, files=self.files)
        self.assertEqual([j["pid"] for j in order_600], [10, 11])
        self.assertIn("behind alone job 10",
                      heavy.refusal(order_600, 11, 16, QUIET, heavy.SHARED, 1720.0, files=self.files))

    def test_status_reports_paused_job_owner_and_active_elapsed_time(self):
        desk = FakeDesk()
        p_owner = subprocess.Popen(["sleep", "60"])
        p_paused = subprocess.Popen(["sleep", "60"])
        self.addCleanup(lambda: [(p.kill(), p.wait()) for p in (p_owner, p_paused)])
        u_owner = f"telperion-heavy-{p_owner.pid}.scope"
        u_paused = f"telperion-heavy-{p_paused.pid}.scope"
        owner_t = {
            **job(p_owner.pid, desk.clock - 300, 4, share=True, vram=2),
            "born": heavy.born(p_owner.pid), "state": "running", "started": desk.clock - 180,
            "unit": u_owner, "worktree": "/w/timer", "command": "frames", "minutes": 10,
            "ranked": True, "pause_budget": 300, "need_mem": 4.0, "need_vram": 2.0, "need_ran": 60.0,
        }
        paused_t = {
            **job(p_paused.pid, desk.clock - 400, 4, share=True, vram=2),
            "born": heavy.born(p_paused.pid), "state": "running", "started": desk.clock - 300,
            "unit": u_paused, "worktree": "/w/worker", "command": "cargo test", "minutes": 10,
            "ranked": True, "pause_budget": 300, "need_mem": 4.0, "need_vram": 2.0, "need_ran": 300.0,
        }
        heavy.save(self.files, owner_t)
        heavy.save(self.files, paused_t)
        desk.running[u_owner] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}
        desk.running[u_paused] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}
        # paused_t ran 300 s wall, 120 s paused -> active time shown is 3 min of 10 (not 5 min of 10).
        heavy.save_as(self.files.pauses, json.dumps({
            heavy.job_key(paused_t): {"total": 110.0, "token": "prev", "at": desk.clock - 30},
        }))
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "now", "pid": p_owner.pid, "born": owner_t["born"],
            "owner": u_owner, "units": [u_paused],
            "keys": {u_paused: heavy.job_key(paused_t)},
            "since": desk.clock - 10.0, "deadline": desk.clock + 10.0, "guard": None,
        }))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status"], desk, self.files)
        text = out.getvalue()
        self.assertIn(f"Card: shared by 2 (quiet for job {p_owner.pid})", text)
        self.assertIn(f"{p_paused.pid}: 4 GB + card shared, 2 GB of it, 3 min of 10, paused by job {p_owner.pid}", text)
        self.assertNotIn(f"{p_owner.pid}: 4 GB + card shared, 2 GB of it, 3 min of 10, paused", text)

    def test_under50_card_wait_accounts_for_paused_seconds(self):
        # Holder ran 100 s active + 60 s paused (wall 160 s: t=1000..1160) at 20 % card_use.
        # Waiter arrived at t=1020 and waited 140 s (1020..1160) purely for card -> all 140 s overlap holder!
        # Without subtracting paused from start (1160-100=1060), only 100 s would overlap.
        rows = [
            {"ended": 1160, "ran": 100, "paused": 60, "waited": 0, "card": True, "card_use": 20,
             "wait_mem": 0, "wait_card": 0, "wait_order": 0},
            {"ended": 1200, "ran": 40, "paused": 0, "waited": 140, "card": True, "card_use": 80,
             "wait_mem": 0, "wait_card": 140, "wait_order": 0},
        ]
        under50, unknown = heavy.under50_card_wait(rows)
        self.assertEqual((under50, unknown), (140.0, 0.0))

    def test_mixed_399_and_401_waiting_tickets_agree_on_order_and_never_deadlock(self):
        # S11: #399 ticket (has need_ran, lacks pause_budget) vs #401 ticket with parent pause.
        parent_key = "50 1.0"
        heavy.save_as(self.files.pauses, json.dumps({parent_key: {"total": 20.0, "token": "p1", "at": 1020.0}}))
        j399 = {
            **job(10, 1010.0, 4), "born": 2.0, "ranked": True, "worktree": "/w/a",
            "need_mem": 4.0, "need_vram": 0.0, "need_ran": None,
        }
        j401 = {
            **job(11, 1020.0, 4), "born": 3.0, "origin": 1000.0, "ranked": True, "worktree": "/w/b",
            "need_mem": 4.0, "need_vram": 0.0, "need_ran": None, "pause_budget": 300,
            "parent_key": parent_key, "parent_paused": 0.0, "wait_parent_paused": 20.0,
        }
        # #399 sees origin 1000 < 1010 -> [11, 10]. #401 must agree so neither refuses itself behind the other!
        order_401 = heavy.serve_order([j399, j401], {}, None, 1030.0, free=4.0, files=self.files)
        order_399 = heavy.serve_order([j399, j401], {}, None, 1030.0, free=4.0, files=None)
        self.assertEqual([j["pid"] for j in order_401], [j["pid"] for j in order_399])
        self.assertIsNone(heavy.refusal(order_401, 11, 4.0, None, None, 1030.0, files=self.files))
        self.assertIsNotNone(heavy.refusal(order_399, 10, 4.0, None, None, 1030.0, files=None))

    def test_running_child_ignores_parent_pauses_and_watch_ignores_prior_parent_pauses(self):
        # S12: running child with parent_key must use ONLY its own pauses for drain_end, room and status.
        parent_key = "50 1.0"
        heavy.save_as(self.files.pauses, json.dumps({parent_key: {"total": 20.0, "token": "p1", "at": 1020.0}}))
        history = {}
        heavy.add_history(history, [
            {"command": "child_share", "worktree": "/w/a", "ran": 100, "exit": 0, "limit": False},
        ])
        running = {
            **job(11, 1020.0, 4, share=True, vram=2), "born": 3.0, "started": 1050.0, "minutes": 10,
            "unit": "telperion-heavy-11.scope", "command": "child_share", "worktree": "/w/a",
            "parent_key": parent_key, "parent_paused": 0.0, "wait_parent_paused": 20.0,
        }
        # Expected end is 1050 + 100 = 1150 (NOT 1170 from parent's prior 20 s pause).
        self.assertEqual(heavy.drain_end(history, [running], 1140.0, self.files), 1150.0)
        # S13: Watch.step() subtracts only pauses since child arrived (not prior 20 s parent pause).
        watch = heavy.Watch(self.files)
        waiting = {
            **job(12, 1020.0, 4), "born": 4.0, "state": "waiting", "worktree": "/w/a", "command": "x",
            "why": "memory", "parent_key": parent_key, "parent_paused": 0.0, "wait_parent_paused": 20.0,
        }
        said = list(watch.step([waiting], QUIET, 1630.0))  # 610 s since arrival > 600 s
        self.assertEqual(len(said), 1, "prior parent pause must not hide 610 s actual wait")

    def test_zero_sibling_quiet_window_publishes_status_and_clears_on_release(self):
        # S14: quiet with 0 frozen siblings still writes quiet_state so status shows `(quiet for job X)`.
        desk = QuietDesk()
        p = subprocess.Popen(["sleep", "60"])
        self.addCleanup(lambda: (p.kill(), p.wait()))
        unit = f"telperion-heavy-{p.pid}.scope"
        owner = {
            **job(p.pid, desk.clock - 10, 4, share=True, vram=2),
            "born": heavy.born(p.pid), "state": "running", "started": desk.clock - 5,
            "unit": unit, "worktree": "/w/a", "command": "frames", "minutes": 10,
            "ranked": True, "pause_budget": 300, "need_mem": 4.0, "need_vram": 2.0, "need_ran": 60.0,
        }
        heavy.save(self.files, owner)
        desk.running[unit] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}
        import threading
        r_fd, w_fd = os.pipe()
        out = io.StringIO()
        status_during = []
        ready_ev, stop_ev = threading.Event(), threading.Event()
        orig_write = out.write
        def hooked(s):
            res = orig_write(s)
            if "quiet\n" in s:
                ready_ev.set()
            return res
        out.write = hooked
        def driver():
            try:
                while not ready_ev.wait(0.05):
                    if stop_ev.is_set():
                        return
                buf = io.StringIO()
                with contextlib.redirect_stdout(buf):
                    heavy.main(["status"], desk, self.files)
                status_during.append(buf.getvalue())
            finally:
                with contextlib.suppress(OSError):
                    os.close(w_fd)
        t = threading.Thread(target=driver, daemon=True)
        t.start()
        try:
            with mock.patch.object(heavy, "own_scope", return_value=unit), \
                    mock.patch.object(heavy, "ancestor_scopes", return_value={unit}), \
                    mock.patch.object(heavy, "QUIET_DRAIN", 0.0), \
                    mock.patch.object(heavy, "QUIET_POLL", 0.05):
                code = heavy.quiet(desk, self.files, 5, stdin_fd=r_fd, out=out)
        finally:
            stop_ev.set()
            t.join(timeout=2.0)
            with contextlib.suppress(OSError):
                os.close(r_fd)
        self.assertEqual((code, out.getvalue()), (0, "quiet\n"))
        self.assertEqual(len(status_during), 1)
        self.assertIn(f"Card: shared by 1 (quiet for job {p.pid})", status_during[0])
        self.assertFalse(self.files.quiet_state.exists(), "cleared on release")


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

    def test_faster_gpu_settle_admits_waiting_shared_job_before_first_ends(self):
        # Two 50 s shared jobs with no history each ask --gpu 4 (need 5 GB with margin) and use 1 GB.
        # On 8.24 GB free: under 60 s / 30 s settle, the second waits the full 50 s; under 15 s / 10 s,
        # the first lowers to 1.35 GB at t=15 s and the second starts immediately with 0 overshoots.
        t0 = 1_000_000
        rows = [
            {"ended": t0 + 50, "worktree": f"/w/j{i}", "command": f"brand_new_share_{i}",
             "waited": 0, "ran": 50, "asked_gb": 4, "peak_gb": 1.0, "card": True, "share": True,
             "asked_gpu_gb": 4, "peak_gpu_gb": 1.0, "card_use": 20, "exit": 0, "limit": False}
            for i in range(2)
        ]
        with mock.patch.multiple(heavy, GPU_SETTLE=heavy.SETTLE, GPU_STEADY=heavy.STEADY):
            before = replay(rows, module=heavy, avail_gb=26.0, foreign_mib=1800, profile="const")
        after = replay(rows, module=heavy, avail_gb=26.0, foreign_mib=1800, profile="const")
        self.assertEqual(before["card_wait_s"], 50.0)
        self.assertEqual(after["card_wait_s"], 15.0)
        self.assertEqual((after["ram_overshoots"], after["vram_overshoots"], after["alone_overlaps"]), (0, 0, 0))

    def test_paused_time_is_excluded_from_gpu_settle_and_gpu_steady(self):
        desk = FakeDesk(free=20)
        desk.clock = 100
        _, opts, cmd = heavy.parse(["4", "--share", "--gpu", "4", "--", "echo", "hi"], self.files)
        run = heavy.Run(desk, self.files, opts, cmd)
        run.job.update(state="running", started=100, need_mem=4.0, need_vram=4.0)
        key = heavy.job_key(run.job)
        unit = run.job["unit"]
        # Peak at 1.0 GB at t=102 (0 s paused so far).
        desk.clock = 102
        desk.card_now = {**QUIET, "scopes": {unit: 1024}}
        run.sample_peaks()
        self.assertEqual(run.job["gpu_peak_paused"], 0.0)
        # Quiet window freezes this job from t=104..119 (15 s paused).
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "q1", "since": 104, "deadline": 124, "units": [unit], "keys": {unit: key},
        }))
        # At t=118 (18 s wall, 14 s paused -> 4 s active, 2 s active since peak): must NOT settle.
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 118, files=self.files)["free"], 9000 - 3072, places=0)
        # Quiet window ends at t=119 (15 s committed pause).
        heavy.save_as(self.files.pauses, json.dumps({key: {"total": 15.0, "token": "q1", "at": 119}}))
        self.files.quiet_state.unlink()
        # At t=129 (29 s wall - 15 s paused = 14 s active < GPU_SETTLE=15): still full 4 GB.
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 129, files=self.files)["free"], 9000 - 3072, places=0)
        # At t=130 (15 s active >= GPU_SETTLE, 13 s active since peak >= GPU_STEADY): lowers to 1.35 GB.
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 130, files=self.files)["free"], 9000 - 0.35 * 1024, places=0)
        # Now job spikes to 1.5 GB at t=132 (gpu_peak_paused records 15.0 s already paused).
        desk.clock = 132
        desk.card_now = {**QUIET, "scopes": {unit: 1536}}
        run.sample_peaks()
        self.assertEqual(run.job["gpu_peak_paused"], 15.0)
        # Another quiet window freezes it from t=134..149 (15 s paused AFTER the t=132 peak).
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "q2", "since": 134, "deadline": 154, "units": [unit], "keys": {unit: key},
        }))
        # At t=148 (16 s wall since peak, but 14 s paused -> only 2 s active since peak < GPU_STEADY=10):
        # active total time is 19 s >= GPU_SETTLE, yet flat memory while paused must NOT count as steady.
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 148, files=self.files)["free"], 9000 - (4096 - 1536), places=0)
        # Quiet window ends at t=149 (30 s total paused, 15 s since peak).
        heavy.save_as(self.files.pauses, json.dumps({key: {"total": 30.0, "token": "q2", "at": 149}}))
        self.files.quiet_state.unlink()
        # At t=156 (24 s wall - 15 s paused since peak = 9 s active < 10): still full 4 GB.
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 156, files=self.files)["free"], 9000 - (4096 - 1536), places=0)
        # At t=157 (10 s active since peak >= GPU_STEADY): lowers to 1.5 * 1.35 = 2.025 GB.
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 157, files=self.files)["free"],
            9000 - (1.5 * heavy.RUN_MARGIN * 1024 - 1536), places=0)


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
